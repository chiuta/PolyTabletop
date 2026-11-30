//! Two-human network play over TCP (std only). Protocol: see `proto` and docs/RETEA.md.
//!
//! The server is authoritative: it owns the only `GameObj`, validates every move
//! through `GameObj::play` and renders each STATE with `set_viewer(Some(side))`
//! so a side never receives the other side's private render.

use crate::proto::*;
use polytabletop_core::rng::Rng;
use polytabletop_core::{GameObj, Outcome, Player};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Most connections that may be in the HELLO handshake at the same time;
/// further ones are refused at once (a flood of idle sockets cannot exhaust threads).
pub const MAX_PENDING_HANDSHAKES: usize = 64;
/// ... and from a single address, so one host cannot lock everybody else out.
pub const MAX_PENDING_PER_IP: usize = 8;
/// Events buffered between the reader threads and the game loop. When full, the
/// reader blocks and TCP back-pressure slows the sender down (bounded memory).
const EVENT_QUEUE: usize = 256;
/// Longest duration we add to an `Instant` (about a year); avoids overflow panics.
const MAX_SPAN: Duration = Duration::from_secs(365 * 24 * 3600);

/// `now + d`, clamped so that an absurd `d` can never overflow `Instant`.
fn after(d: Duration) -> Instant {
    Instant::now() + d.min(MAX_SPAN)
}

/// Runs `f`, turning a panic inside game code into `Err(())`.
fn guard<T>(f: impl FnOnce() -> T) -> Result<T, ()> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|_| ())
}

/// Receives (viewer, text sent to viewer, render the *other* side would see).
/// Test hook; `None` in production.
pub type Spy = Box<dyn FnMut(Player, &str, &str) + Send>;

pub struct ServerCfg {
    /// Side of the first connection (the host). `None` = random from the seed.
    pub host_side: Option<Player>,
    pub hello_timeout: Duration,
    /// Time allowed for one move; the mover forfeits on expiry.
    pub turn_timeout: Duration,
    /// How long to wait for the second player (`None` = forever).
    pub wait_timeout: Option<Duration>,
    /// Bad lines tolerated per connection before it is dropped.
    pub max_bad: u32,
    /// Chat lines per second a connection may send; each one above it counts as a bad line.
    /// (Other commands are request/response and only cost the sender's own time.)
    pub max_chat_rate: u32,
    /// Shared secret: when set, `HELLO polytabletop/1 TOKEN` must carry it (see docs/RETEA.md).
    pub token: Option<String>,
    pub spy: Option<Spy>,
}

impl Default for ServerCfg {
    fn default() -> Self {
        ServerCfg {
            host_side: Some(Player::One),
            hello_timeout: Duration::from_secs(10),
            turn_timeout: Duration::from_secs(600),
            wait_timeout: None,
            max_bad: 30,
            max_chat_rate: 20,
            token: None,
            spy: None,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct GameResult {
    /// `None` = game aborted (disconnect, timeout before start...).
    pub outcome: Option<Outcome>,
    pub reason: String,
}

/// Reader that enforces an absolute deadline on the whole handshake (a socket
/// read timeout alone restarts on every byte, so a slow drip would never expire).
struct Rd {
    s: TcpStream,
    deadline: Option<Instant>,
}

impl Read for Rd {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if let Some(d) = self.deadline {
            let rem = d.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            self.s.set_read_timeout(Some(rem))?;
        }
        self.s.read(buf)
    }
}

enum Ev {
    Joined(TcpStream, BufReader<Rd>),
    Line(usize, String),
    Bad(usize, &'static str),
    Eof,
}

struct Seat {
    w: TcpStream,
    side: Player,
    bad: u32,
    /// A write failed or timed out: the peer is gone or not reading.
    dead: bool,
    win_start: Instant,
    win_n: u32,
}

impl Seat {
    fn new(w: TcpStream, side: Player) -> Seat {
        Seat {
            w,
            side,
            bad: 0,
            dead: false,
            win_start: Instant::now(),
            win_n: 0,
        }
    }
    fn send(&mut self, m: &ServerMsg) {
        if !self.dead && write_server(&mut self.w, m).is_err() {
            self.dead = true;
        }
    }
    /// Counts one chat line; true when the connection exceeded its rate.
    fn over_rate(&mut self, max: u32) -> bool {
        let now = Instant::now();
        if now.duration_since(self.win_start) >= Duration::from_secs(1) {
            self.win_start = now;
            self.win_n = 0;
        }
        self.win_n = self.win_n.saturating_add(1);
        self.win_n > max
    }
}

fn num(p: Player) -> u8 {
    p.idx() as u8 + 1
}

fn send(w: &mut TcpStream, m: &ServerMsg) {
    let _ = write_server(w, m);
}

type PerIp = Arc<Mutex<HashMap<IpAddr, usize>>>;

struct PendingGuard(Arc<AtomicUsize>, PerIp, IpAddr);
impl Drop for PendingGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
        let mut m = self.1.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = m.get_mut(&self.2) {
            *n -= 1;
            if *n == 0 {
                m.remove(&self.2);
            }
        }
    }
}

/// Comparison whose time does not depend on where the strings first differ.
fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut d = (a.len() ^ b.len()) as u32;
    for i in 0..a.len().max(b.len()) {
        d |= (*a.get(i).unwrap_or(&0) ^ *b.get(i).unwrap_or(&0)) as u32;
    }
    d == 0
}

