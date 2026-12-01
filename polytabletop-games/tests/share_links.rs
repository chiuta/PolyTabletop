//! Cross-implementation tests of the canonical share links (SHARE_LINKS.md).
//!
//! `tools/share/vectors.json` is the shared golden file: this test and `tools/site/test_share_links.mjs` (the JavaScript twin,
//! `tools/site/ptx/ptl.js`) both read it. Here every link of the file is parsed and rebuilt by the Rust module
//! (`polytabletop_core::link`), and the real games are replayed on the engine from seed + moves (the links of the file are
//! therefore positions the engine really reaches, including the longest transcript of the catalogue).
//!
//! Regenerate (after a deliberate format or engine change):  `PTL_REGEN=1 cargo test --release -p polytabletop-games --test share_links`
//! then `node tools/share/add_js_compressed.mjs`.

use polytabletop_core::link::{self, Kind, LinkError, Pos, Side, Source};
use polytabletop_core::rng::Rng;
use polytabletop_core::GameObj;
use polytabletop_games::{playable, Playable, HOTSEAT_SAFE};
use std::collections::BTreeMap;

// ───────────── a tiny JSON reader (objects, arrays, strings, numbers, bool, null) ─────────────

#[derive(Debug, Clone, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(BTreeMap<String, J>),
}

struct P<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn val(&mut self) -> J {
        self.ws();
        match self.b[self.i] {
            b'{' => {
                self.i += 1;
                let mut m = BTreeMap::new();
                loop {
                    self.ws();
                    if self.b[self.i] == b'}' {
                        self.i += 1;
                        return J::Obj(m);
                    }
                    if self.b[self.i] == b',' {
                        self.i += 1;
                        continue;
                    }
                    let J::Str(k) = self.val() else { panic!("key") };
                    self.ws();
                    assert_eq!(self.b[self.i], b':');
                    self.i += 1;
                    m.insert(k, self.val());
                }
            }
            b'[' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.b[self.i] == b']' {
                        self.i += 1;
                        return J::Arr(v);
                    }
                    if self.b[self.i] == b',' {
                        self.i += 1;
                        continue;
                    }
                    v.push(self.val());
                }
            }
            b'"' => {
                self.i += 1;
                let mut s: Vec<u16> = Vec::new();
                loop {
                    let c = self.b[self.i];
                    self.i += 1;
                    match c {
                        b'"' => return J::Str(String::from_utf16(&s).expect("utf16")),
                        b'\\' => {
                            let e = self.b[self.i];
                            self.i += 1;
                            match e {
                                b'n' => s.push(10),
                                b't' => s.push(9),
                                b'r' => s.push(13),
                                b'b' => s.push(8),
                                b'f' => s.push(12),
                                b'u' => {
                                    let h =
                                        std::str::from_utf8(&self.b[self.i..self.i + 4]).unwrap();
                                    s.push(u16::from_str_radix(h, 16).unwrap());
                                    self.i += 4;
                                }
                                c => s.push(c as u16),
                            }
                        }
                        c if c < 0x80 => s.push(c as u16),
                        _ => {
                            // a multi-byte UTF-8 sequence: copy it whole
                            let start = self.i - 1;
                            let mut end = self.i;
                            while end < self.b.len() && (self.b[end] & 0xC0) == 0x80 {
                                end += 1;
                            }
                            let t = std::str::from_utf8(&self.b[start..end]).unwrap();
                            s.extend(t.encode_utf16());
                            self.i = end;
                        }
                    }
                }
            }
            b't' => {
                self.i += 4;
                J::Bool(true)
            }
            b'f' => {
                self.i += 5;
                J::Bool(false)
            }
            b'n' => {
                self.i += 4;
                J::Null
            }
            _ => {
                let st = self.i;
                while self.i < self.b.len()
                    && (self.b[self.i].is_ascii_digit() || b"+-.eE".contains(&self.b[self.i]))
                {
                    self.i += 1;
                }
                J::Num(
                    std::str::from_utf8(&self.b[st..self.i])
                        .unwrap()
                        .parse()
                        .unwrap(),
                )
            }
        }
    }
}

