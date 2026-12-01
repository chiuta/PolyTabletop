//! Canonical share links (specification: `SHARE_LINKS.md`, golden vectors: `tools/share/vectors.json`).
//!
//! One format for the web player (`tools/site/ptx/ptl.js` is the JavaScript twin of this module) and the native GUI:
//!
//! ```text
//! https://polytabletop.chiuta.ro/play/#play&v=1&g=<id>&lang=<xx>&s=<seed>&h=<1|2|b>[&l=<0-9>]&mv=<m1~m2~..>&c=<hex16>
//! ```
//!
//! The same parameters are also accepted in the query string (`/play/?v=1&g=..`), and the two older, independent
//! formats (web: `#play&s=&m=&l=&mv=a,b`; GUI: `?g=&seed=&h=&mv=a~b&c=<state check>`) still load.

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec_with_limit;

pub const VERSION: u32 = 1;
pub const ORIGIN: &str = "https://polytabletop.chiuta.ro";
/// Largest seed that survives the browser (a JavaScript number is exact up to 2^53 - 1).
pub const MAX_SEED: u64 = (1 << 53) - 1;
pub const MAX_MOVES: usize = 5000;
pub const MAX_MOVE_BYTES: usize = 256;
/// Longest text read.
pub const MAX_IN: usize = 200_000;
/// Longest link that is offered for pasting into chats / mail.
pub const SOFT_URL: usize = 2000;
/// Longest link produced at all (offered as text / file only); beyond it only the seed link remains.
pub const LONG_URL: usize = 100_000;
/// Largest decompressed move list.
pub const INFLATE_LIMIT: usize = 1 << 20;

/// Who the human is: player 1, player 2, or both (hot-seat).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    One,
    Two,
    Both,
}

impl Side {
    pub fn code(self) -> &'static str {
        match self {
            Side::One => "1",
            Side::Two => "2",
            Side::Both => "b",
        }
    }
    pub fn from_code(c: &str) -> Option<Side> {
        match c {
            "1" => Some(Side::One),
            "2" => Some(Side::Two),
            "b" => Some(Side::Both),
            _ => None,
        }
    }
}

/// Which format a parsed link came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// `v=1`
    Canonical,
    /// older web fragment (`m=`, `,` separator, no check)
    LegacyWeb,
    /// older GUI query (`seed=`, `~` separator, `c` = hash of the game state)
    LegacyGui,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Pos {
    pub game: String,
    pub seed: u64,
    pub side: Side,
    /// AI level 0..=9 (not part of the check value: moves already contain the AI's replies)
    pub level: u8,
    pub lang: Option<String>,
    pub moves: Vec<String>,
    pub source: Source,
    /// `c` of an older GUI link (a hash of the rendered state, verified by the GUI after the replay); 0 = none
    pub state_check: u64,
}