/// A token travels as one HELLO word: 1..=128 visible, non-space characters.
pub fn valid_token(t: &str) -> bool {
    !t.is_empty()
        && t.chars().count() <= 128
        && !t.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn handshake(s: TcpStream, to: Duration, token: Option<&str>, tx: &mpsc::SyncSender<Ev>) {
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    let _ = s.set_nodelay(true);
    let Ok(rs) = s.try_clone() else { return };
    let mut r = BufReader::new(Rd {
        s: rs,
        deadline: Some(after(to)),
    });
    let mut w = s;
    match read_line_capped(&mut r, MAX_LINE) {
        Ok(Line::Text(t)) => match parse_client(&t) {
            Ok(ClientMsg::Hello(v)) if v.split_whitespace().next() == Some(VERSION) => {
                if let Some(want) = token {
                    let got = v.split_whitespace().nth(1).unwrap_or("");
                    if !ct_eq(got, want) {
                        send(&mut w, &ServerMsg::Err("token lipsă sau greșit".into()));
                        let _ = w.shutdown(std::net::Shutdown::Both);
                        return;
                    }
                }
                send(&mut w, &ServerMsg::Hello);
                r.get_mut().deadline = None;
                let _ = w.set_read_timeout(None);
                let _ = tx.send(Ev::Joined(w, r));
                return;
            }
            Ok(ClientMsg::Hello(_)) => send(
                &mut w,
                &ServerMsg::Err(format!("versiune neacceptată; folosiți {VERSION}")),
            ),
            _ => send(&mut w, &ServerMsg::Err("se aștepta HELLO".into())),
        },
        _ => send(&mut w, &ServerMsg::Err("HELLO invalid sau expirat".into())),
    }
    let _ = w.shutdown(std::net::Shutdown::Both);
}

fn reader_thread(i: usize, mut r: BufReader<Rd>, tx: mpsc::SyncSender<Ev>) {
    loop {
        let ev = match read_line_capped(&mut r, MAX_LINE) {
            Ok(Line::Text(t)) => Ev::Line(i, t),
            Ok(Line::TooLong) => Ev::Bad(i, "linie prea lungă"),
            Ok(Line::BadUtf8) => Ev::Bad(i, "UTF-8 invalid"),
            Ok(Line::Eof) | Err(_) => {
                let _ = tx.send(Ev::Eof);
                return;
            }
        };
        if tx.send(ev).is_err() {
            return;
        }
    }
}

fn state_text(game: &mut dyn GameObj, p: Player) -> String {
    game.set_viewer(Some(p));
    game.render()
}

fn send_states(game: &mut dyn GameObj, seats: &mut [Seat], spy: &mut Option<Spy>) {
    let turn = if game.outcome().is_some() {
        0
    } else {
        num(game.to_move())
    };
    for s in seats.iter_mut() {
        let text = state_text(game, s.side);
        if let Some(f) = spy {
            let other = state_text(game, s.side.other());
            f(s.side, &text, &other);
        }
        s.send(&ServerMsg::State {
            turn,
            lines: state_lines(&text),
        });
    }
}

/// Render text as protocol lines: bounded count and length (valid UTF-8 cut).
fn state_lines(text: &str) -> Vec<String> {
    text.lines()
        .take(MAX_STATE_LINES)
        .map(|l| l.chars().take(8000).collect())
        .collect()
}

fn outcome_word(o: Outcome) -> &'static str {
    match o {
        Outcome::Win(Player::One) => "win1",
        Outcome::Win(Player::Two) => "win2",
        Outcome::Draw => "draw",
    }
}

