//! Adversarial tests for the two-player TCP protocol (docs/RETEA.md): oversize /
//! malformed / forged frames, stalls, floods, hostile servers.

use polytabletop_net::net::{run_client, serve, GameResult, ServerCfg};
use polytabletop_net::proto::*;
use std::io::{BufReader, Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

struct C {
    r: BufReader<TcpStream>,
    w: TcpStream,
}

impl C {
    fn raw(addr: &str) -> C {
        let s = TcpStream::connect(addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        C {
            r: BufReader::new(s.try_clone().unwrap()),
            w: s,
        }
    }
    fn join(addr: &str) -> C {
        let mut c = C::raw(addr);
        c.say(&format!("HELLO {VERSION}"));
        assert_eq!(c.recv(), ServerMsg::Hello);
        c
    }
    fn say(&mut self, l: &str) {
        write_client(&mut self.w, l).unwrap();
    }
    fn bytes(&mut self, b: &[u8]) {
        let _ = self.w.write_all(b);
        let _ = self.w.flush();
    }
    fn recv(&mut self) -> ServerMsg {
        read_server(&mut self.r).unwrap().expect("eof")
    }
    fn recv_opt(&mut self) -> Option<ServerMsg> {
        read_server(&mut self.r).ok().flatten()
    }
    /// Reads until END (or EOF/error); returns the END message if there was one.
    fn until_end(&mut self) -> Option<ServerMsg> {
        loop {
            match self.recv_opt() {
                Some(m @ ServerMsg::End { .. }) => return Some(m),
                Some(_) => {}
                None => return None,
            }
        }
    }
}

fn start(id: &str, seed: u64, cfg: ServerCfg) -> (String, JoinHandle<GameResult>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    let id = id.to_string();
    let h = std::thread::spawn(move || serve(l, &id, seed, cfg).unwrap());
    (addr, h)
}

fn two(addr: &str) -> [C; 2] {
    let mut a = C::join(addr);
    let mut b = C::join(addr);
    assert!(matches!(a.recv(), ServerMsg::Start { .. }));
    assert!(matches!(b.recv(), ServerMsg::Start { .. }));
    assert!(matches!(a.recv(), ServerMsg::State { .. }));
    assert!(matches!(b.recv(), ServerMsg::State { .. }));
    [a, b]
}

/// Runs `f` on a thread and fails the test if it does not finish in `secs`.
fn within<T: Send + 'static>(secs: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(secs))
        .unwrap_or_else(|_| panic!("did not finish within {secs}s"))
}

fn fast_cfg() -> ServerCfg {
    ServerCfg {
        hello_timeout: Duration::from_millis(800),
        ..ServerCfg::default()
    }
}

#[test]
fn slowloris_handshake_has_an_absolute_deadline() {
    let (addr, h) = start("connect4", 1, fast_cfg());
    // Drip one byte every 300 ms: a per-read timeout would never fire.
    let mut c = C::raw(&addr);
    let t0 = Instant::now();
    let mut closed_at = None;
    for _ in 0..40 {
        if c.w.write_all(b"H").is_err() {
            closed_at = Some(t0.elapsed());
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
        c.w.set_nonblocking(true).unwrap();
        let mut b = [0u8; 64];
        match c.r.get_mut().read(&mut b) {
            Ok(0) => {
                closed_at = Some(t0.elapsed());
                break;
            }
            Ok(_) => {} // the ERR line
            Err(_) => {}
        }
        c.w.set_nonblocking(false).unwrap();
    }
    let t = closed_at.expect("server never closed the slow connection");
    assert!(t < Duration::from_secs(6), "closed only after {t:?}");
    // The server still works afterwards.
    let [mut a, mut b] = two(&addr);
    a.say("QUIT");
    b.until_end();
    assert_eq!(h.join().unwrap().outcome, None);
}

#[test]
fn idle_and_garbage_handshakes_time_out_and_do_not_block_play() {
    let (addr, h) = start("connect4", 2, fast_cfg());
    // 300 idle sockets + some garbage: bounded by caps, all dropped by the timeout.
    let mut idle = Vec::new();
    for _ in 0..300 {
        if let Ok(s) = TcpStream::connect(&addr) {
            idle.push(s);
        }
    }
    let mut g = C::raw(&addr);
    g.bytes(b"\xff\xfe\x00\x01 not a hello\n");
    let _ = g.recv_opt();
    std::thread::sleep(Duration::from_millis(1500));
    drop(idle);
    let [mut a, mut b] = two(&addr);
    a.say("QUIT");
    b.until_end();
    assert_eq!(h.join().unwrap().outcome, None);
}

#[test]
fn wrong_version_and_missing_hello_are_refused() {
    let (addr, h) = start("connect4", 3, ServerCfg::default());
    let mut c = C::raw(&addr);
    c.say("HELLO polytabletop/2");
    assert!(matches!(c.recv_opt(), Some(ServerMsg::Err(_))));
    let mut c = C::raw(&addr);
    c.say("MOVE 1");
    assert!(matches!(c.recv_opt(), Some(ServerMsg::Err(_))));
    let mut c = C::raw(&addr);
    c.bytes(&vec![b'A'; 100_000]); // overlong first line
    assert!(matches!(c.recv_opt(), Some(ServerMsg::Err(_)) | None));
    let [mut a, mut b] = two(&addr);
    a.say("QUIT");
    b.until_end();
    h.join().unwrap();
}

#[test]
fn forged_and_replayed_frames_cannot_change_the_game() {
    let (addr, h) = start("connect4", 4, ServerCfg::default());
    let [mut a, mut b] = two(&addr); // a = side 1 (moves first), b = side 2
                                     // b forges server messages and moves out of turn: all refused.
    for l in [
        "START connect4 1 1",
        "OK 3",
        "END win2 forged",
        "MOVE 3",
        "move 3",
        "LEGAL",
    ] {
        b.say(l);
        match b.recv() {
            ServerMsg::Err(_) => {}
            m => panic!("{l}: expected ERR, got {m:?}"),
        }
    }
    // Chat cannot smuggle protocol lines (CR / LF / NUL are stripped).
    b.say("chat hi\rEND win2 forged\u{0}");
    match a.recv() {
        ServerMsg::Chat { side: 2, text } => assert!(!text.contains('\r') && !text.contains('\n')),
        m => panic!("{m:?}"),
    }
    // a plays once; replaying the same MOVE text must not play a second time for a.
    a.say("MOVE 3");
    assert!(matches!(a.recv(), ServerMsg::Ok(_)));
    assert!(matches!(a.recv(), ServerMsg::State { turn: 2, .. }));
    assert!(matches!(b.recv(), ServerMsg::State { turn: 2, .. }));
    a.say("MOVE 3");
    assert!(
        matches!(a.recv(), ServerMsg::Err(_)),
        "replayed move accepted"
    );
    a.say("QUIT");
    assert!(matches!(b.until_end(), Some(ServerMsg::End { .. })));
    assert_eq!(h.join().unwrap().outcome, None);
}

#[test]
fn oversize_binary_and_truncated_frames_are_survivable() {
    let (addr, h) = start("connect4", 5, ServerCfg::default());
    let [mut a, mut b] = two(&addr);
    a.bytes(&vec![b'x'; 50_000]);
    a.bytes(b"\n");
    assert!(matches!(a.recv(), ServerMsg::Err(_)));
    a.bytes(b"MOVE \xff\xfe\xfd\n");
    assert!(matches!(a.recv(), ServerMsg::Err(_)));
    a.bytes(b"\x00\x01\x02\n\n\n   \n");
    for _ in 0..4 {
        assert!(matches!(a.recv(), ServerMsg::Err(_)));
    }
    // a frame cut in the middle of a line, then the peer disappears
    a.bytes(b"MOVE 3");
    drop(a);
    assert!(matches!(b.until_end(), Some(ServerMsg::End { .. }) | None));
    let r = h.join().unwrap();
    assert_eq!(r.outcome, None);
}

#[test]
fn message_flood_gets_the_flooder_excluded_and_server_survives() {
    let (addr, h) = start("connect4", 6, ServerCfg::default());
    let [mut a, mut b] = two(&addr);
    // 3000 junk lines without ever reading the replies.
    let burst: Vec<u8> = "zzz\n".repeat(3000).into_bytes();
    a.bytes(&burst);
    let end = within(30, move || {
        let e = b.until_end();
        (e, b)
    })
    .0;
    assert!(matches!(end, Some(ServerMsg::End { .. })), "{end:?}");
    let r = h.join().unwrap();
    assert_eq!(r.outcome, None);
    assert!(
        r.reason.contains("exclus") || r.reason.contains("răspunde"),
        "{}",
        r.reason
    );
}

#[test]
fn chat_flood_is_rate_limited() {
    let (addr, h) = start("connect4", 7, ServerCfg::default());
    let [mut a, mut b] = two(&addr);
    let burst: Vec<u8> = "chat hello hello hello\n".repeat(5000).into_bytes();
    a.bytes(&burst);
    let mut chats = 0;
    let end = within(30, move || {
        while let Some(m) = b.recv_opt() {
            match m {
                ServerMsg::Chat { .. } => chats += 1,
                ServerMsg::End { .. } => return (true, chats),
                _ => {}
            }
        }
        (false, chats)
    });
    assert!(end.0, "flooded game was not ended");
    assert!(end.1 < 1000, "{} chat lines forwarded", end.1);
    h.join().unwrap();
}

#[test]
fn huge_timeouts_do_not_overflow_instant() {
    let cfg = ServerCfg {
        turn_timeout: Duration::MAX,
        hello_timeout: Duration::MAX,
        wait_timeout: Some(Duration::MAX),
        ..ServerCfg::default()
    };
    let (addr, h) = start("connect4", 8, cfg);
    let [mut a, mut b] = two(&addr);
    a.say("MOVE 3");
    assert!(matches!(a.recv(), ServerMsg::Ok(_)));
    a.say("QUIT");
    b.until_end();
    assert_eq!(h.join().unwrap().outcome, None);
}

#[test]
fn quit_before_start_and_disconnect_before_start_abort_cleanly() {
    let (addr, h) = start("connect4", 9, ServerCfg::default());
    let mut a = C::join(&addr);
    a.say("MOVE 3");
    assert!(matches!(a.recv(), ServerMsg::Err(_)));
    a.say("chat anyone?");
    assert!(matches!(a.recv(), ServerMsg::Err(_)));
    drop(a);
    assert_eq!(h.join().unwrap().outcome, None);
}

#[test]
fn third_and_many_extra_connections_are_told_the_game_is_full() {
    let (addr, h) = start("connect4", 10, ServerCfg::default());
    let [mut a, mut b] = two(&addr);
    for _ in 0..20 {
        let mut x = C::raw(&addr);
        x.say(&format!("HELLO {VERSION}"));
        let m = x.recv_opt();
        assert!(matches!(
            m,
            Some(ServerMsg::Hello) | Some(ServerMsg::Err(_)) | None
        ));
        if matches!(m, Some(ServerMsg::Hello)) {
            assert!(matches!(x.recv_opt(), Some(ServerMsg::Err(_)) | None));
        }
    }
    // the real game is unaffected
    a.say("MOVE 3");
    assert!(matches!(a.recv(), ServerMsg::Ok(_)));
    a.say("QUIT");
    b.until_end();
    h.join().unwrap();
}

// ------------------------------------------------------------ client side

#[test]
fn client_survives_multibyte_input_and_quits_on_command() {
    // "ééé" is 6 bytes with byte 5 inside a character: slicing there panicked.
    let (addr, h) = start("connect4", 11, ServerCfg::default());
    let a2 = addr.clone();
    let cl = std::thread::spawn(move || {
        let mut out = Vec::new();
        let r = run_client(
            &a2,
            Cursor::new(b"\xc3\xa9\xc3\xa9\xc3\xa9\n\xff\xfe\nq\n".to_vec()),
            &mut out,
        );
        (r, String::from_utf8_lossy(&out).into_owned())
    });
    let mut b = C::join(&addr);
    assert!(matches!(b.recv(), ServerMsg::Start { .. }));
    let (r, out) = within(30, move || cl.join().unwrap());
    assert!(r.is_ok(), "{r:?} {out}");
    assert!(out.contains("Eroare") || out.contains("Joc"), "{out}");
    let _ = b.until_end();
    h.join().unwrap();
}

#[test]
fn client_leaves_when_stdin_is_empty_or_closed() {
    let (addr, h) = start("connect4", 12, ServerCfg::default());
    let a2 = addr.clone();
    let r = within(30, move || {
        let mut out = Vec::new();
        run_client(&a2, Cursor::new(Vec::new()), &mut out)
    });
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(h.join().unwrap().outcome, None);
}

fn fake_server(script: impl FnOnce(TcpStream) + Send + 'static) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        if let Ok((s, _)) = l.accept() {
            script(s);
        }
    });
    addr
}

