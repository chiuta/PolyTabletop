//! Localizarea interfeței grafice (27 de limbi): `tr(cheie)` din `data/gui.tsv` + `data/gui_x.tsv`.
//!
//! Format TSV: `cheie<TAB>limbă<TAB>text`; `{0}`, `{1}`… sunt argumente (`trf`).
//! Căutare cu rezervă: limba curentă → en → ro → cheia însăși.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// Numele aplicației (în curs de redenumire: un singur loc de schimbat).
pub const APP_NAME: &str = "PolyTabletop";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ro,
    Fr,
    It,
    Es,
    Pt,
    De,
    Hu,
    Sq,
    Hy,
    Bg,
    Hr,
    Cs,
    El,
    Yi,
    Ru,
    Mk,
    Pl,
    Rmy,
    Sr,
    Sk,
    Tt,
    Tr,
    Uk,
    Rue,
    Eo,
    La,
}

impl Lang {
    pub const ALL: [Lang; 27] = [
        Lang::En,
        Lang::Ro,
        Lang::Fr,
        Lang::It,
        Lang::Es,
        Lang::Pt,
        Lang::De,
        Lang::Hu,
        Lang::Sq,
        Lang::Hy,
        Lang::Bg,
        Lang::Hr,
        Lang::Cs,
        Lang::El,
        Lang::Yi,
        Lang::Ru,
        Lang::Mk,
        Lang::Pl,
        Lang::Rmy,
        Lang::Sr,
        Lang::Sk,
        Lang::Tt,
        Lang::Tr,
        Lang::Uk,
        Lang::Rue,
        Lang::Eo,
        Lang::La,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ro => "ro",
            Lang::Fr => "fr",
            Lang::It => "it",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::De => "de",
            Lang::Hu => "hu",
            Lang::Sq => "sq",
            Lang::Hy => "hy",
            Lang::Bg => "bg",
            Lang::Hr => "hr",
            Lang::Cs => "cs",
            Lang::El => "el",
            Lang::Yi => "yi",
            Lang::Ru => "ru",
            Lang::Mk => "mk",
            Lang::Pl => "pl",
            Lang::Rmy => "rmy",
            Lang::Sr => "sr",
            Lang::Sk => "sk",
            Lang::Tt => "tt",
            Lang::Tr => "tr",
            Lang::Uk => "uk",
            Lang::Rue => "rue",
            Lang::Eo => "eo",
            Lang::La => "la",
        }
    }

    /// Numele limbii în limba ei.
    pub fn native(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ro => "Română",
            Lang::Fr => "Français",
            Lang::It => "Italiano",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::De => "Deutsch",
            Lang::Hu => "Magyar",
            Lang::Sq => "Shqip",
            Lang::Hy => "Հայերեն",
            Lang::Bg => "Български",
            Lang::Hr => "Hrvatski",
            Lang::Cs => "Čeština",
            Lang::El => "Ελληνικά",
            Lang::Yi => "ייִדיש",
            Lang::Ru => "Русский",
            Lang::Mk => "Македонски",
            Lang::Pl => "Polski",
            Lang::Rmy => "Romani čhib",
            Lang::Sr => "Српски",
            Lang::Sk => "Slovenčina",
            Lang::Tt => "Татарча",
            Lang::Tr => "Türkçe",
            Lang::Uk => "Українська",
            Lang::Rue => "Русиньскый",
            Lang::Eo => "Esperanto",
            Lang::La => "Latina",
        }
    }

    /// Acceptă `ro`, `RO`, `ro_RO.UTF-8`, `pt-BR`…
    pub fn parse(s: &str) -> Option<Lang> {
        let p: String = s
            .trim()
            .chars()
            .take_while(|c| c.is_ascii_alphabetic())
            .collect::<String>()
            .to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == p)
    }

    /// Dacă limba se scrie de la dreapta la stânga (idiș).
    pub fn is_rtl(self) -> bool {
        self == Lang::Yi
    }

    /// Numele nativ, gata de desenat în egui (idișul în ordine vizuală).
    pub fn native_display(self) -> String {
        if self.is_rtl() {
            visual_rtl(self.native())
        } else {
            self.native().to_string()
        }
    }

    fn idx(self) -> u8 {
        Lang::ALL.iter().position(|l| *l == self).unwrap_or(1) as u8
    }
}