fn finish(seats: &mut [Seat], outcome: Option<Outcome>, reason: &str) -> GameResult {
    let word = outcome.map(outcome_word).unwrap_or("aborted");
    for s in seats.iter_mut() {
        s.send(&ServerMsg::End {
            outcome: word.into(),
            reason: reason.into(),
        });
        let _ = s.w.shutdown(std::net::Shutdown::Both);
    }
    GameResult {
        outcome,
        reason: reason.into(),
    }
}

/// Runs one game on `listener`: accepts two players, plays, returns the result.
/// The first player to connect is the host.
pub fn serve(
    listener: TcpListener,
    id: &str,
    seed: u64,
    mut cfg: ServerCfg,
) -> io::Result<GameResult> {
    let p = polytabletop_games::find(id)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("joc necunoscut: {id}")))?;
    let mut game = (p.make)();
    let host_side = cfg
        .host_side
        .unwrap_or(if Rng::new(seed ^ 0x51DE).next_u64() & 1 == 0 {
            Player::One
        } else {
            Player::Two
        });
    let (tx, rx) = mpsc::sync_channel::<Ev>(EVENT_QUEUE);
    let stop = Arc::new(AtomicBool::new(false));
    listener.set_nonblocking(true)?;
    {
        let (tx, stop, to) = (tx.clone(), stop.clone(), cfg.hello_timeout);
        let token: Option<Arc<str>> = cfg.token.clone().map(Arc::from);
        let pending = Arc::new(AtomicUsize::new(0));
        let per_ip: PerIp = Arc::new(Mutex::new(HashMap::new()));
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut s, peer)) => {
                        let _ = s.set_nonblocking(false);
                        let ip = peer.ip();
                        let too_many = {
                            let mut m = per_ip.lock().unwrap_or_else(|e| e.into_inner());
                            let n = m.entry(ip).or_insert(0);
                            if *n >= MAX_PENDING_PER_IP
                                || pending.load(Ordering::SeqCst) >= MAX_PENDING_HANDSHAKES
                            {
                                if *n == 0 {
                                    m.remove(&ip);
                                }
                                true
                            } else {
                                *n += 1;
                                false
                            }
                        };
                        if too_many {
                            let _ = s.set_write_timeout(Some(Duration::from_millis(200)));
                            send(&mut s, &ServerMsg::Err("prea multe conexiuni".into()));
                            continue;
                        }
                        pending.fetch_add(1, Ordering::SeqCst);
                        let (tx, g, token) = (
                            tx.clone(),
                            PendingGuard(pending.clone(), per_ip.clone(), ip),
                            token.clone(),
                        );
                        let spawned = std::thread::Builder::new().spawn(move || {
                            let _g = g;
                            handshake(s, to, token.as_deref(), &tx)
                        });
                        let _ = spawned; // on failure the guard dropped with the closure
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(100)),
                }
            }
        });
    }
    // A panic anywhere in the game loop (game code on hostile input) aborts this
    // game with an error instead of unwinding through the caller.
    let r = catch_unwind(AssertUnwindSafe(|| {
        run(&mut game, id, seed, host_side, &mut cfg, &rx, &tx)
    }))
    .unwrap_or(GameResult {
        outcome: None,
        reason: "eroare internă".into(),
    });
    stop.store(true, Ordering::SeqCst);
    Ok(r)
}

fn abort_dead(seats: &mut [Seat]) -> Option<GameResult> {
    if seats.iter().any(|s| s.dead) {
        Some(finish(seats, None, "adversarul nu mai răspunde"))
    } else {
        None
    }
}

