//! Audit adversar al titlurilor și regulilor localizate (`data/i18n/titles_*.tsv`): fiecare dintre cele 1200 de jocuri are
//! titlu ȘI reguli proprii în fiecare dintre cele 27 de limbi (căutare brută, fără rezerva pe engleză/română), fișierele sunt
//! bine formate (fără tab/newline corupt), fără scripturi amestecate în cuvinte, fără reguli netraduse, idiș în ordine logică.
use polytabletop_core::i18n::Lang;
use polytabletop_games as pg;
use std::collections::{BTreeSet, HashSet};

#[derive(PartialEq, Clone, Copy)]
enum Sc {
    Latin,
    Cyrillic,
    Greek,
    Armenian,
    Hebrew,
    Other,
}

fn script(c: char) -> Sc {
    match c {
        'A'..='Z' | 'a'..='z' | '\u{00C0}'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}' => {
            if c == '\u{00D7}' || c == '\u{00F7}' {
                Sc::Other
            } else {
                Sc::Latin
            }
        }
        '\u{0400}'..='\u{052F}' => Sc::Cyrillic,
        '\u{0370}'..='\u{03FF}' | '\u{1F00}'..='\u{1FFF}' => Sc::Greek,
        '\u{0530}'..='\u{058F}' => Sc::Armenian,
        '\u{0590}'..='\u{05FF}' | '\u{FB1D}'..='\u{FB4F}' => Sc::Hebrew,
        _ => Sc::Other,
    }
}

/// Semne combinate ebraice (nikud/cantilație), fără maqaf (U+05BE) și semnele de punctuație.
fn is_nikud(c: char) -> bool {
    matches!(c, '\u{0591}'..='\u{05BD}' | '\u{05BF}' | '\u{05C1}'..='\u{05C2}' | '\u{05C4}'..='\u{05C5}' | '\u{05C7}')
}

fn native(l: Lang) -> Option<Sc> {
    Some(match l {
        Lang::Tt | Lang::Uk | Lang::Bg | Lang::Mk | Lang::Sr | Lang::Rue | Lang::Ru => Sc::Cyrillic,
        Lang::El => Sc::Greek,
        Lang::Hy => Sc::Armenian,
        Lang::Yi => Sc::Hebrew,
        _ => return None,
    })
}