static CUR: AtomicU8 = AtomicU8::new(1); // ro

// În teste limba e per fir: testele rulează în paralel și nu trebuie să-și schimbe limba între ele.
#[cfg(test)]
thread_local! {
    static TEST_LANG: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
}

pub fn set_lang(l: Lang) {
    #[cfg(test)]
    TEST_LANG.with(|c| c.set(Some(l.idx())));
    #[cfg(not(test))]
    CUR.store(l.idx(), Ordering::Relaxed);
}

pub fn lang() -> Lang {
    #[cfg(test)]
    if let Some(i) = TEST_LANG.with(|c| c.get()) {
        return Lang::ALL[(i as usize).min(Lang::ALL.len() - 1)];
    }
    Lang::ALL[(CUR.load(Ordering::Relaxed) as usize).min(Lang::ALL.len() - 1)]
}

type Table = HashMap<&'static str, [&'static str; 27]>;

fn rows() -> impl Iterator<Item = (&'static str, usize, &'static str)> {
    [
        include_str!("../data/gui.tsv"),
        include_str!("../data/gui_x.tsv"),
    ]
    .into_iter()
    .flat_map(str::lines)
    .filter_map(|line| {
        let mut it = line.splitn(3, '\t');
        let (k, l, t) = (it.next()?, it.next()?, it.next()?);
        let i = Lang::parse(l)?.idx() as usize;
        Some((k, i, t))
    })
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut m: Table = HashMap::new();
        for (k, i, t) in rows() {
            // egui nu face reordonare bidi: idișul se stochează deja în ordine vizuală.
            let t = if Lang::ALL[i].is_rtl() {
                Box::leak(visual_rtl(t).into_boxed_str())
            } else {
                t
            };
            m.entry(k).or_insert([""; 27])[i] = t;
        }
        m
    })
}

/// Oglindește parantezele într-o secvență de la dreapta la stânga.
fn mirror(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        '←' => '→',
        '→' => '←',
        c => c,
    }
}

/// Strong direction of a char: `Some(true)` = right-to-left (Hebrew block),
/// `Some(false)` = left-to-right (letters/digits), `None` = neutral.
fn strong(c: char) -> Option<bool> {
    match c {
        '\u{0590}'..='\u{05FF}' | '\u{FB1D}'..='\u{FB4F}' => Some(true),
        c if c.is_alphanumeric() => Some(false),
        _ => None,
    }
}