fn run(
    game: &mut Box<dyn GameObj>,
    id: &str,
    seed: u64,
    host_side: Player,
    cfg: &mut ServerCfg,
    rx: &mpsc::Receiver<Ev>,
    tx: &mpsc::SyncSender<Ev>,
) -> GameResult {
    let mut seats: Vec<Seat> = Vec::new();
    let wait_until = cfg.wait_timeout.map(after);
    // Phase 1: wait for two players.
    while seats.len() < 2 {
        let t = match wait_until {
            Some(u) => u.saturating_duration_since(Instant::now()),
            None => Duration::from_secs(3600),
        };
        let ev = rx.recv_timeout(t);
        let (i, why) = match ev {
            Ok(Ev::Joined(w, r)) => {
                let i = seats.len();
                let side = if i == 0 { host_side } else { host_side.other() };
                let tx = tx.clone();
                std::thread::spawn(move || reader_thread(i, r, tx));
                seats.push(Seat::new(w, side));
                continue;
            }
            Ok(Ev::Line(i, l)) => {
                let m = match parse_client(&l) {
                    Ok(ClientMsg::Quit) => {
                        return finish(&mut seats, None, "jucătorul a plecat înainte de start");
                    }
                    Ok(ClientMsg::Chat(_)) => "încă se așteaptă adversarul".to_string(),
                    _ => "jocul nu a început".to_string(),
                };
                (i, m)
            }
            Ok(Ev::Bad(i, why)) => (i, why.to_string()),
            Ok(Ev::Eof) => return finish(&mut seats, None, "jucătorul a plecat înainte de start"),
            Err(RecvTimeoutError::Timeout) => {
                if wait_until.is_some() {
                    return finish(&mut seats, None, "nimeni nu s-a alăturat la timp");
                }
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => {
                return finish(&mut seats, None, "eroare internă")
            }
        };
        if strike(&mut seats[i], cfg.max_bad, &why) {
            return finish(
                &mut seats,
                None,
                "jucătorul a fost exclus (prea multe erori)",
            );
        }
        if let Some(r) = abort_dead(&mut seats) {
            return r;
        }
    }
    for s in seats.iter_mut() {
        s.send(&ServerMsg::Start {
            id: id.into(),
            seed,
            side: num(s.side),
        });
    }
    if guard(|| send_states(&mut **game, &mut seats, &mut cfg.spy)).is_err() {
        return finish(&mut seats, None, "eroare internă în joc");
    }
    if let Some(o) = game.outcome() {
        return finish(&mut seats, Some(o), "terminat");
    }
    let mut deadline = after(cfg.turn_timeout);
    // Phase 2: play.
    loop {
        if let Some(r) = abort_dead(&mut seats) {
            return r;
        }
        let ev = match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(e) => e,
            Err(RecvTimeoutError::Timeout) => {
                let loser = game.to_move();
                return finish(
                    &mut seats,
                    Some(Outcome::Win(loser.other())),
                    "timeout: mutarea nu a venit la timp",
                );
            }
            Err(RecvTimeoutError::Disconnected) => {
                return finish(&mut seats, None, "eroare internă")
            }
        };
        let (i, line) = match ev {
            Ev::Joined(mut w, _) => {
                let _ = w.set_write_timeout(Some(Duration::from_millis(200)));
                send(&mut w, &ServerMsg::Err("jocul este plin".into()));
                let _ = w.shutdown(std::net::Shutdown::Both);
                continue;
            }
            Ev::Eof => return finish(&mut seats, None, "adversarul s-a deconectat"),
            Ev::Bad(i, why) => {
                if strike(&mut seats[i], cfg.max_bad, why) {
                    return finish(
                        &mut seats,
                        None,
                        "adversarul a fost exclus (prea multe erori)",
                    );
                }
                continue;
            }
            Ev::Line(i, l) => (i, l),
        };
        let me = seats[i].side;
        match parse_client(&line) {
            Err(e) => {
                if strike(&mut seats[i], cfg.max_bad, &e) {
                    return finish(
                        &mut seats,
                        None,
                        "adversarul a fost exclus (prea multe erori)",
                    );
                }
            }
            Ok(ClientMsg::Hello(_)) => {
                seats[i].send(&ServerMsg::Err("HELLO a fost deja trimis".into()))
            }
            Ok(ClientMsg::Quit) => return finish(&mut seats, None, "adversarul a plecat"),
            Ok(ClientMsg::Chat(t)) => {
                if seats[i].over_rate(cfg.max_chat_rate) {
                    if strike(&mut seats[i], cfg.max_bad, "prea multe mesaje de chat") {
                        return finish(
                            &mut seats,
                            None,
                            "adversarul a fost exclus (prea multe mesaje)",
                        );
                    }
                    continue;
                }
                let o = 1 - i;
                seats[o].send(&ServerMsg::Chat {
                    side: num(me),
                    text: t,
                });
            }
            Ok(ClientMsg::State) => {
                let turn = num(game.to_move());
                match guard(|| state_text(&mut **game, me)) {
                    Ok(t) => seats[i].send(&ServerMsg::State {
                        turn,
                        lines: state_lines(&t),
                    }),
                    Err(()) => return finish(&mut seats, None, "eroare internă în joc"),
                }
            }
            Ok(ClientMsg::Legal) => {
                if game.to_move() != me {
                    seats[i].send(&ServerMsg::Err("nu este rândul tău".into()));
                } else {
                    game.set_viewer(Some(me));
                    match guard(|| game.legal_moves()) {
                        Ok(m) => seats[i].send(&ServerMsg::Legal(m)),
                        Err(()) => return finish(&mut seats, None, "eroare internă în joc"),
                    }
                }
            }
            Ok(ClientMsg::Move(t)) => {
                if game.to_move() != me {
                    seats[i].send(&ServerMsg::Err("nu este rândul tău".into()));
                    continue;
                }
                game.set_viewer(Some(me));
                // Snapshot: if game code panics on this input, the position is restored
                // and the move is refused (the panic counts as a bad line).
                let snap = game.clone_box();
                match guard(|| game.play(&t)) {
                    Err(()) => {
                        *game = snap;
                        if strike(
                            &mut seats[i],
                            cfg.max_bad,
                            "mutare respinsă (eroare internă)",
                        ) {
                            return finish(&mut seats, None, "adversarul a fost exclus");
                        }
                    }
                    Ok(Err(e)) => seats[i].send(&ServerMsg::Err(e)),
                    Ok(Ok(c)) => {
                        seats[i].send(&ServerMsg::Ok(c));
                        if guard(|| send_states(&mut **game, &mut seats, &mut cfg.spy)).is_err() {
                            return finish(&mut seats, None, "eroare internă în joc");
                        }
                        if let Some(o) = game.outcome() {
                            return finish(&mut seats, Some(o), "terminat");
                        }
                        deadline = after(cfg.turn_timeout);
                    }
                }
            }
        }
    }
}

