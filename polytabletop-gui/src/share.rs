//! Partajare fără rețea și fără telemetrie: legături către poziție / joc, export text, deschidere în browser
//! sau e-mail prin programe fixe (fără shell). Legătura de poziție folosește parametrii paginii `/play/`
//! (`?g=ID&lang=xx`) la care adaugă `seed`, `h`, `mv` (mutările, codificate procentual, separate prin `~`)
//! și `c` (verificare FNV a stării).
//!
//! Format: `https://polytabletop.chiuta.ro/play/?g=ID&lang=ro&seed=N&h=1&mv=e2e4~e7e5&c=0123456789abcdef`
//! unde `seed` este valoarea dată lui `Rng::set_global_seed` înainte de crearea jocului.

use crate::gui_i18n::{tr, trf};
use crate::journal::fnv;
use polytabletop_core::rng::Rng;
use polytabletop_core::{GameObj, Player};
use polytabletop_games::Playable;
use std::sync::Mutex;

pub const BASE: &str = "https://polytabletop.chiuta.ro";
/// Cea mai lungă legătură de poziție produsă (caractere); peste, se oferă doar legătura cu sămânța.
pub const MAX_LINK: usize = 6000;
/// Cele mai multe mutări acceptate dintr-o legătură.
pub const MAX_MOVES: usize = 5000;
/// Cea mai lungă legătură citită.
pub const MAX_IN: usize = 200_000;

/// Poziția dintr-o legătură.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub id: String,
    pub seed: u64,
    pub human: Option<Player>,
    pub moves: Vec<String>,
    pub lang: Option<String>,
    pub check: u64,
}

// ───────────── sămânță ─────────────

/// (sămânța dată în linia de comandă, câte jocuri s-au creat)
static GLOBAL: Mutex<(Option<u64>, u64)> = Mutex::new((None, 0));

/// `--seed N` din linia de comandă: partidele rămân reproductibile.
pub fn set_cli_seed(s: Option<u64>) {
    GLOBAL.lock().unwrap_or_else(|e| e.into_inner()).0 = s;
}

/// Sămânță nouă pentru o partidă.
pub fn new_seed() -> u64 {
    let _g = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    Rng::from_clock().next_u64()
}

/// Creează jocul cu amestecări / zaruri derivate din `seed`.
pub fn make_seeded(p: &Playable, seed: u64) -> Box<dyn GameObj> {
    let mut g = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    Rng::set_global_seed(Some(seed));
    let game = (p.make)();
    g.1 += 1;
    match g.0 {
        // `--seed`: fluxul rămâne determinist, dar diferit la fiecare joc nou
        Some(c) => Rng::set_global_seed(Some(c.wrapping_add(g.1))),
        None => Rng::set_global_seed(None),
    }
    game
}

/// Rezultatul unei reluări: jocul, verificarea stării și mutările cu jucătorul care le-a făcut.
pub type Replayed = (Box<dyn GameObj>, u64, Vec<(Player, String)>);

/// Joacă `moves` pe jocul creat din `seed`; întoarce jocul, verificarea stării (fără privitor: stare completă)
/// și textele mutărilor cu jucătorul care le-a făcut.
pub fn replay_seeded(p: &Playable, seed: u64, moves: &[String]) -> Result<Replayed, String> {
    let mut game = make_seeded(p, seed);
    let mut plays = Vec::with_capacity(moves.len());
    for (i, m) in moves.iter().enumerate() {
        let me = game.to_move();
        let t = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.play(m)))
            .map_err(|_| trf("replay_rejected", &[&(i + 1).to_string(), m, "panic"]))?
            .map_err(|e| trf("replay_rejected", &[&(i + 1).to_string(), m, &e]))?;
        plays.push((me, t));
    }
    let check = fnv(&game.render());
    Ok((game, check, plays))
}

// ───────────── codificare ─────────────

fn unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')
}

