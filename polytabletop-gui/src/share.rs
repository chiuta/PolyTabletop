//! Partajare fără rețea și fără telemetrie: legături către poziție / joc, export text, deschidere în browser
//! sau e-mail prin programe fixe (fără shell).
//!
//! Formatul legăturii este cel canonic, comun cu playerul web (specificația: `SHARE_LINKS.md`; codul comun:
//! `polytabletop_core::link`; vectori de test: `tools/share/vectors.json`):
//! `https://polytabletop.chiuta.ro/play/#play&v=1&g=ID&lang=ro&s=N&h=1&mv=e2e4~e7e5&c=0123456789abcdef`
//! unde `s` este valoarea dată lui `Rng::set_global_seed` înainte de crearea jocului. Se citesc și legăturile vechi
//! ale GUI (`?g=&seed=&h=&mv=&c=`) și ale paginii web (`#play&s=&m=&l=&mv=a,b`).

use crate::gui_i18n::{tr, trf};
use crate::journal::fnv;
use polytabletop_core::link::{self, Kind, LinkError, Pos, Side, Source};
use polytabletop_core::rng::Rng;
use polytabletop_core::{GameObj, Player};
use polytabletop_games::Playable;
use std::sync::Mutex;

pub const BASE: &str = link::ORIGIN;

/// Poziția dintr-o legătură.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub id: String,
    pub seed: u64,
    pub human: Option<Player>,
    pub moves: Vec<String>,
    pub lang: Option<String>,
    /// doar la legăturile vechi ale GUI: verificarea stării randate (se compară după reluare); 0 = lipsește
    pub check: u64,
    /// legătura canonică are suma de control a legăturii, deja verificată la citire
    pub canonical: bool,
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
    // cel mult 2^53 - 1: la fel de exact în browser (număr JavaScript) ca aici
    Rng::from_clock().next_u64() & link::MAX_SEED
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

pub use link::enc;

fn side_of(h: Option<Player>) -> Side {
    match h {
        Some(Player::One) => Side::One,
        Some(Player::Two) => Side::Two,
        None => Side::Both,
    }
}

fn human_of(s: Side) -> Option<Player> {
    match s {
        Side::One => Some(Player::One),
        Side::Two => Some(Player::Two),
        Side::Both => None,
    }
}

// ───────────── legături ─────────────

/// Legătura către pagina jocului.
pub fn game_link(id: &str) -> String {
    link::game_link(id)
}

/// Legătura canonică către o poziție (`moves` poate fi gol: doar sămânța). Întoarce legătura de oferit și felul ei
/// (regula din SHARE_LINKS.md, secțiunea 6): `Plain` / `Compressed` ≤ 2000 de caractere, `Long` (se oferă și ca text / fișier),
/// `SeedOnly` (prea lungă chiar comprimată). Seminți peste 2^53 - 1 nu pot fi refăcute în browser: doar legătura jocului.
pub fn position_link(
    id: &str,
    lang: &str,
    seed: u64,
    human: Option<Player>,
    moves: &[String],
) -> Option<(String, Kind)> {
    if seed > link::MAX_SEED || !link::valid_id(id) || !moves.iter().all(|m| link::valid_move(m)) {
        return None;
    }
    let mut p = Pos::new(id, seed, side_of(human), moves.to_vec());
    p.lang = Some(lang.to_string())
        .filter(|l| l.len() <= 3 && l.bytes().all(|b| b.is_ascii_lowercase()));
    Some(link::best(&p, &link::play_base()))
}

/// Legătură ilizibilă.
#[derive(Debug, PartialEq, Eq)]
pub enum BadLink {
    /// nu e o legătură PolyTabletop
    Bad,
    /// legătura e bine formată, dar suma de control nu se potrivește (modificată / tăiată / deteriorată)
    Tampered,
}

impl From<LinkError> for BadLink {
    fn from(e: LinkError) -> BadLink {
        match e {
            LinkError::Tampered => BadLink::Tampered,
            _ => BadLink::Bad,
        }
    }
}