/// Counts a bad line; true when the connection exceeded its allowance.
fn strike(s: &mut Seat, max: u32, why: &str) -> bool {
    s.bad += 1;
    s.send(&ServerMsg::Err(why.to_string()));
    s.bad >= max
}

// ---------------------------------------------------------------- client

/// Text from the peer, safe to print on a terminal: control characters (ESC
/// sequences, BEL, ...) are dropped; a server cannot script the client's terminal.
fn term_safe(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .collect()
}

/// Plays as a terminal client. `input` provides the user's lines; output goes to `out`.
pub fn run_client<R, W>(addr: &str, input: R, out: &mut W) -> io::Result<GameResult>
where
    R: BufRead + Send + 'static,
    W: Write,
{
    run_client_with(addr, None, input, out)
}

/// Like `run_client`, sending `token` in the HELLO line when the server requires one.
pub fn run_client_with<R, W>(
    addr: &str,
    token: Option<&str>,
    input: R,
    out: &mut W,
) -> io::Result<GameResult>
where
    R: BufRead + Send + 'static,
    W: Write,
{
    // Every resolved address is tried (`localhost` may give ::1 before 127.0.0.1).
    let mut last = io::Error::new(io::ErrorKind::InvalidInput, "adresă invalidă");
    let mut conn = None;
    for sock in addr.to_socket_addrs()? {
        match TcpStream::connect_timeout(&sock, Duration::from_secs(10)) {
            Ok(s) => {
                conn = Some(s);
                break;
            }
            Err(e) => last = e,
        }
    }
    let s = conn.ok_or(last)?;
    let _ = s.set_nodelay(true);
    let mut w = s.try_clone()?;
    let mut r = BufReader::new(s);
    match token {
        Some(t) if valid_token(t) => write_client(&mut w, &format!("HELLO {VERSION} {t}"))?,
        Some(_) => return Err(io::Error::new(io::ErrorKind::InvalidInput, "token invalid")),
        None => write_client(&mut w, &format!("HELLO {VERSION}"))?,
    }
    // A server that accepts but never answers must not hang the client forever.
    let _ = w.set_read_timeout(Some(Duration::from_secs(10)));
    let hello = read_server(&mut r);
    let _ = w.set_read_timeout(None);
    match hello? {
        Some(ServerMsg::Hello) => {}
        Some(ServerMsg::Err(e)) => return Err(io::Error::other(clean(&e))),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "serverul nu răspunde cu HELLO",
            ))
        }
    }
    let mut uw = w.try_clone()?;
    std::thread::spawn(move || {
        let mut input = input;
        loop {
            let l = match read_line_capped(&mut input, MAX_LINE) {
                Ok(Line::Text(l)) => l,
                // Overlong / non-UTF-8 input line: skip it, keep playing.
                Ok(Line::TooLong | Line::BadUtf8) => continue,
                // stdin closed: no further input can come, so leave the game cleanly
                // instead of waiting for the turn timeout.
                _ => {
                    let _ = write_client(&mut uw, "QUIT");
                    return;
                }
            };
            let l = l.trim();
            let msg = match l {
                "" => continue,
                "?" => "LEGAL".to_string(),
                "q" | "quit" => "QUIT".to_string(),
                "state" => "STATE".to_string(),
                // `get` (not slicing): byte 5 may fall inside a multi-byte character.
                _ if l.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("chat ")) => l.to_string(),
                _ => format!("MOVE {l}"),
            };
            if write_client(&mut uw, &msg).is_err() {
                return;
            }
        }
    });
    let mut side = 0u8;
    loop {
        let Some(m) = read_server(&mut r)? else {
            writeln!(out, "Conexiune închisă.")?;
            return Ok(GameResult {
                outcome: None,
                reason: "conexiune închisă".into(),
            });
        };
        match m {
            ServerMsg::Hello => {}
            ServerMsg::Start { id, seed, side: sd } => {
                side = sd;
                writeln!(out, "Joc {id} (seed {seed}); ești Jucătorul {sd}.")?;
            }
            ServerMsg::State { turn, lines } => {
                for l in &lines {
                    writeln!(out, "{}", term_safe(l))?;
                }
                match turn {
                    0 => {}
                    t if t == side => {
                        writeln!(out, "Rândul tău > (? = mutări, chat TEXT, q = ieșire)")?
                    }
                    _ => writeln!(out, "Aștepți adversarul...")?,
                }
            }
            ServerMsg::Ok(t) => writeln!(out, "Ai jucat: {}", term_safe(&t))?,
            ServerMsg::Err(e) => writeln!(out, "Eroare: {}", term_safe(&e))?,
            ServerMsg::Legal(v) => writeln!(out, "Mutări: {}", term_safe(&v.join(" ")))?,
            ServerMsg::Chat { side, text } => {
                writeln!(out, "[Jucător {side}] {}", term_safe(&text))?
            }
            ServerMsg::End { outcome, reason } => {
                let o = match outcome.as_str() {
                    "win1" => Some(Outcome::Win(Player::One)),
                    "win2" => Some(Outcome::Win(Player::Two)),
                    "draw" => Some(Outcome::Draw),
                    _ => None,
                };
                let txt = match outcome.as_str() {
                    "win1" => "Câștigă Jucătorul 1.",
                    "win2" => "Câștigă Jucătorul 2.",
                    "draw" => "Remiză.",
                    _ => "Joc întrerupt.",
                };
                writeln!(out, "{txt} ({})", term_safe(&reason))?;
                return Ok(GameResult { outcome: o, reason });
            }
        }
        out.flush()?;
    }
}