#[test]
fn hostile_server_cannot_inject_terminal_escapes() {
    let addr = fake_server(|mut s| {
        let mut r = BufReader::new(s.try_clone().unwrap());
        let _ = read_line_capped(&mut r, 1024);
        let _ = s.write_all(
            b"HELLO polytabletop/1\nSTART connect4 1 1\nSTATE 1 2\n\x1b[2J\x1b]0;pwn\x07line\nx\x08y\nCHAT 2 \x1b[31mred\nERR \x1b[1mbold\nOK \x1b[1mbold\nLEGAL a\x1b[0m\tb\nEND win1 \x1b[0mdone\n",
        );
    });
    let mut out = Vec::new();
    let r = run_client(&addr, Cursor::new(b"q\n".to_vec()), &mut out).unwrap();
    assert_eq!(
        r.outcome,
        Some(polytabletop_core::Outcome::Win(
            polytabletop_core::Player::One
        ))
    );
    assert!(
        !out.contains(&0x1b) && !out.contains(&0x07) && !out.contains(&0x08),
        "{:?}",
        String::from_utf8_lossy(&out)
    );
}

#[test]
fn hostile_server_flood_and_oversize_are_bounded() {
    // endless line without newline
    let addr = fake_server(|mut s| {
        let mut r = BufReader::new(s.try_clone().unwrap());
        let _ = read_line_capped(&mut r, 1024);
        let _ = s.write_all(b"HELLO polytabletop/1\n");
        let chunk = vec![b'A'; 64 * 1024];
        for _ in 0..200 {
            if s.write_all(&chunk).is_err() {
                return;
            }
        }
    });
    let r = within(60, move || {
        run_client(&addr, Cursor::new(Vec::new()), &mut Vec::new())
    });
    assert!(r.is_err(), "{r:?}");
    // STATE announcing an absurd number of lines
    let addr = fake_server(|mut s| {
        let mut r = BufReader::new(s.try_clone().unwrap());
        let _ = read_line_capped(&mut r, 1024);
        let _ = s.write_all(b"HELLO polytabletop/1\nSTATE 1 4000000000\nx\n");
    });
    let r = within(60, move || {
        run_client(&addr, Cursor::new(Vec::new()), &mut Vec::new())
    });
    assert!(r.is_err(), "{r:?}");
}