/// Reordonare vizuală (UAX #9 simplificat, paragraf RTL) pentru fiecare linie:
/// literele ebraice se inversează pe clustere (cu semnele combinate lăsate după
/// litera de bază), secvențele latine/cifrele și `{n}` rămân în ordinea lor,
/// neutrele dintre două secvențe LTR rămân LTR, parantezele se oglindesc.
pub fn visual_rtl(s: &str) -> String {
    s.split('\n')
        .map(visual_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn visual_line(line: &str) -> String {
    // fără litere de la dreapta la stânga: nimic de reordonat
    if !line.chars().any(|c| strong(c) == Some(true)) {
        return line.to_string();
    }
    // clustere: caracter de bază + semne combinate (U+0591..U+05C7 sunt Mn)
    let mut cl: Vec<(String, Option<bool>)> = Vec::new();
    let mut in_ph = false;
    for c in line.chars() {
        let combining = matches!(c, '\u{0591}'..='\u{05BD}' | '\u{05BF}' | '\u{05C1}'..='\u{05C2}' | '\u{05C4}'..='\u{05C5}' | '\u{05C7}');
        if combining && !cl.is_empty() {
            cl.last_mut().unwrap().0.push(c);
            continue;
        }
        // `{n}` / `{name}`: atomic, left-to-right
        if c == '{' {
            in_ph = true;
        }
        let d = if in_ph { Some(false) } else { strong(c) };
        if c == '}' {
            in_ph = false;
        }
        cl.push((c.to_string(), d));
    }
    // neutrele: LTR doar între două LTR, altfel RTL (paragraf RTL)
    let n = cl.len();
    let dirs: Vec<bool> = (0..n)
        .map(|i| match cl[i].1 {
            Some(d) => d,
            None => {
                let prev = (0..i).rev().find_map(|j| cl[j].1);
                let next = (i + 1..n).find_map(|j| cl[j].1);
                !(prev == Some(false) && next == Some(false))
            }
        })
        .collect();
    // rulări de aceeași direcție; ordinea rulărilor se inversează
    let mut runs: Vec<(bool, String)> = Vec::new();
    let mut i = 0;
    while i < n {
        let d = dirs[i];
        let mut j = i;
        while j < n && dirs[j] == d {
            j += 1;
        }
        let run = if d {
            cl[i..j]
                .iter()
                .rev()
                .map(|(t, _)| t.chars().map(mirror).collect::<String>())
                .collect()
        } else {
            cl[i..j].iter().map(|(t, _)| t.as_str()).collect()
        };
        runs.push((d, run));
        i = j;
    }
    runs.into_iter().rev().map(|(_, t)| t).collect()
}

/// Text exact pentru (cheie, limbă), fără rezervă.
pub fn lookup(key: &str, l: Lang) -> Option<&'static str> {
    table()
        .get(key)
        .map(|r| r[l.idx() as usize])
        .filter(|s| !s.trim().is_empty())
}

/// Cu rezervă: limba curentă → en → ro.
pub fn tr_opt(key: &str) -> Option<&'static str> {
    lookup(key, lang())
        .or_else(|| lookup(key, Lang::En))
        .or_else(|| lookup(key, Lang::Ro))
}

/// Textul cheii în limba curentă (rezervă: en → ro → cheia).
pub fn tr(key: &'static str) -> &'static str {
    tr_opt(key).unwrap_or(key)
}

/// Ca `tr`, înlocuind `{0}`, `{1}`… cu `args`.
pub fn trf(key: &'static str, args: &[&str]) -> String {
    let mut s = tr(key).to_string();
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("{{{i}}}"), a);
    }
    s
}

/// Categoria de joc, tradusă pentru afișare (necunoscută → ea însăși).
pub fn category_title(cat: &str) -> String {
    tr_opt(&format!("cat.{cat}")).unwrap_or(cat).to_string()
}

impl Lang {
    /// Aceeași limbă în tabelele din `polytabletop-core` / `polytabletop-games`
    /// (enum-uri separate, aceleași coduri).
    pub fn core(self) -> polytabletop_core::i18n::Lang {
        polytabletop_core::i18n::Lang::from_code(self.code())
            .unwrap_or(polytabletop_core::i18n::Lang::Ro)
    }
}

/// Titlul jocului în limba curentă (rezervă: titlul dat, adică româna).
pub fn game_title<'a>(id: &str, fallback: &'a str) -> &'a str {
    game_title_in(id, fallback, lang())
}

pub fn game_title_in<'a>(id: &str, fallback: &'a str, l: Lang) -> &'a str {
    polytabletop_games::i18n::title(id, l.core()).unwrap_or(fallback)
}

/// Regulile jocului în limba curentă (rezervă: textul dat, adică româna).
pub fn game_rules<'a>(id: &str, fallback: &'a str) -> &'a str {
    polytabletop_games::i18n::rules(id, lang().core()).unwrap_or(fallback)
}

/// Limba inițială: `--lang CODE` / `--lang=CODE`, apoi `POLYTABLETOP_LANG`, apoi limba
/// salvată în `gui.conf`, apoi `LC_ALL`/`LANG`, apoi ro.
pub fn detect(args: &[String]) -> Lang {
    detect_with(args, crate::settings::load_lang)
}