/// Codificare procentuală strictă (tot ce nu e `A-Za-z0-9-_.` devine `%XX`, inclusiv `~`).
pub fn enc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for &b in s.as_bytes() {
        if unreserved(b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

pub fn dec(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => {
                let h = s.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(h, 16).ok()?);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

fn human_code(h: Option<Player>) -> &'static str {
    match h {
        Some(Player::One) => "1",
        Some(Player::Two) => "2",
        None => "b",
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

// ───────────── legături ─────────────

/// Legătura către pagina jocului.
pub fn game_link(id: &str) -> String {
    format!("{BASE}/jocuri/{}.html", enc(id))
}

/// Legătura către joc cu sămânța (fără mutări): aceeași împărțire / aceleași zaruri.
pub fn seed_link(id: &str, lang: &str, seed: u64, human: Option<Player>) -> String {
    format!(
        "{BASE}/play/?g={}&lang={}&seed={seed}&h={}",
        enc(id),
        enc(lang),
        human_code(human)
    )
}

/// Legătura către poziție: joc + sămânță + toate mutările + verificare.
/// `None` dacă ar depăși [`MAX_LINK`] (atunci se folosește [`seed_link`]).
pub fn position_link(
    id: &str,
    lang: &str,
    seed: u64,
    human: Option<Player>,
    moves: &[String],
    check: u64,
) -> Option<String> {
    let mut s = seed_link(id, lang, seed, human);
    if !moves.is_empty() {
        s.push_str("&mv=");
        s.push_str(&moves.iter().map(|m| enc(m)).collect::<Vec<_>>().join("~"));
    }
    s.push_str(&format!("&c={check:016x}"));
    (s.len() <= MAX_LINK).then_some(s)
}

/// Legătură ilizibilă.
#[derive(Debug, PartialEq, Eq)]
pub struct BadLink;

/// Citește o legătură (URL întreg, doar interogarea, sau `#...`).
pub fn parse_link(text: &str) -> Result<Shared, BadLink> {
    let t = text.trim();
    if t.is_empty() || t.len() > MAX_IN {
        return Err(BadLink);
    }
    let q = match t.find('?') {
        Some(i) => &t[i + 1..],
        None => t.trim_start_matches('#'),
    };
    let q = q.split('#').next().unwrap_or("");
    let (mut id, mut seed, mut human, mut mv, mut lang, mut check) =
        (None, None, Some(Player::One), None::<String>, None, 0u64);
    for kv in q.split('&') {
        let Some((k, v)) = kv.split_once('=') else {
            continue;
        };
        match k {
            "g" => id = dec(v),
            "seed" => seed = v.parse::<u64>().ok(),
            "h" => {
                human = match v {
                    "1" => Some(Player::One),
                    "2" => Some(Player::Two),
                    "b" => None,
                    _ => return Err(BadLink),
                }
            }
            "mv" => mv = Some(v.to_string()),
            "lang" => lang = dec(v).filter(|l| l.len() <= 8),
            "c" => check = u64::from_str_radix(v, 16).map_err(|_| BadLink)?,
            _ => {}
        }
    }
    let id = id.filter(|i| valid_id(i)).ok_or(BadLink)?;
    let seed = seed.ok_or(BadLink)?;
    let mut moves = Vec::new();
    if let Some(mv) = mv.filter(|m| !m.is_empty()) {
        for part in mv.split('~') {
            if moves.len() >= MAX_MOVES {
                return Err(BadLink);
            }
            moves.push(dec(part).ok_or(BadLink)?);
        }
    }
    Ok(Shared {
        id,
        seed,
        human,
        moves,
        lang,
        check,
    })
}

/// Doar adrese pe care le construim noi: domeniul jocului sau `mailto:` cu caractere sigure.
pub fn safe_url(u: &str) -> bool {
    (u.starts_with(&format!("{BASE}/")) || u.starts_with("mailto:?"))
        && u.len() <= 8000
        && u.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~:/?#&=%+@".contains(&b))
}

/// `mailto:` cu subiect și corp codificate (corpul limitat).
pub fn mailto(subject: &str, body: &str) -> String {
    let body: String = body.chars().take(1500).collect();
    format!("mailto:?subject={}&body={}", enc(subject), enc(&body))
}

/// Deschide `url` cu aplicația implicită a sistemului (program fix, argument unic, fără shell).
pub fn open_url(url: &str) -> Result<(), String> {
    if !safe_url(url) {
        return Err(tr("share_unsafe").to_string());
    }
    use std::process::{Command, Stdio};
    let mut c;
    #[cfg(target_os = "windows")]
    {
        c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler").arg(url);
    }
    #[cfg(target_os = "macos")]
    {
        c = Command::new("open");
        c.arg(url);
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        c = Command::new("xdg-open");
        c.arg(url);
    }
    let mut child = c
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    // fără procese zombi
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Text de partajat: titlu, la mutare, mutările, starea (cum o vede jucătorul) și legătura.
pub fn export_text(
    title: &str,
    to_move: &str,
    moves: &[String],
    render: &str,
    link: &str,
) -> String {
    let mut s = String::new();
    s.push_str(title);
    s.push('\n');
    s.push_str(&"=".repeat(title.chars().count().min(60)));
    s.push('\n');
    s.push_str(to_move);
    s.push_str("\n\n");
    s.push_str(render.trim_end());
    s.push('\n');
    if !moves.is_empty() {
        s.push('\n');
        s.push_str(&moves.join(" "));
        s.push('\n');
    }
    if !link.is_empty() {
        s.push('\n');
        s.push_str(link);
        s.push('\n');
    }
    s
}

/// Decupează `img` (pixeli) la dreptunghiul `r` (puncte) și îl codifică PNG.
pub fn crop_png(
    img: &eframe::egui::ColorImage,
    r: eframe::egui::Rect,
    ppp: f32,
) -> Option<Vec<u8>> {
    let [w, h] = img.size;
    let (x0, y0) = (
        (r.min.x * ppp).floor().max(0.0) as usize,
        (r.min.y * ppp).floor().max(0.0) as usize,
    );
    let (x1, y1) = (
        ((r.max.x * ppp).ceil() as usize).min(w),
        ((r.max.y * ppp).ceil() as usize).min(h),
    );
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut rgb = Vec::with_capacity((x1 - x0) * (y1 - y0) * 3);
    for y in y0..y1 {
        for x in x0..x1 {
            let c = img.pixels[y * w + x];
            rgb.extend_from_slice(&[c.r(), c.g(), c.b()]);
        }
    }
    Some(crate::capture::png(
        (x1 - x0) as u32,
        (y1 - y0) as u32,
        &rgb,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_round_trips() {
        for s in ["e2e4", "a b~c%d", "ț ă 日本", "x&y=z?#", "", "~~"] {
            assert_eq!(dec(&enc(s)).as_deref(), Some(s), "{s}");
            assert!(!enc(s).contains(['~', '&', '=', '?', '#', ' ']));
        }
        assert_eq!(dec("%zz"), None);
        assert_eq!(dec("%4"), None);
        assert_eq!(dec("%ff"), None, "UTF-8 invalid");
    }

    #[test]
    fn link_round_trip_and_hostile_input() {
        let moves: Vec<String> = ["e2e4", "e7e5", "a ~b"].map(String::from).to_vec();
        let l = position_link("chess", "ro", 42, Some(Player::Two), &moves, 0xdead_beef).unwrap();
        assert!(
            l.starts_with("https://polytabletop.chiuta.ro/play/?g=chess&lang=ro&seed=42&h=2&mv="),
            "{l}"
        );
        let s = parse_link(&l).unwrap();
        assert_eq!(
            s,
            Shared {
                id: "chess".into(),
                seed: 42,
                human: Some(Player::Two),
                moves,
                lang: Some("ro".into()),
                check: 0xdead_beef
            }
        );
        assert_eq!(parse_link("?g=go&seed=7").unwrap().moves.len(), 0);
        assert_eq!(parse_link("#g=go&seed=7").unwrap().seed, 7);
        for bad in [
            "",
            "https://x/play/?g=&seed=1",
            "?g=a/b&seed=1",
            "?g=go",
            "?g=go&seed=-1",
            "?g=go&seed=1&h=9",
            "?g=go&seed=1&mv=%zz",
            "?g=go&seed=1&c=xyz",
        ] {
            assert!(parse_link(bad).is_err(), "{bad}");
        }
        assert!(parse_link(&"a".repeat(MAX_IN + 1)).is_err());
        // prea lung: nu se produce
        let long: Vec<String> = (0..2000).map(|i| format!("move{i}")).collect();
        assert!(position_link("chess", "ro", 1, None, &long, 0).is_none());
    }

    #[test]
    fn only_our_urls_are_opened() {
        assert!(safe_url(&game_link("chess")));
        assert!(safe_url(&mailto(
            "Șah",
            "a b\nhttps://polytabletop.chiuta.ro/play/?g=x"
        )));
        for bad in [
            "file:///etc/passwd",
            "https://evil.example/",
            "https://polytabletop.chiuta.ro.evil.example/",
            "https://polytabletop.chiuta.ro/x y",
            "https://polytabletop.chiuta.ro/;rm",
            "-oProxyCommand=x",
            "mailto:a@b.c",
            "https://polytabletop.chiuta.ro/\"",
        ] {
            assert!(!safe_url(bad), "{bad}");
        }
    }

    #[test]
    fn png_crop_is_valid() {
        let img = eframe::egui::ColorImage::new([8, 6], vec![eframe::egui::Color32::RED; 48]);
        let r = eframe::egui::Rect::from_min_max(
            eframe::egui::pos2(1.0, 1.0),
            eframe::egui::pos2(5.0, 4.0),
        );
        let p = crop_png(&img, r, 1.0).unwrap();
        assert_eq!(&p[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes([p[16], p[17], p[18], p[19]]), 4);
        assert_eq!(u32::from_be_bytes([p[20], p[21], p[22], p[23]]), 3);
        assert!(crop_png(&img, eframe::egui::Rect::NOTHING, 1.0).is_none());
    }
}