impl BadLink {
    /// Mesajul tradus pentru utilizator.
    pub fn message(&self) -> String {
        match self {
            BadLink::Bad => tr("share_bad_link").to_string(),
            BadLink::Tampered => tr("share_tampered").to_string(),
        }
    }
}

/// Citește o legătură (URL întreg, doar `#...` / `?...`, sau un text care conține o legătură).
pub fn parse_link(text: &str) -> Result<Shared, BadLink> {
    let p = link::parse(text)?;
    Ok(Shared {
        id: p.game,
        seed: p.seed,
        human: human_of(p.side),
        moves: p.moves,
        lang: p.lang,
        check: p.state_check,
        canonical: p.source == Source::Canonical,
    })
}

/// Doar adrese pe care le construim noi: domeniul jocului sau `mailto:` cu caractere sigure.
pub fn safe_url(u: &str) -> bool {
    (u.starts_with(&format!("{BASE}/"))
        || u.starts_with("mailto:?")
        || u == polytabletop_core::update::RELEASES_PAGE)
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
    fn link_round_trip_and_hostile_input() {
        let moves: Vec<String> = ["e2e4", "e7e5", "a ~b"].map(String::from).to_vec();
        let (l, kind) = position_link("chess", "ro", 42, Some(Player::Two), &moves).unwrap();
        assert_eq!(kind, Kind::Plain);
        assert!(
            l.starts_with(
                "https://polytabletop.chiuta.ro/play/#play&v=1&g=chess&lang=ro&s=42&h=2&mv="
            ),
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
                check: 0,
                canonical: true
            }
        );
        // legăturile vechi (GUI și web) se citesc în continuare
        let old = parse_link(
            "https://polytabletop.chiuta.ro/play/?g=chess&lang=ro&seed=42&h=2&mv=e2e4~e7e5&c=beef",
        )
        .unwrap();
        assert_eq!(
            (
                old.seed,
                old.human,
                old.moves.len(),
                old.check,
                old.canonical
            ),
            (42, Some(Player::Two), 2, 0xbeef, false)
        );
        let web = parse_link(
            "https://polytabletop.chiuta.ro/jocuri/chess.html#play&g=chess&s=42&m=1&mv=e2e4,e7e5",
        )
        .unwrap();
        assert_eq!((web.human, web.moves.len()), (Some(Player::Two), 2));
        assert_eq!(parse_link("?g=go&seed=7").unwrap().moves.len(), 0);
        // modificată: mesaj tradus separat
        assert_eq!(
            parse_link(&l.replacen("&h=2", "&h=1", 1)),
            Err(BadLink::Tampered)
        );
        for bad in [
            "",
            "https://x/play/?g=&seed=1",
            "?g=a/b&seed=1",
            "?g=go",
            "?g=go&seed=-1",
            "?g=go&seed=1&h=9",
            "?g=go&seed=1&mv=%zz",
        ] {
            assert_eq!(parse_link(bad), Err(BadLink::Bad), "{bad}");
        }
        // sămânță prea mare pentru browser: fără legătură de poziție
        assert!(position_link("chess", "ro", link::MAX_SEED + 1, None, &[]).is_none());
        assert!(new_seed() <= link::MAX_SEED);
        // prea lung: comprimat sau cel puțin text lung, niciodată o legătură ruptă
        let long: Vec<String> = (0..2000).map(|i| format!("move{}", i * 7 % 13)).collect();
        let (l, kind) = position_link("chess", "ro", 1, None, &long).unwrap();
        assert!(
            matches!(kind, Kind::Compressed | Kind::Long),
            "{kind:?} {}",
            l.len()
        );
        assert_eq!(parse_link(&l).unwrap().moves, long);
    }

    #[test]
    fn only_our_urls_are_opened() {
        assert!(safe_url(&game_link("chess")));
        assert!(safe_url(polytabletop_core::update::RELEASES_PAGE));
        assert!(!safe_url(
            "https://github.com/chiuta/PolyTabletop/releases.evil"
        ));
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