pub fn detect_with(args: &[String], saved: impl Fn() -> Option<Lang>) -> Lang {
    let from_args = args.iter().enumerate().find_map(|(i, a)| {
        if a == "--lang" {
            args.get(i + 1).and_then(|v| Lang::parse(v))
        } else {
            a.strip_prefix("--lang=").and_then(Lang::parse)
        }
    });
    let env = |k: &str| std::env::var(k).ok().and_then(|v| Lang::parse(&v));
    from_args
        .or_else(|| env("POLYTABLETOP_LANG"))
        .or_else(saved)
        .or_else(|| env("LC_ALL"))
        .or_else(|| env("LANG"))
        .unwrap_or(Lang::Ro)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn keys() -> BTreeSet<&'static str> {
        table().keys().copied().collect()
    }

    #[test]
    fn every_key_has_all_27_nonempty_languages() {
        for k in keys() {
            for l in Lang::ALL {
                let t = lookup(k, l).unwrap_or_else(|| panic!("{k}: lipsește {}", l.code()));
                assert!(!t.trim().is_empty(), "{k}/{} gol", l.code());
            }
        }
        assert_eq!(
            rows().count(),
            keys().len() * 27,
            "rânduri duplicate/necunoscute"
        );
    }

    #[test]
    fn language_list_is_complete() {
        assert_eq!(Lang::ALL.len(), 27);
        let codes: Vec<_> = Lang::ALL.iter().map(|l| l.code()).collect();
        let want =
            "en ro fr it es pt de hu sq hy bg hr cs el yi ru mk pl rmy sr sk tt tr uk rue eo la";
        assert_eq!(codes.join(" "), want);
        let mut u = codes.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), 27);
        for l in Lang::ALL {
            assert_eq!(Lang::parse(l.code()), Some(l));
            assert!(!l.native().is_empty());
        }
        assert_eq!(Lang::parse("rue_UA"), Some(Lang::Rue));
        // cele 19 limbi noi au și un echivalent în tabelele din core
        for l in Lang::ALL {
            assert_eq!(l.core().code(), l.code());
        }
    }

    #[test]
    fn scripts_are_right() {
        let has = |t: &str, f: fn(char) -> bool| t.chars().any(f);
        let cyr = |c: char| ('\u{0400}'..='\u{04FF}').contains(&c);
        let lat = |c: char| c.is_ascii_alphabetic();
        let heb = |c: char| ('\u{0590}'..='\u{05FF}').contains(&c);
        for k in keys() {
            for l in [Lang::Sr, Lang::Tt, Lang::Rue] {
                let t = lookup(k, l).unwrap();
                assert!(
                    has(t, cyr) || !has(t, |c| c.is_alphabetic()),
                    "{k}/{}",
                    l.code()
                );
            }
            let t = lookup(k, Lang::Rmy).unwrap();
            assert!(!has(t, cyr) && !has(t, heb), "{k}/rmy");
        }
        // idiș: scris ebraic (după ordonare vizuală)
        let yi = lookup("language", Lang::Yi).unwrap();
        assert!(has(yi, heb) && !has(yi, lat));
    }

    #[test]
    fn visual_order_rtl() {
        // pur ebraic: inversat
        assert_eq!(visual_rtl("אבג"), "גבא");
        // semnele combinate rămân după litera de bază
        assert_eq!(visual_rtl("בּא"), "אבּ");
        // placeholder și latină rămân în ordine; ordinea rulărilor se inversează
        assert_eq!(visual_rtl("אב {0} גד"), "דג {0} בא");
        assert_eq!(visual_rtl("אב Rust גד"), "דג Rust בא");
        // paranteze oglindite
        assert_eq!(visual_rtl("(אב)"), "(בא)");
        // linii independente
        assert_eq!(visual_rtl("אב\nגד"), "בא\nדג");
        // ASCII neschimbat
        assert_eq!(visual_rtl("abc (1)"), "abc (1)");
        // idempotent pe dublă aplicare pentru text ebraic simplu
        assert_eq!(visual_rtl(&visual_rtl("שלום עולם")), "שלום עולם");
        assert!(Lang::Yi.is_rtl() && !Lang::Ru.is_rtl());
        assert_eq!(Lang::Yi.native_display(), visual_rtl("ייִדיש"));
        assert_eq!(Lang::Ru.native_display(), "Русский");
    }

    #[test]
    fn placeholders_match_across_languages() {
        for k in keys() {
            let n = |l| {
                let t = lookup(k, l).unwrap();
                (0..5).filter(|i| t.contains(&format!("{{{i}}}"))).count()
            };
            for l in Lang::ALL {
                assert_eq!(n(l), n(Lang::Ro), "{k}/{}", l.code());
            }
        }
    }

    /// Toate cheile folosite în cod (`tr("…")`, `trf("…"`) există în gui.tsv.
    #[test]
    fn code_keys_exist() {
        let files = [
            include_str!("main.rs"),
            include_str!("session.rs"),
            include_str!("journal.rs"),
            include_str!("draw.rs"),
            include_str!("board.rs"),
            include_str!("menu.rs"),
            include_str!("scene_fx.rs"),
            include_str!("scene3d_ui.rs"),
            include_str!("access_ui.rs"),
            include_str!("share.rs"),
            include_str!("autofit.rs"),
        ];
        let known = keys();
        let mut used = BTreeSet::new();
        for src in files {
            for pat in ["tr(", "trf("] {
                let mut rest = src;
                while let Some(p) = rest.find(pat) {
                    let after = rest[p + pat.len()..].trim_start();
                    // nu număra `str(`, `fn tr(` etc.
                    let ok = !rest[..p].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                    if let (true, Some(q)) = (ok, after.strip_prefix('"')) {
                        if let Some(e) = q.find('"') {
                            used.insert(q[..e].to_string());
                        }
                    }
                    rest = &rest[p + pat.len()..];
                }
            }
        }
        assert!(used.len() > 30, "prea puține chei găsite: {}", used.len());
        for k in &used {
            assert!(known.contains(k.as_str()), "cheie lipsă din gui.tsv: {k}");
        }
        // opusul: nicio cheie moartă (în afara categoriilor, folosite dinamic)
        for k in &known {
            if !k.starts_with("cat.") {
                assert!(used.contains(*k), "cheie nefolosită: {k}");
            }
        }
    }

    // ---------- audit advers (format, scripturi, idiș vizual) ----------

    fn script_of(c: char) -> u8 {
        match c {
            '\u{00D7}' | '\u{00F7}' => 0,
            'A'..='Z' | 'a'..='z' | '\u{00C0}'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}' => 1,
            '\u{0400}'..='\u{052F}' => 2,
            '\u{0370}'..='\u{03FF}' | '\u{1F00}'..='\u{1FFF}' => 3,
            '\u{0530}'..='\u{058F}' => 4,
            '\u{0590}'..='\u{05FF}' | '\u{FB1D}'..='\u{FB4F}' => 5,
            _ => 0,
        }
    }

    #[test]
    fn tsv_format_is_strict() {
        let mut seen = BTreeSet::new();
        for (name, src) in [
            ("gui.tsv", include_str!("../data/gui.tsv")),
            ("gui_x.tsv", include_str!("../data/gui_x.tsv")),
        ] {
            assert!(!src.contains('\r'), "{name}: CR");
            for (n, line) in src.lines().enumerate() {
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let p: Vec<&str> = line.split('\t').collect();
                assert_eq!(p.len(), 3, "{name}:{} câmpuri != 3", n + 1);
                assert!(
                    Lang::parse(p[1]).is_some_and(|l| l.code() == p[1]),
                    "{name}:{} limbă {}",
                    n + 1,
                    p[1]
                );
                assert!(
                    seen.insert((p[0], p[1])),
                    "{name}:{} duplicat {}/{}",
                    n + 1,
                    p[0],
                    p[1]
                );
                let mut it = p[2].chars();
                while let Some(c) = it.next() {
                    if c == '\\' {
                        assert!(
                            matches!(it.next(), Some('n') | Some('t') | Some('\\')),
                            "{name}:{} escape",
                            n + 1
                        );
                    }
                    assert!(
                        !c.is_control() && c != '\u{FFFD}' && c != '\u{200B}' && c != '\u{FEFF}',
                        "{name}:{} caracter ilegal",
                        n + 1
                    );
                    assert!(
                        !('\u{202A}'..='\u{202E}').contains(&c)
                            && !('\u{2066}'..='\u{2069}').contains(&c),
                        "{name}:{} bidi",
                        n + 1
                    );
                }
            }
        }
    }

    #[test]
    fn placeholders_identical_and_scripts_not_mixed() {
        let ph = |t: &str| {
            let mut v: Vec<String> = vec![];
            let b: Vec<char> = t.chars().collect();
            let mut i = 0;
            while i < b.len() {
                if b[i] == '{' {
                    let j = (i..b.len())
                        .find(|&j| b[j] == '}')
                        .expect("acoladă neînchisă");
                    v.push(b[i..=j].iter().collect());
                    i = j;
                }
                i += 1;
            }
            v.sort();
            v
        };
        for k in keys() {
            let en = ph(lookup(k, Lang::En).unwrap());
            for l in Lang::ALL {
                let t = lookup(k, l).unwrap();
                assert_eq!(ph(t), en, "{k}/{}", l.code());
            }
        }
        // scripturi: citire directă din TSV (tabelul vizual al idișului are ordinea inversată, dar scriptul e același)
        for k in keys() {
            for l in Lang::ALL {
                let want = match l {
                    Lang::Tt | Lang::Uk | Lang::Bg | Lang::Mk | Lang::Sr | Lang::Rue | Lang::Ru => {
                        2
                    }
                    Lang::El => 3,
                    Lang::Hy => 4,
                    Lang::Yi => 5,
                    _ => 1,
                };
                let t = lookup(k, l).unwrap();
                let mut word = String::new();
                let check = |w: &mut String| {
                    let s: BTreeSet<u8> = w
                        .chars()
                        .filter(|c| c.is_alphabetic())
                        .map(script_of)
                        .filter(|s| *s != 0)
                        .collect();
                    assert!(
                        s.len() <= 1,
                        "{k}/{}: cuvânt cu scripturi amestecate «{w}»",
                        l.code()
                    );
                    if want != 1 {
                        assert!(!s.contains(&1) || s.len() == 1, "{k}/{}: «{w}»", l.code());
                    } else {
                        assert!(
                            s.iter().all(|x| *x == 1),
                            "{k}/{}: litere străine în «{w}»",
                            l.code()
                        );
                    }
                    w.clear();
                };
                for c in t.chars() {
                    if c.is_alphabetic()
                        || ('\u{0300}'..='\u{036F}').contains(&c)
                        || matches!(c, '\u{0591}'..='\u{05BD}' | '\u{05BF}' | '\u{05C1}'..='\u{05C2}' | '\u{05C4}'..='\u{05C5}' | '\u{05C7}')
                    {
                        word.push(c);
                    } else {
                        check(&mut word);
                    }
                }
                check(&mut word);
            }
        }
    }

    /// Fuzz determinist pentru ordonarea vizuală RTL: fără panică, aceleași caractere (în afara parantezelor oglindite),
    /// placeholder-ele `{n}` rămân întregi, semnele combinate nu rămân orfane, liniile rămân linii.
    #[test]
    fn visual_rtl_fuzz() {
        let alpha: Vec<char> = "אבגדהוזחטיכךלמםנןסעפףצץקרשתּׁ ײַייִ  {0}{1}{n} ()[]<>«»←→ abc XYZ 019 \n .,:;-—…\u{05BF}\u{05B7}\u{05B8}😀é".chars().collect();
        let mut st = 0x1234_5678_9abc_def0u64;
        let mut next = || {
            st ^= st << 13;
            st ^= st >> 7;
            st ^= st << 17;
            st
        };
        let mark = |c: char| matches!(c, '\u{0591}'..='\u{05BD}' | '\u{05BF}' | '\u{05C1}'..='\u{05C2}' | '\u{05C4}'..='\u{05C5}' | '\u{05C7}');
        // oglindirea parantezelor e legitimă: comparăm forma canonică
        let mirror = |c: char| match c {
            ')' => '(',
            ']' => '[',
            '>' => '<',
            '»' => '«',
            '→' => '←',
            c => c,
        };
        for _ in 0..30_000 {
            let len = (next() % 40) as usize;
            let s: String = (0..len)
                .map(|_| alpha[(next() % alpha.len() as u64) as usize])
                .collect();
            let v = visual_rtl(&s);
            let norm = |t: &str| {
                let mut c: Vec<char> = t.chars().map(mirror).collect();
                c.sort();
                c
            };
            assert_eq!(norm(&s), norm(&v), "multiset schimbat: {s:?} -> {v:?}");
            assert_eq!(s.matches('\n').count(), v.matches('\n').count());
            // `{0}` / `{1}` / `{n}` complete rămân întregi
            for ph in ["{0}", "{1}", "{n}"] {
                assert!(
                    v.matches(ph).count() >= s.matches(ph).count(),
                    "placeholder rupt {ph}: {s:?} -> {v:?}"
                );
            }
            // dacă intrarea nu are semne combinate orfane, nici ieșirea nu are
            let orphan = |t: &str| {
                t.split('\n').any(|l| {
                    let c: Vec<char> = l.chars().collect();
                    c.iter().enumerate().any(|(j, x)| {
                        mark(*x) && (j == 0 || !(script_of(c[j - 1]) == 5 || mark(c[j - 1])))
                    })
                })
            };
            if !orphan(&s) {
                assert!(!orphan(&v), "nikud orfan în ieșire: {s:?} -> {v:?}");
            }
        }
        // canale degenerate
        for s in [
            "",
            "\n",
            "{",
            "}",
            "{0",
            "0}",
            "\u{05B7}",
            "א\u{05B7}\u{05B7}",
            "((((",
            "א".repeat(10_000).as_str(),
        ] {
            let _ = visual_rtl(s);
        }
    }

    #[test]
    fn yiddish_table_is_visual_but_complete() {
        // în tabel idișul e stocat deja vizual: nicio cheie nu pierde placeholder-ele `{n}`
        for k in keys() {
            let yi = lookup(k, Lang::Yi).unwrap();
            let en = lookup(k, Lang::En).unwrap();
            for i in 0..6 {
                let ph = format!("{{{i}}}");
                assert_eq!(
                    en.matches(&ph).count(),
                    yi.matches(&ph).count(),
                    "{k}: {ph}"
                );
            }
        }
    }

    #[test]
    fn categories_translated() {
        for c in polytabletop_games::playable().iter().map(|p| p.category) {
            assert!(lookup(&format!("cat.{c}"), Lang::En).is_some(), "{c}");
        }
    }

    #[test]
    fn default_ro_and_fallback() {
        set_lang(Lang::Ro);
        assert_eq!(tr("undo"), "Anulează mutarea");
        assert_eq!(tr("nu_exista"), "nu_exista");
        assert_eq!(trf("wins", &["X"]), "Câștigă X!");
        assert_eq!(Lang::parse("hu_HU.UTF-8"), Some(Lang::Hu));
        assert_eq!(Lang::parse("xx"), None);
        let a = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(detect(&a(&["m", "--lang", "de"])), Lang::De);
        // limba salvată bate LANG, dar nu --lang
        assert_eq!(
            detect_with(&a(&["m", "--lang", "de"]), || Some(Lang::Fr)),
            Lang::De
        );
        assert_eq!(detect(&a(&["m", "--lang=fr"])), Lang::Fr);
    }
}