/// Cuvinte care amestecă latina cu scriptul nativ al limbii.
fn mixed_words(t: &str, sc: Sc) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let flush = |cur: &mut String, out: &mut Vec<String>| {
        let s: Vec<Sc> = cur
            .chars()
            .filter(|c| c.is_alphabetic())
            .map(script)
            .collect();
        if s.contains(&sc) && s.contains(&Sc::Latin) {
            out.push(cur.clone());
        }
        cur.clear();
    };
    for c in t.chars() {
        if c.is_alphabetic() || ('\u{0300}'..='\u{036F}').contains(&c) || is_nikud(c) {
            cur.push(c);
        } else {
            flush(&mut cur, &mut out);
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// Excepții documentate: nume de joc latin (cu sufix gramatical nativ) păstrat ca simbol de mutare/piesă.
fn mixed_allowed(id: &str, l: Lang, w: &str) -> bool {
    id == "tiddlywinks" && l == Lang::Tt && w.starts_with("wink")
}

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/i18n")
}

#[test]
fn tsv_files_are_well_formed_and_all_embedded() {
    let loader = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/i18n.rs"),
    )
    .unwrap();
    let mut files = 0;
    for e in std::fs::read_dir(data_dir()).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if !name.starts_with("titles_") || !name.ends_with(".tsv") {
            continue;
        }
        files += 1;
        assert!(
            loader.contains(&format!("data/i18n/{name}\"")),
            "{name}: nu e încorporat în src/i18n.rs (FILES)"
        );
        let src = std::fs::read_to_string(&p).unwrap();
        assert!(!src.contains('\r'), "{name}: CR");
        let mut seen: HashSet<(String, String)> = HashSet::new();
        for (n, line) in src.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(
                f.len(),
                4,
                "{name}:{} câmpuri != 4 (tab corupt?): {}",
                n + 1,
                &line[..line.len().min(80)]
            );
            assert!(
                Lang::from_code(f[1]).is_some(),
                "{name}:{} limbă {}",
                n + 1,
                f[1]
            );
            assert!(
                pg::find(f[0]).is_some(),
                "{name}:{} id necunoscut {}",
                n + 1,
                f[0]
            );
            assert!(
                seen.insert((f[0].into(), f[1].into())),
                "{name}:{} duplicat {}/{}",
                n + 1,
                f[0],
                f[1]
            );
            for fld in [f[2], f[3]] {
                // escape-uri valide și fără caractere de control/bidi/lățime zero
                let mut it = fld.chars();
                while let Some(c) = it.next() {
                    if c == '\\' {
                        let x = it.next();
                        assert!(
                            matches!(x, Some('n') | Some('t') | Some('\\')),
                            "{name}:{} escape invalid",
                            n + 1
                        );
                    }
                    assert!(
                        !c.is_control(),
                        "{name}:{} control U+{:04X}",
                        n + 1,
                        c as u32
                    );
                    assert!(
                        c != '\u{FFFD}' && c != '\u{200B}' && c != '\u{FEFF}',
                        "{name}:{} caracter ilegal U+{:04X}",
                        n + 1,
                        c as u32
                    );
                    assert!(
                        !('\u{202A}'..='\u{202E}').contains(&c)
                            && !('\u{2066}'..='\u{2069}').contains(&c),
                        "{name}:{} bidi explicit",
                        n + 1
                    );
                }
            }
            assert_eq!(
                f[2],
                f[2].trim(),
                "{name}:{} titlu cu spații la capete",
                n + 1
            );
            assert!(
                f[2].chars().count() <= 120,
                "{name}:{} titlu prea lung",
                n + 1
            );
        }
    }
    assert!(files >= 50, "doar {files} fișiere");
}

#[test]
fn every_game_has_own_title_and_rules_in_all_27_languages() {
    let mut missing = vec![];
    let mut n = 0;
    for p in pg::playable() {
        n += 1;
        for l in Lang::ALL {
            match pg::i18n::entry(p.id, l) {
                Some((t, r)) if !t.trim().is_empty() && !r.trim().is_empty() => {}
                _ => missing.push(format!("{}/{}", p.id, l.code())),
            }
        }
    }
    assert!(n >= 1200, "doar {n} jocuri");
    assert!(
        missing.is_empty(),
        "{} intrări lipsă/goale (fără rezervă): {:?}",
        missing.len(),
        &missing[..missing.len().min(30)]
    );
}

#[test]
fn rules_are_really_translated() {
    let mut same_en = vec![];
    let mut same_ro = vec![];
    let mut english_looking = vec![];
    const EN: [&str; 12] = [
        "the", "and", "with", "each", "player", "wins", "when", "then", "from", "first", "after",
        "your",
    ];
    for p in pg::playable() {
        let (_, en) = pg::i18n::entry(p.id, Lang::En).unwrap();
        let (_, ro) = pg::i18n::entry(p.id, Lang::Ro).unwrap();
        for l in Lang::ALL {
            if matches!(l, Lang::En | Lang::Ro) {
                continue;
            }
            let (_, r) = pg::i18n::entry(p.id, l).unwrap();
            let letters = r.chars().filter(|c| c.is_alphabetic()).count();
            if letters >= 20 && r == en {
                same_en.push(format!("{}/{}", p.id, l.code()));
            }
            if letters >= 20 && r == ro {
                same_ro.push(format!("{}/{}", p.id, l.code()));
            }
            // text în mare parte englezesc într-o limbă care nu e engleza
            let words: Vec<String> = r
                .split(|c: char| !c.is_ascii_alphabetic() && c != '\'')
                .filter(|w| !w.is_empty())
                .map(|w| w.to_lowercase())
                .collect();
            let hits = words.iter().filter(|w| EN.contains(&w.as_str())).count();
            if hits >= 8 && hits * 10 > words.len() {
                english_looking.push(format!("{}/{}", p.id, l.code()));
            }
        }
    }
    assert!(
        same_en.is_empty(),
        "{} reguli identice cu engleza: {:?}",
        same_en.len(),
        &same_en[..same_en.len().min(20)]
    );
    assert!(
        same_ro.is_empty(),
        "{} reguli identice cu româna: {:?}",
        same_ro.len(),
        &same_ro[..same_ro.len().min(20)]
    );
    assert!(
        english_looking.is_empty(),
        "reguli în engleză: {english_looking:?}"
    );
}