impl J {
    fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(m) => m.get(k),
            _ => None,
        }
    }
    fn s(&self, k: &str) -> &str {
        match self.get(k) {
            Some(J::Str(s)) => s,
            o => panic!("{k}: {o:?}"),
        }
    }
    fn n(&self, k: &str) -> u64 {
        match self.get(k) {
            Some(J::Num(n)) => *n as u64,
            o => panic!("{k}: {o:?}"),
        }
    }
    fn arr(&self, k: &str) -> &[J] {
        match self.get(k) {
            Some(J::Arr(a)) => a,
            o => panic!("{k}: {o:?}"),
        }
    }
    fn strs(&self, k: &str) -> Vec<String> {
        self.arr(k)
            .iter()
            .map(|j| match j {
                J::Str(s) => s.clone(),
                o => panic!("{o:?}"),
            })
            .collect()
    }
}

fn js(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn vectors_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/share/vectors.json")
}

// ───────────── the engine side ─────────────

/// The game as the apps create it from a seed (same as `Match::new` of the web engine and `share::make_seeded` of the GUI).
fn make(p: &Playable, seed: u64) -> Box<dyn GameObj> {
    Rng::set_global_seed(Some(seed));
    let g = (p.make)();
    Rng::set_global_seed(None);
    g
}

/// Plays `moves` from `seed`; the canonical texts of the moves and the final board text, or the first rejected move.
fn replay(p: &Playable, seed: u64, moves: &[String]) -> Result<(Vec<String>, String), String> {
    let mut g = make(p, seed);
    let mut texts = Vec::new();
    for (i, m) in moves.iter().enumerate() {
        texts.push(g.play(m).map_err(|e| format!("move {} {m}: {e}", i + 1))?);
    }
    Ok((texts, g.render()))
}

/// A pseudo-random game to its end (or `cap` moves); `None` when the same seed does not replay identically.
fn playout(p: &Playable, seed: u64, cap: usize) -> Option<Vec<String>> {
    let mut g = make(p, seed);
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut moves = Vec::new();
    while moves.len() < cap && g.outcome().is_none() {
        let legal = g.legal_moves();
        if legal.is_empty() {
            break;
        }
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let m = &legal[(x >> 33) as usize % legal.len()];
        let t = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| g.play(m)))
            .ok()?
            .ok()?;
        moves.push(t);
    }
    let end = g.render();
    let (_, again) = replay(p, seed, &moves).ok()?;
    (again == end).then_some(moves)
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Plain => "plain",
        Kind::Compressed => "compressed",
        Kind::Long => "long",
        Kind::SeedOnly => "seed",
    }
}

struct Case {
    name: String,
    g: String,
    s: u64,
    h: Side,
    l: u8,
    lang: Option<String>,
    mv: Vec<String>,
    engine: bool,
}

fn case_json(c: &Case) -> String {
    let mut p = Pos::new(&c.g, c.s, c.h, c.mv.clone());
    p.level = c.l;
    p.lang = c.lang.clone();
    let base = link::play_base();
    let (best, kind) = link::best(&p, &base);
    let plain = link::url_plain(&p, &base);
    let z = link::url_compressed(&p, &base);
    let page = link::url_plain(&p, &format!("{}/jocuri/{}.html", link::ORIGIN, c.g));
    let mv: Vec<String> = c.mv.iter().map(|m| js(m)).collect();
    format!(
        "  {{\"name\":{},\"g\":{},\"s\":{},\"h\":{},\"l\":{},\"lang\":{},\"mv\":[{}],\"c\":\"{:016x}\",\"engine\":{},\"hidden\":{},\"kind\":\"{}\",\"best_len\":{},\n   \"plain\":{},\n   \"game_page\":{},\n   \"compressed_rust\":{}}}",
        js(&c.name),
        js(&c.g),
        c.s,
        js(c.h.code()),
        c.l,
        c.lang.as_deref().map(js).unwrap_or("null".into()),
        mv.join(","),
        link::check(&c.g, c.s, c.h, &c.mv),
        c.engine,
        HOTSEAT_SAFE.contains(&c.g.as_str()),
        kind_name(kind),
        best.len(),
        js(&plain),
        js(&page),
        js(&z)
    )
}