// ---------------------------------------------------------------- CLI

fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}

/// `polytabletop host ID [--port P] [--seed N] [--side 1|2|random] [--timeout SECS] [--bind ADDR] [--token T]`
pub fn cmd_host(args: &[String]) -> i32 {
    let Some(id) = args.first() else {
        eprintln!(
            "Folosire: polytabletop host ID [--port P] [--seed N] [--side 1|2|random] [--timeout SECS] [--bind ADDR] [--token T]"
        );
        return 2;
    };
    if polytabletop_games::find(id).is_none() {
        eprintln!("Joc necunoscut: {id}. Încearcă `polytabletop list`.");
        return 2;
    }
    let port: u16 = match opt(args, "--port").map(str::parse) {
        None => 7878,
        Some(Ok(p)) => p,
        Some(Err(_)) => {
            eprintln!("--port așteaptă un număr 0-65535.");
            return 2;
        }
    };
    let seed = match opt(args, "--seed").map(str::parse::<u64>) {
        None => Rng::from_clock().next_u64() % 1_000_000,
        Some(Ok(n)) => n,
        Some(Err(_)) => {
            eprintln!("--seed așteaptă un număr întreg fără semn.");
            return 2;
        }
    };
    let host_side = match opt(args, "--side") {
        None | Some("1") => Some(Player::One),
        Some("2") => Some(Player::Two),
        Some("random") => None,
        Some(_) => {
            eprintln!("--side: 1, 2 sau random.");
            return 2;
        }
    };
    let timeout = match opt(args, "--timeout").map(str::parse::<u64>) {
        None => 600,
        Some(Ok(t)) if t > 0 => t,
        _ => {
            eprintln!("--timeout așteaptă un număr întreg de secunde (> 0).");
            return 2;
        }
    };
    // Safe by default: only this machine can connect. `--bind 0.0.0.0` opens the game to the
    // network (use it with `--token`).
    let bind = opt(args, "--bind").unwrap_or("127.0.0.1");
    let Ok(bind_ip) = bind.parse::<IpAddr>() else {
        eprintln!("--bind așteaptă o adresă IP (ex. 127.0.0.1, 0.0.0.0, ::).");
        return 2;
    };
    let token = opt(args, "--token").map(str::to_string).or_else(|| {
        std::env::var("POLYTABLETOP_TOKEN")
            .ok()
            .filter(|t| !t.is_empty())
    });
    if let Some(t) = &token {
        if !valid_token(t) {
            eprintln!("--token: 1-128 caractere fără spații sau caractere de control.");
            return 2;
        }
    }
    Rng::set_global_seed(Some(seed));
    let listener = match TcpListener::bind((bind_ip, port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Nu pot asculta pe {bind}:{port}: {e}");
            return 1;
        }
    };
    if !bind_ip.is_loopback() && token.is_none() {
        eprintln!(
            "Atenție: serverul este deschis rețelei fără --token; oricine ajunge la port poate juca."
        );
    }
    let local = listener.local_addr().map(|a| a.port()).unwrap_or(port);
    let cfg = ServerCfg {
        host_side,
        turn_timeout: Duration::from_secs(timeout),
        token: token.clone(),
        ..ServerCfg::default()
    };
    let id2 = id.clone();
    let srv = std::thread::spawn(move || serve(listener, &id2, seed, cfg));
    // The host plays through its own connection, made first so it takes the host seat.
    let own_ip: IpAddr = match (bind_ip.is_unspecified(), bind_ip.is_ipv6()) {
        (false, _) => bind_ip,
        (true, true) => IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
        (true, false) => IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
    };
    let addr = std::net::SocketAddr::new(own_ip, local).to_string();
    println!(
        "Aștept adversarul pe portul {local}; el rulează: polytabletop join <IP-ul-tău>:{local}"
    );
    let res = run_client_with(
        &addr,
        token.as_deref(),
        BufReader::new(io::stdin()),
        &mut io::stdout(),
    );
    match res {
        Ok(_) => {
            let _ = srv.join();
            0
        }
        Err(e) => {
            // Do not wait for the server thread: it may still be waiting for an opponent.
            eprintln!("Eroare de rețea: {e}");
            1
        }
    }
}

/// `polytabletop join HOST:PORT`
pub fn cmd_join(args: &[String]) -> i32 {
    let Some(addr) = args.first() else {
        eprintln!("Folosire: polytabletop join HOST:PORT [--token T]");
        return 2;
    };
    let token = opt(args, "--token").map(str::to_string).or_else(|| {
        std::env::var("POLYTABLETOP_TOKEN")
            .ok()
            .filter(|t| !t.is_empty())
    });
    match run_client_with(
        addr,
        token.as_deref(),
        BufReader::new(io::stdin()),
        &mut io::stdout(),
    ) {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("Eroare de rețea: {e}");
            1
        }
    }
}