#[test]
fn native_script_languages_use_their_script_without_mixing() {
    let mut bad_mixed = vec![];
    let mut no_native = vec![];
    for p in pg::playable() {
        for l in Lang::ALL {
            let (t, r) = pg::i18n::entry(p.id, l).unwrap();
            if let Some(sc) = native(l) {
                let has = |s: &str| s.chars().any(|c| script(c) == sc);
                // excepție: un singur nume propriu latin (ex. „Hex”) poate rămâne titlu
                if !has(t) && !(p.id == "hex" && l == Lang::Ru) {
                    no_native.push(format!("{}/{} titlu", p.id, l.code()));
                }
                if !has(r) {
                    no_native.push(format!("{}/{} reguli", p.id, l.code()));
                }
                for s in [t, r] {
                    for w in mixed_words(s, sc) {
                        if !mixed_allowed(p.id, l, &w) {
                            bad_mixed.push(format!("{}/{}: {w}", p.id, l.code()));
                        }
                    }
                }
            } else {
                // scriere latină: nicio literă chirilică/greacă/armeană/ebraică rătăcită
                for s in [t, r] {
                    let odd: BTreeSet<char> = s
                        .chars()
                        .filter(|c| {
                            c.is_alphabetic() && !matches!(script(*c), Sc::Latin | Sc::Other)
                        })
                        .filter(|c| !matches!(script(*c), Sc::Greek) || p.id != "agenti")
                        .collect();
                    // Σ (sumă) în „agenti” e permis; ª/º sunt ordinale latine
                    assert!(
                        odd.is_empty(),
                        "{}/{}: litere străine {odd:?}",
                        p.id,
                        l.code()
                    );
                }
            }
        }
    }
    assert!(
        no_native.is_empty(),
        "fără script nativ: {:?}",
        &no_native[..no_native.len().min(20)]
    );
    assert!(
        bad_mixed.is_empty(),
        "{} cuvinte cu scripturi amestecate: {:?}",
        bad_mixed.len(),
        &bad_mixed[..bad_mixed.len().min(30)]
    );
}

#[test]
fn yiddish_titles_and_rules_are_in_logical_order() {
    let ok_prev = |p: char| script(p) == Sc::Hebrew || ('\u{0591}'..='\u{05C7}').contains(&p);
    for p in pg::playable() {
        let (t, r) = pg::i18n::entry(p.id, Lang::Yi).unwrap();
        for s in [t, r] {
            let ch: Vec<char> = s.chars().collect();
            for (i, c) in ch.iter().enumerate() {
                if "ךםןףץ".contains(*c) {
                    let prev = if i == 0 { ' ' } else { ch[i - 1] };
                    assert!(
                        ok_prev(prev),
                        "{}/yi: literă finală la început de cuvânt (ordine vizuală?): {}",
                        p.id,
                        &s[..s.len().min(60)]
                    );
                }
            }
            // niciun semn combinat (nikud) fără literă de bază înaintea lui
            for (i, c) in ch.iter().enumerate() {
                if is_nikud(*c) {
                    assert!(
                        i > 0 && (script(ch[i - 1]) == Sc::Hebrew || is_nikud(ch[i - 1])),
                        "{}/yi: nikud orfan",
                        p.id
                    );
                }
            }
        }
    }
}