fn regenerate() {
    let all = playable();
    let by_id = |id: &str| {
        all.iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("no game {id}"))
    };
    let mut cases: Vec<Case> = Vec::new();
    let mut real = |name: &str, id: &str, seed: u64, h: Side, cap: usize| -> usize {
        let p = by_id(id);
        let moves = playout(p, seed, cap).unwrap_or_else(|| panic!("{id} does not replay"));
        let n = moves.len();
        cases.push(Case {
            name: name.into(),
            g: id.into(),
            s: seed,
            h,
            l: 1,
            lang: None,
            mv: moves,
            engine: true,
        });
        n
    };
    for (id, seed, h) in [
        ("chess", 1u64, Side::One),
        ("go", 20260101, Side::Two),
        ("reversi", 9007199254740991, Side::One),
        ("gomoku", 77, Side::Both),
        ("nim", 5, Side::One),
        ("domino", 424242, Side::One),
        ("ludo", 31337, Side::One),
        ("darurile_serii", 99, Side::One),
        ("sincron_numerelor", 1234567890123, Side::Two),
        ("rps_scurt", 8, Side::One),
    ] {
        real(&format!("{id}-{seed}"), id, seed, h, 400);
    }
    // the longest transcript of the catalogue (random playouts, capped at 3000 moves; only games that replay identically)
    let mut best = (0usize, "", 0u64);
    for p in &all {
        let seed = 7;
        if let Some(m) = playout(p, seed, 3000) {
            if m.len() > best.0 {
                best = (m.len(), p.id, seed);
            }
        }
    }
    eprintln!("longest transcript: {} moves of {}", best.0, best.1);
    real(
        &format!("longest-{}", best.1),
        best.1,
        best.2,
        Side::One,
        3000,
    );
    // mid-sized transcripts: a bit over / well over 2000 characters when spelled out (the compressed form fits only for the first)
    real("chess-450-plies", "chess", 2, Side::One, 450);
    real("domino-full-game", "domino", 11, Side::Both, 3000);
    real("reversi-full-game", "reversi", 12, Side::Two, 3000);
    // synthetic cases (not played on the engine): odd characters, empty move list, extreme seeds, level and language
    let syn = |name: &str, g: &str, s: u64, h: Side, l: u8, lang: Option<&str>, mv: &[&str]| Case {
        name: name.into(),
        g: g.into(),
        s,
        h,
        l,
        lang: lang.map(String::from),
        mv: mv.iter().map(|m| m.to_string()).collect(),
        engine: false,
    };
    cases.push(syn("empty", "chess", 0, Side::One, 1, None, &[]));
    cases.push(syn(
        "maxseed-lang-level",
        "go",
        link::MAX_SEED,
        Side::Two,
        9,
        Some("ro"),
        &["a1", "b2"],
    ));
    cases.push(syn(
        "reserved-characters",
        "x_y-1",
        12,
        Side::Both,
        0,
        Some("fr"),
        &["a b~c", "x&y=z?#", "100%", "+,;:/", "!'()*"],
    ));
    cases.push(syn(
        "unicode",
        "joc",
        5,
        Side::One,
        1,
        Some("hy"),
        &["ț ă î", "日本語", "Կիսվել", "😀"],
    ));
    let doc = cases.iter().map(case_json).collect::<Vec<_>>().join(",\n");
    let base = link::play_base();
    // links that must be rejected, with the error both implementations report
    let good = link::url_plain(
        &Pos::new("chess", 42, Side::One, vec!["e2e4".into(), "e7e5".into()]),
        &base,
    );
    let bad: Vec<(String, &str)> = vec![
        (good.replacen("&h=1", "&h=2", 1), "tamper"),
        (good.replacen("e7e5", "e7e6", 1), "tamper"),
        (good.replacen("&s=42", "&s=43", 1), "tamper"),
        (good.replacen("&g=chess", "&g=go", 1), "tamper"),
        (good.replacen("~e7e5", "", 1), "tamper"),
        (good[..good.len() - 1].to_string(), "bad"),
        (good.replacen("&c=", "&c=0", 1), "bad"),
        (
            good.replacen("&v=1", "&v=2", 1).replacen("v=1", "v=2", 1),
            "version",
        ),
        (good.replacen("&s=42", "&s=9007199254740992", 1), "bad"),
        (good.replacen("&h=1", "&h=9", 1), "bad"),
        (good.replacen("&g=chess", "&g=a%2Fb", 1), "bad"),
        (good.replacen("e2e4", "e2%zz", 1), "bad"),
        (good.replacen("&mv=", "&mz=", 1), "bad"),
        (format!("{good}&s=42"), "bad"),
        (good.replacen("&c=", "&x=", 1), "bad"),
        ("https://polytabletop.chiuta.ro/play/".to_string(), "bad"),
        ("hello world".to_string(), "bad"),
    ];
    let bad_json = bad
        .iter()
        .map(|(l, e)| format!("  {{\"link\":{},\"error\":\"{e}\"}}", js(l)))
        .collect::<Vec<_>>()
        .join(",\n");
    // the two older formats still load
    let legacy = [
        ("web", "https://polytabletop.chiuta.ro/jocuri/chess.html#play&s=42&m=1&l=2&mv=e2e4,e7e5", "chess", 42u64, "2", 2u8, vec!["e2e4", "e7e5"]),
        ("web", "#play&g=go&s=7&m=2", "go", 7, "b", 1, vec![]),
        ("gui", "https://polytabletop.chiuta.ro/play/?g=chess&lang=ro&seed=42&h=2&mv=e2e4~e7e5&c=0123456789abcdef", "chess", 42, "2", 1, vec!["e2e4", "e7e5"]),
        ("gui", "?g=go&seed=7", "go", 7, "1", 1, vec![]),
    ];
    let legacy_json = legacy
        .iter()
        .map(|(src, l, g, s, h, lv, mv)| {
            let mv: Vec<String> = mv.iter().map(|m| js(m)).collect();
            format!("  {{\"source\":\"{src}\",\"link\":{},\"g\":\"{g}\",\"s\":{s},\"h\":\"{h}\",\"l\":{lv},\"mv\":[{}]}}", js(l), mv.join(","))
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let out = format!(
        "{{\n\"version\":1,\n\"base\":{},\n\"note\":\"Golden vectors of SHARE_LINKS.md, read by polytabletop-games/tests/share_links.rs and tools/site/test_share_links.mjs. Regenerate: see the header of that test.\",\n\"cases\":[\n{doc}\n],\n\"bad\":[\n{bad_json}\n],\n\"legacy\":[\n{legacy_json}\n]\n}}\n",
        js(&base)
    );
    std::fs::create_dir_all(vectors_path().parent().unwrap()).unwrap();
    std::fs::write(vectors_path(), out).unwrap();
}

#[test]
fn golden_vectors_agree_with_the_engine_and_the_rust_codec() {
    if std::env::var("PTL_REGEN").is_ok() {
        regenerate();
    }
    let text = std::fs::read_to_string(vectors_path()).expect("tools/share/vectors.json");
    let root = P {
        b: text.as_bytes(),
        i: 0,
    }
    .val();
    let all = playable();
    let base = root.s("base").to_string();
    assert_eq!(base, link::play_base());
    let mut longest = 0;
    let mut kinds = std::collections::HashSet::new();
    for c in root.arr("cases") {
        let name = c.s("name");
        let (g, s, h) = (c.s("g"), c.n("s"), Side::from_code(c.s("h")).unwrap());
        let mv = c.strs("mv");
        let mut pos = Pos::new(g, s, h, mv.clone());
        pos.level = c.n("l") as u8;
        pos.lang = match c.get("lang") {
            Some(J::Str(l)) => Some(l.clone()),
            _ => None,
        };
        let plain = c.s("plain");
        // build == golden
        assert_eq!(link::url_plain(&pos, &base), plain, "{name}: plain link");
        assert_eq!(
            link::url_plain(&pos, &format!("{}/jocuri/{g}.html", link::ORIGIN)),
            c.s("game_page"),
            "{name}: game page link"
        );
        assert_eq!(
            format!("{:016x}", link::check(g, s, h, &mv)),
            c.s("c"),
            "{name}: check value"
        );
        // parse == fields, in the fragment, query and game-page forms, and from the compressed links of both implementations
        let mut forms = vec![
            plain.to_string(),
            plain.replacen('#', "?", 1),
            c.s("game_page").to_string(),
            format!("{plain}\nrest of a pasted text"),
            plain.replacen("#play", "?g=other&x=1#play", 1),
        ];
        for k in ["compressed_rust", "compressed_js"] {
            if let Some(J::Str(z)) = c.get(k) {
                forms.push(z.clone());
            } else if !(k == "compressed_js" && std::env::var("PTL_REGEN").is_ok()) {
                panic!("{name}: missing {k} (run tools/share/add_js_compressed.mjs)");
            }
        }
        for f in &forms {
            let got = link::parse(f).unwrap_or_else(|e| panic!("{name}: {e:?} for {f}"));
            assert_eq!(got.source, Source::Canonical);
            assert_eq!(
                (got.game.as_str(), got.seed, got.side, &got.moves),
                (g, s, h, &mv),
                "{name}: {f}"
            );
            assert_eq!(got.level, pos.level, "{name}");
            assert_eq!(got.lang, pos.lang, "{name}");
        }
        // the rule of section 6 (link length)
        let (best, kind) = link::best(&pos, &base);
        assert_eq!(kind_name(kind), c.s("kind"), "{name}: kind");
        assert_eq!(
            best.len() as u64,
            c.n("best_len"),
            "{name}: length of the handed-out link"
        );
        if kind != Kind::Long {
            assert!(best.len() <= link::SOFT_URL, "{name}: {}", best.len());
        }
        assert_eq!(
            link::parse(&best).unwrap().moves,
            mv,
            "{name}: handed-out link restores the moves"
        );
        eprintln!(
            "{name}: {} moves, {} chars, {}",
            mv.len(),
            best.len(),
            kind_name(kind)
        );
        kinds.insert(kind_name(kind));
        longest = longest.max(mv.len());
        // real games: the engine reaches the position from the seed and accepts every move
        if matches!(c.get("engine"), Some(J::Bool(true))) {
            let p = all
                .iter()
                .find(|p| p.id == g)
                .unwrap_or_else(|| panic!("{name}: game {g} is not in the catalogue"));
            let (texts, _) = replay(p, s, &mv).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(
                texts, mv,
                "{name}: the engine's canonical move texts equal the link's"
            );
            assert_eq!(
                matches!(c.get("hidden"), Some(J::Bool(true))),
                HOTSEAT_SAFE.contains(&g)
            );
        }
    }
    assert!(
        longest >= 300,
        "the file must contain a long transcript (got {longest} moves)"
    );
    assert!(
        kinds.contains("plain") && kinds.contains("compressed"),
        "{kinds:?}"
    );
    for b in root.arr("bad") {
        let want = match b.s("error") {
            "tamper" => LinkError::Tampered,
            "version" => LinkError::Version,
            _ => LinkError::Bad,
        };
        assert_eq!(link::parse(b.s("link")), Err(want), "{}", b.s("link"));
    }
    for l in root.arr("legacy") {
        if !l.s("link").contains("g=") {
            // an older web fragment names no game (the page it opens on knows it): the apps without such a page cannot load it
            assert_eq!(
                link::parse(l.s("link")),
                Err(LinkError::Bad),
                "{}",
                l.s("link")
            );
            continue;
        }
        let got = link::parse(l.s("link")).unwrap_or_else(|e| panic!("{e:?} {}", l.s("link")));
        assert_eq!(
            got.source,
            if l.s("source") == "web" {
                Source::LegacyWeb
            } else {
                Source::LegacyGui
            }
        );
        assert_eq!(
            (
                got.game.as_str(),
                got.seed,
                got.side.code(),
                got.level,
                &got.moves
            ),
            (l.s("g"), l.n("s"), l.s("h"), l.n("l") as u8, &l.strs("mv"))
        );
    }
}

/// A link of a private-hand game in hot-seat mode would carry both hands' deal: the apps hand out the game page link instead.
#[test]
fn hidden_information_games_are_listed() {
    assert!(HOTSEAT_SAFE.contains(&"darurile_serii"));
    let hidden = playable()
        .iter()
        .filter(|p| HOTSEAT_SAFE.contains(&p.id))
        .count();
    assert!(hidden >= 10, "{hidden}");
}