impl Pos {
    pub fn new(game: &str, seed: u64, side: Side, moves: Vec<String>) -> Pos {
        Pos {
            game: game.to_string(),
            seed,
            side,
            level: 1,
            lang: None,
            moves,
            source: Source::Canonical,
            state_check: 0,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum LinkError {
    /// not a link / malformed / out of range
    Bad,
    /// well formed but the check value does not match (altered, truncated or damaged)
    Tampered,
    /// made by a newer version of the format
    Version,
}

// ───────────── percent-encoding (strict) ─────────────

fn unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')
}

/// Everything that is not `A-Za-z0-9-_.` becomes `%XX` (UTF-8), so `~ & = ? # , +` and spaces never occur raw.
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

/// Inverse of [`enc`]; `+` reads as a space (query-string habit), invalid escapes / UTF-8 give `None`.
pub fn dec(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => {
                let h = s.get(i + 1..i + 3)?;
                if !h.bytes().all(|c| c.is_ascii_hexdigit()) {
                    return None;
                }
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

// ───────────── check value ─────────────

fn fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Check value of a v1 link: FNV-1a 64 over `"PTL1\n" id "\n" seed "\n" side "\n" move1 "\n" move2 ..`.
/// It detects typos, truncation and edits (it is not a signature: anyone can recompute it).
pub fn check(game: &str, seed: u64, side: Side, moves: &[String]) -> u64 {
    let mut s = format!("PTL1\n{game}\n{seed}\n{}\n", side.code());
    s.push_str(&moves.join("\n"));
    fnv64(s.as_bytes())
}

// ───────────── base64url ─────────────

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn b64_encode(d: &[u8]) -> String {
    let mut o = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        o.push(B64[(n >> 18) as usize & 63] as char);
        o.push(B64[(n >> 12) as usize & 63] as char);
        if c.len() > 1 {
            o.push(B64[(n >> 6) as usize & 63] as char);
        }
        if c.len() > 2 {
            o.push(B64[n as usize & 63] as char);
        }
    }
    o
}

pub fn b64_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 4 == 1 {
        return None;
    }
    let mut o = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for b in s.bytes() {
        let v = B64.iter().position(|&x| x == b)? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            o.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    // the unused low bits must be zero (one spelling per value)
    (acc == 0).then_some(o)
}

// ───────────── validation ─────────────

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn valid_lang(l: &str) -> bool {
    (2..=3).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_lowercase())
}

pub fn valid_move(m: &str) -> bool {
    !m.is_empty() && m.len() <= MAX_MOVE_BYTES && !m.chars().any(|c| c.is_control())
}

// ───────────── building ─────────────

/// Link to the game page (no position).
pub fn game_link(id: &str) -> String {
    format!("{ORIGIN}/jocuri/{}.html", enc(id))
}

/// `play/` base used by the native GUI.
pub fn play_base() -> String {
    format!("{ORIGIN}/play/")
}

fn params(p: &Pos, mode: Mode) -> String {
    let mut s = format!("v={VERSION}&g={}", enc(&p.game));
    if let Some(l) = p.lang.as_deref().filter(|l| valid_lang(l)) {
        s.push_str(&format!("&lang={l}"));
    }
    s.push_str(&format!("&s={}&h={}", p.seed, p.side.code()));
    if p.level != 1 {
        s.push_str(&format!("&l={}", p.level.min(9)));
    }
    if !p.moves.is_empty() {
        match mode {
            Mode::Plain => {
                s.push_str("&mv=");
                s.push_str(&p.moves.iter().map(|m| enc(m)).collect::<Vec<_>>().join("~"));
            }
            Mode::Compressed => {
                s.push_str("&mz=");
                s.push_str(&b64_encode(&compress_to_vec(
                    p.moves.join("\n").as_bytes(),
                    9,
                )));
            }
        }
    }
    s.push_str(&format!(
        "&c={:016x}",
        check(&p.game, p.seed, p.side, &p.moves)
    ));
    s
}

#[derive(Clone, Copy)]
enum Mode {
    Plain,
    Compressed,
}

/// `<base>#play&v=1&...` with every move spelled out (`mv=`).
pub fn url_plain(p: &Pos, base: &str) -> String {
    format!("{base}#play&{}", params(p, Mode::Plain))
}

/// Same with the moves as `mz=` (base64url of raw deflate).
pub fn url_compressed(p: &Pos, base: &str) -> String {
    format!("{base}#play&{}", params(p, Mode::Compressed))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// every move in the link, within [`SOFT_URL`]
    Plain,
    /// compressed moves, within [`SOFT_URL`]
    Compressed,
    /// longer than [`SOFT_URL`]: offer it as text / file (some chat apps and mailers cut long URLs)
    Long,
    /// even compressed beyond [`LONG_URL`]: only the seed (no moves)
    SeedOnly,
}

/// The link to hand out for a position, by the rules of SHARE_LINKS.md section 6.
pub fn best(p: &Pos, base: &str) -> (String, Kind) {
    let plain = url_plain(p, base);
    if plain.len() <= SOFT_URL {
        return (plain, Kind::Plain);
    }
    let z = url_compressed(p, base);
    if z.len() <= SOFT_URL {
        return (z, Kind::Compressed);
    }
    let shortest = if z.len() < plain.len() { z } else { plain };
    if shortest.len() <= LONG_URL && p.moves.len() <= MAX_MOVES {
        return (shortest, Kind::Long);
    }
    let seed_only = Pos {
        moves: Vec::new(),
        ..p.clone()
    };
    (url_plain(&seed_only, base), Kind::SeedOnly)
}

// ───────────── parsing ─────────────

fn looks_like_link(t: &str) -> bool {
    t.contains("g=") && (t.contains("s=") || t.contains("seed="))
}

/// Reads a link from pasted text: a whole URL, only its `#...` / `?...` part, bare `k=v&..`, or a text that contains a link
/// (the exported text of the GUI): the first whitespace-separated word that looks like a link is used.
pub fn parse(text: &str) -> Result<Pos, LinkError> {
    let t = text.trim();
    if t.is_empty() || t.len() > MAX_IN {
        return Err(LinkError::Bad);
    }
    let tok = if t.contains(char::is_whitespace) {
        t.split_whitespace()
            .find(|w| looks_like_link(w))
            .ok_or(LinkError::Bad)?
    } else {
        t
    };
    let (before, frag) = match tok.split_once('#') {
        Some((b, f)) => (b, f),
        None => (tok, ""),
    };
    let query = match before.split_once('?') {
        Some((_, q)) => q,
        None if before.contains('/') => "",
        None => before,
    };
    // query first, then the fragment: a key given twice inside one part is an error, the fragment wins over the query
    let mut map: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    for part_set in [query, frag] {
        let mut here: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for part in part_set.split('&') {
            let Some((k, v)) = part.split_once('=') else {
                continue;
            };
            if k.is_empty() {
                continue;
            }
            if !here.insert(k) {
                return Err(LinkError::Bad);
            }
            map.insert(k, v);
        }
    }
    if map.is_empty() {
        return Err(LinkError::Bad);
    }
    let get = |k: &str| map.get(k).copied();
    let source = match get("v") {
        None if get("m").is_some() => Source::LegacyWeb,
        None => Source::LegacyGui,
        Some("1") => Source::Canonical,
        Some(v) if v.bytes().all(|b| b.is_ascii_digit()) && !v.is_empty() => {
            return Err(LinkError::Version)
        }
        Some(_) => return Err(LinkError::Bad),
    };
    let game = get("g")
        .and_then(dec)
        .filter(|g| valid_id(g))
        .ok_or(LinkError::Bad)?;
    if get("s").is_some() && get("seed").is_some() {
        return Err(LinkError::Bad);
    }
    let seed_s = get("s").or_else(|| {
        if source == Source::Canonical {
            None
        } else {
            get("seed")
        }
    });
    let seed = seed_s
        .filter(|s| !s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or(LinkError::Bad)?;
    if source == Source::Canonical && seed > MAX_SEED {
        return Err(LinkError::Bad);
    }
    let side = match source {
        Source::LegacyWeb => match get("m") {
            Some("0") => Side::One,
            Some("1") => Side::Two,
            Some("2") => Side::Both,
            _ => return Err(LinkError::Bad),
        },
        Source::LegacyGui => match get("h") {
            None => Side::One,
            Some(h) => Side::from_code(h).ok_or(LinkError::Bad)?,
        },
        Source::Canonical => get("h").and_then(Side::from_code).ok_or(LinkError::Bad)?,
    };
    let level = match get("l") {
        None => 1,
        Some(l) if l.len() == 1 && l.as_bytes()[0].is_ascii_digit() => l.as_bytes()[0] - b'0',
        Some(_) => return Err(LinkError::Bad),
    };
    let lang = match get("lang") {
        None => None,
        Some(l) => dec(l).filter(|l| valid_lang(l)),
    };
    let mut moves: Vec<String> = Vec::new();
    match (get("mv"), get("mz")) {
        (Some(_), Some(_)) => return Err(LinkError::Bad),
        (Some(mv), None) if !mv.is_empty() => {
            let sep = if source == Source::LegacyWeb {
                ','
            } else {
                '~'
            };
            for part in mv.split(sep) {
                if moves.len() >= MAX_MOVES {
                    return Err(LinkError::Bad);
                }
                let m = dec(part).ok_or(LinkError::Bad)?;
                if !valid_move(&m) {
                    return Err(LinkError::Bad);
                }
                moves.push(m);
            }
        }
        (None, Some(z)) if source == Source::Canonical && !z.is_empty() => {
            let raw = b64_decode(z).ok_or(LinkError::Bad)?;
            let bytes =
                decompress_to_vec_with_limit(&raw, INFLATE_LIMIT).map_err(|_| LinkError::Bad)?;
            let s = String::from_utf8(bytes).map_err(|_| LinkError::Bad)?;
            for m in s.split('\n') {
                if moves.len() >= MAX_MOVES || !valid_move(m) {
                    return Err(LinkError::Bad);
                }
                moves.push(m.to_string());
            }
        }
        (None, Some(_)) => return Err(LinkError::Bad),
        _ => {}
    }
    let mut state_check = 0;
    match (source, get("c")) {
        (Source::Canonical, Some(c)) => {
            if c.len() != 16 || !c.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(LinkError::Bad);
            }
            let c = u64::from_str_radix(c, 16).map_err(|_| LinkError::Bad)?;
            if c != check(&game, seed, side, &moves) {
                return Err(LinkError::Tampered);
            }
        }
        (Source::Canonical, None) => return Err(LinkError::Bad),
        (Source::LegacyGui, Some(c)) => {
            state_check = u64::from_str_radix(c, 16).map_err(|_| LinkError::Bad)?
        }
        _ => {}
    }
    Ok(Pos {
        game,
        seed,
        side,
        level,
        lang,
        moves,
        source,
        state_check,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_encoding() {
        for s in ["e2e4", "a b~c%d", "ț ă 日本", "x&y=z?#,+", "~~"] {
            assert_eq!(dec(&enc(s)).as_deref(), Some(s), "{s}");
            assert!(!enc(s).contains(['~', '&', '=', '?', '#', ' ', ',', '+']));
        }
        assert_eq!(dec("%zz"), None);
        assert_eq!(dec("%4"), None);
        assert_eq!(dec("%ff"), None);
        assert_eq!(dec("%+1"), None);
    }

    #[test]
    fn base64url_round_trip() {
        for n in 0..40 {
            let d: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
            assert_eq!(b64_decode(&b64_encode(&d)).as_deref(), Some(&d[..]));
        }
        assert_eq!(b64_decode("A"), None);
        assert_eq!(b64_decode("ab+d"), None);
        assert_eq!(b64_decode("AB"), None, "non-zero spare bits");
    }

    #[test]
    fn round_trip_and_tamper() {
        let mut p = Pos::new(
            "chess",
            42,
            Side::Two,
            vec!["e2e4".into(), "e7e5".into(), "a ~b".into()],
        );
        p.lang = Some("ro".into());
        p.level = 3;
        for u in [
            url_plain(&p, &play_base()),
            url_compressed(&p, &play_base()),
        ] {
            assert_eq!(parse(&u).unwrap(), p, "{u}");
            assert_eq!(parse(&u.replace('#', "?")).unwrap(), p, "query form {u}");
            let bad = u.replacen("&h=2", "&h=1", 1);
            assert_eq!(parse(&bad), Err(LinkError::Tampered), "{bad}");
        }
        let u = url_plain(&p, &play_base());
        assert_eq!(parse(&u.replace("&c=", "&c=0")), Err(LinkError::Bad));
        assert_eq!(
            parse(&u.replace("&v=1", "&v=2").replace("v=1", "v=2")),
            Err(LinkError::Version)
        );
        assert_eq!(parse(&format!("Fii bun\n{u}\nthanks")).unwrap(), p);
        assert!(url_plain(&p, "x")
            .starts_with("x#play&v=1&g=chess&lang=ro&s=42&h=2&l=3&mv=e2e4~e7e5~a%20%7Eb&c="));
    }

    #[test]
    fn legacy_formats_load() {
        let w = parse("https://x/jocuri/chess.html#play&g=chess&s=7&m=1&l=2&mv=e2e4,e7e5").unwrap();
        assert_eq!(
            (w.source, w.seed, w.side, w.level, w.moves.len()),
            (Source::LegacyWeb, 7, Side::Two, 2, 2)
        );
        let g = parse("https://polytabletop.chiuta.ro/play/?g=go&lang=ro&seed=9&h=b&mv=a~b&c=00ff")
            .unwrap();
        assert_eq!(
            (g.source, g.seed, g.side, g.state_check),
            (Source::LegacyGui, 9, Side::Both, 0xff)
        );
        assert_eq!(parse("?g=go&seed=7").unwrap().moves.len(), 0);
        assert_eq!(parse("#g=go&seed=7").unwrap().seed, 7);
        assert_eq!(parse("g=go&seed=7").unwrap().seed, 7);
    }

    #[test]
    fn hostile_input() {
        for bad in [
            "",
            "https://x/play/?g=&seed=1",
            "?g=a/b&seed=1",
            "?g=go",
            "?g=go&seed=-1",
            "?g=go&seed=1&h=9",
            "?g=go&seed=1&mv=%zz",
            "?g=go&seed=1&c=xyz",
            "?g=go&seed=1&s=2",
            "#play&v=1&g=go&s=1&h=1&mv=a&mz=b&c=0",
            "#play&v=1&g=go&s=9007199254740992&h=1&c=0000000000000000",
            "#play&v=1&g=go&s=1&h=1",
            "#play&v=1&g=go&s=1&h=1&mv=%0A&c=0000000000000000",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert!(parse(&"a".repeat(MAX_IN + 1)).is_err());
        // a deflate bomb stops at the limit
        let z = b64_encode(&compress_to_vec(&vec![b'a'; INFLATE_LIMIT + 10], 1));
        assert_eq!(
            parse(&format!("#play&v=1&g=go&s=1&h=1&mz={z}&c=0000000000000000")),
            Err(LinkError::Bad)
        );
    }

    #[test]
    fn long_games_fall_back() {
        let moves: Vec<String> = (0..400)
            .map(|i| format!("move{}", i * 7919 % 1000))
            .collect();
        let p = Pos::new("chess", 1, Side::One, moves);
        let (u, k) = best(&p, &play_base());
        assert!(u.len() <= SOFT_URL || k == Kind::Long, "{} {k:?}", u.len());
        assert_eq!(parse(&u).unwrap().moves, p.moves);
        let huge: Vec<String> = (0..MAX_MOVES)
            .map(|i| format!("m{:x}{:x}", i * 2654435761usize % 99991, i * 40503 % 7919))
            .collect();
        let p = Pos::new("chess", 1, Side::One, huge);
        let (u, k) = best(&p, &play_base());
        assert!(parse(&u).is_ok(), "{k:?}");
        let tiny = Pos::new("chess", 1, Side::One, vec!["e2e4".into()]);
        assert_eq!(best(&tiny, &play_base()).1, Kind::Plain);
    }
}
