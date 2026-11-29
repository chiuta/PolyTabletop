//! Audit adversar al tabelelor de interfață (`data/ui.tsv`, `data/ui_x.tsv`): format, completitudine în 27 de limbi,
//! substituții identice, text netradus, scripturi amestecate, idiș (RTL) și caractere de control.
use polytabletop_core::i18n::{ui_entries, Lang};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const FILES: [(&str, &str); 2] = [
    ("ui.tsv", include_str!("../data/ui.tsv")),
    ("ui_x.tsv", include_str!("../data/ui_x.tsv")),
];

#[derive(PartialEq, Clone, Copy, Debug)]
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

/// Cuvinte (rulări de litere + semne combinate) care amestecă latina cu scriptul nativ.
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
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        // `\n` literal (în fișier) nu e literă: sare peste „n” de după backslash
        if c == '\\' {
            chars.next();
            flush(&mut cur, &mut out);
            continue;
        }
        if c.is_alphabetic() || ('\u{0300}'..='\u{036F}').contains(&c) || is_nikud(c) {
            cur.push(c);
        } else {
            flush(&mut cur, &mut out);
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn placeholders(t: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let b: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '{' {
            let mut j = i + 1;
            while j < b.len() && b[j] != '}' && b[j] != '{' {
                j += 1;
            }
            assert!(j < b.len() && b[j] == '}', "acoladă neînchisă în «{t}»");
            v.push(b[i..=j].iter().collect());
            i = j;
        } else if b[i] == '}' {
            panic!("acoladă închisă fără pereche în «{t}»");
        }
        i += 1;
    }
    for pat in ["%s", "%d", "%i", "%f", "%1$", "%2$"] {
        if t.contains(pat) {
            v.push(pat.to_string());
        }
    }
    v.sort();
    v
}

#[test]
fn tsv_format_is_clean() {
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for (name, src) in FILES {
        assert!(!src.contains('\r'), "{name}: CR în fișier");
        for (n, line) in src.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let p: Vec<&str> = line.split('\t').collect();
            assert_eq!(
                p.len(),
                3,
                "{name}:{} câmpuri != 3 (tab în text sau lipsă): {line}",
                n + 1
            );
            assert!(
                Lang::from_code(p[1]).is_some(),
                "{name}:{} limbă necunoscută {}",
                n + 1,
                p[1]
            );
            assert!(
                !p[0].is_empty()
                    && p[0]
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_'),
                "{name}:{} cheie",
                n + 1
            );
            assert!(
                seen.insert((p[0].to_string(), p[1].to_string())),
                "{name}:{} duplicat {}/{}",
                n + 1,
                p[0],
                p[1]
            );
            let t = p[2];
            assert!(!t.trim().is_empty(), "{name}:{} text gol", n + 1);
            // escape-uri valide: doar \n, \t, \\
            let mut it = t.chars();
            while let Some(c) = it.next() {
                if c == '\\' {
                    let x = it.next();
                    assert!(
                        matches!(x, Some('n') | Some('t') | Some('\\')),
                        "{name}:{} escape invalid în {line}",
                        n + 1
                    );
                }
                assert!(
                    !c.is_control(),
                    "{name}:{} caracter de control U+{:04X}",
                    n + 1,
                    c as u32
                );
                assert_ne!(c, '\u{FFFD}', "{name}:{} caracter de înlocuire", n + 1);
                assert!(
                    !('\u{202A}'..='\u{202E}').contains(&c)
                        && !('\u{2066}'..='\u{2069}').contains(&c),
                    "{name}:{} caracter bidi explicit",
                    n + 1
                );
                assert!(
                    c != '\u{200B}' && c != '\u{FEFF}',
                    "{name}:{} spațiu de lățime zero",
                    n + 1
                );
            }
            // text afișat: fără \t sau \n literali rămași după unescape în exces
            assert!(!t.contains("\\\\n"), "{name}:{} \\\\n suspect", n + 1);
        }
    }
}

#[test]
fn every_key_complete_in_27_languages_with_same_placeholders() {
    let e = ui_entries();
    let mut by: BTreeMap<&str, HashMap<Lang, &str>> = BTreeMap::new();
    for (k, l, t) in &e {
        by.entry(*k).or_default().insert(*l, *t);
    }
    assert!(by.len() >= 20);
    for (k, m) in &by {
        assert_eq!(m.len(), 27, "{k}: {} limbi", m.len());
        let en = placeholders(m[&Lang::En]);
        for l in Lang::ALL {
            let t = m[&l];
            assert!(!t.trim().is_empty(), "{k}/{}", l.code());
            assert_eq!(
                placeholders(t),
                en,
                "{k}/{}: substituții diferite de engleză",
                l.code()
            );
        }
    }
}

#[test]
fn no_untranslated_copies_of_english_or_romanian() {
    let e = ui_entries();
    let mut by: BTreeMap<&str, HashMap<Lang, &str>> = BTreeMap::new();
    for (k, l, t) in &e {
        by.entry(*k).or_default().insert(*l, *t);
    }
    // text identic cu engleza/româna într-o altă limbă: suspect (cognații scurte sunt permise)
    let mut sus = vec![];
    for (k, m) in &by {
        let (en, ro) = (m[&Lang::En], m[&Lang::Ro]);
        for l in Lang::ALL {
            if matches!(l, Lang::En | Lang::Ro) {
                continue;
            }
            let t = m[&l];
            let letters = t.chars().filter(|c| c.is_alphabetic()).count();
            if letters >= 12 && (t == en || t == ro) {
                sus.push(format!("{k}/{}", l.code()));
            }
        }
    }
    assert!(
        sus.is_empty(),
        "texte netraduse (identice cu en/ro): {sus:?}"
    );
}

#[test]
fn scripts_are_not_mixed_and_native_script_present() {
    for (k, l, t) in ui_entries() {
        let Some(sc) = native(l) else {
            // limbile cu scriere latină: fără litere din alte scripturi
            let odd: Vec<char> = t
                .chars()
                .filter(|c| c.is_alphabetic() && !matches!(script(*c), Sc::Latin | Sc::Other))
                .collect();
            assert!(odd.is_empty(), "{k}/{}: litere străine {odd:?}", l.code());
            continue;
        };
        let letters: Vec<char> = t.chars().filter(|c| c.is_alphabetic()).collect();
        if letters.len() >= 3 {
            assert!(
                letters.iter().any(|c| script(*c) == sc),
                "{k}/{}: nicio literă din scriptul nativ în «{t}»",
                l.code()
            );
        }
        let m = mixed_words(t, sc);
        assert!(
            m.is_empty(),
            "{k}/{}: cuvinte cu scripturi amestecate {m:?}",
            l.code()
        );
    }
}

#[test]
fn yiddish_is_stored_in_logical_order() {
    // forma finală (ךםןףץ) nu apare niciodată la începutul unui cuvânt; dacă textul ar fi fost lipit în ordine vizuală (inversat),
    // formele finale ar apărea la început de cuvânt
    for (k, l, t) in ui_entries() {
        if l != Lang::Yi {
            continue;
        }
        let ch: Vec<char> = t.chars().collect();
        for (i, c) in ch.iter().enumerate() {
            if "ךםןףץ".contains(*c) {
                let prev = if i == 0 { ' ' } else { ch[i - 1] };
                assert!(
                    script(prev) == Sc::Hebrew || is_nikud(prev),
                    "{k}/yi: literă finală la început de cuvânt (text inversat?): «{t}»"
                );
            }
        }
    }
}