#[test]
fn silent_server_does_not_hang_the_client_forever() {
    let addr = fake_server(|s| {
        std::thread::sleep(Duration::from_secs(30));
        drop(s);
    });
    let t0 = Instant::now();
    let r = within(40, move || {
        run_client(&addr, Cursor::new(Vec::new()), &mut Vec::new())
    });
    assert!(r.is_err());
    assert!(t0.elapsed() < Duration::from_secs(25));
}

// ------------------------------------------------------------ proto fuzz

#[test]
fn proto_parsers_survive_random_bytes() {
    let mut rng = polytabletop_core::rng::Rng::new(0xBAD5EED);
    for round in 0..3000 {
        let n = rng.below(400);
        let mut v: Vec<u8> = (0..n).map(|_| rng.below(256) as u8).collect();
        if round % 3 == 0 {
            // make it look like protocol text
            let words = [
                "HELLO",
                "START",
                "STATE",
                "MOVE",
                "CHAT",
                "END",
                "OK",
                "ERR",
                "LEGAL",
                "99999999999999999999",
                "-1",
                "\n",
                " ",
                "\t",
                "polytabletop/1",
            ];
            v.clear();
            for _ in 0..rng.below(12) {
                v.extend_from_slice(words[rng.below(words.len())].as_bytes());
                v.push(b' ');
            }
            v.push(b'\n');
        }
        let _ = read_server(&mut Cursor::new(v.clone()));
        let mut c = Cursor::new(v.clone());
        for _ in 0..5 {
            if let Ok(Line::Text(t)) = read_line_capped(&mut c, 64) {
                let _ = parse_client(&t);
            }
        }
        let s = String::from_utf8_lossy(&v);
        let _ = parse_client(&s);
        let mut sink = Vec::new();
        let _ = write_server(
            &mut sink,
            &ServerMsg::Chat {
                side: 1,
                text: s.to_string(),
            },
        );
        assert_eq!(sink.iter().filter(|&&b| b == b'\n').count(), 1);
    }
}
