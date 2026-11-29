//! Localised game titles and rules.
//!
//! Data: `data/i18n/titles_*.tsv`, lines `id<TAB>lang<TAB>title<TAB>rules`
//! (`\n`, `\t`, `\\` escapes; `#` comments). Later files override earlier ones.
//! Missing entries fall back to English, then to the Romanian `Playable.title` / `Playable.rules`.

use polytabletop_core::i18n::{unescape, Lang};
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Embedded files, in override order (later files override earlier ones).
/// Only with the `embed-i18n` feature (default on); the browser build leaves them out and
/// receives one language at a time through [`load_tsv`].
#[cfg(feature = "embed-i18n")]
const FILES: [&str; 52] = [
    include_str!("../data/i18n/titles_00.tsv"),
    include_str!("../data/i18n/titles_01.tsv"),
    include_str!("../data/i18n/titles_02.tsv"),
    include_str!("../data/i18n/titles_03.tsv"),
    include_str!("../data/i18n/titles_P1.tsv"),
    include_str!("../data/i18n/titles_P2.tsv"),
    include_str!("../data/i18n/titles_P3.tsv"),
    include_str!("../data/i18n/titles_P4.tsv"),
    include_str!("../data/i18n/titles_Q1.tsv"),
    include_str!("../data/i18n/titles_Q2.tsv"),
    include_str!("../data/i18n/titles_Q3.tsv"),
    include_str!("../data/i18n/titles_Q4.tsv"),
    include_str!("../data/i18n/titles_Q5.tsv"),
    include_str!("../data/i18n/titles_Q6.tsv"),
    include_str!("../data/i18n/titles_B2.tsv"),
    include_str!("../data/i18n/titles_B1.tsv"),
    include_str!("../data/i18n/titles_B6.tsv"),
    include_str!("../data/i18n/titles_B3.tsv"),
    include_str!("../data/i18n/titles_B5.tsv"),
    include_str!("../data/i18n/titles_B4.tsv"),
    include_str!("../data/i18n/titles_T2.tsv"),
    include_str!("../data/i18n/titles_C1.tsv"),
    include_str!("../data/i18n/titles_C3.tsv"),
    include_str!("../data/i18n/titles_C4.tsv"),
    include_str!("../data/i18n/titles_C5.tsv"),
    include_str!("../data/i18n/titles_C2.tsv"),
    include_str!("../data/i18n/titles_C6.tsv"),
    include_str!("../data/i18n/titles_T1.tsv"), // T1
    include_str!("../data/i18n/titles_T3.tsv"), // T3
    include_str!("../data/i18n/titles_T4.tsv"),
    include_str!("../data/i18n/titles_T5.tsv"),
    include_str!("../data/i18n/titles_T6.tsv"), // T6
    include_str!("../data/i18n/titles_D1.tsv"),
    include_str!("../data/i18n/titles_sk.tsv"),
    include_str!("../data/i18n/titles_tt.tsv"),
    include_str!("../data/i18n/titles_tr.tsv"),
    include_str!("../data/i18n/titles_uk.tsv"),
    include_str!("../data/i18n/titles_X_mk.tsv"),
    include_str!("../data/i18n/titles_X_pl.tsv"),
    include_str!("../data/i18n/titles_X_rmy.tsv"),
    include_str!("../data/i18n/titles_X_sr.tsv"),
    include_str!("../data/i18n/titles_sq.tsv"),
    include_str!("../data/i18n/titles_hy.tsv"),
    include_str!("../data/i18n/titles_bg.tsv"),
    include_str!("../data/i18n/titles_hr.tsv"),
    include_str!("../data/i18n/titles_X_rue.tsv"),
    include_str!("../data/i18n/titles_X_eo.tsv"),
    include_str!("../data/i18n/titles_X_la.tsv"),
    include_str!("../data/i18n/titles_cs.tsv"),
    include_str!("../data/i18n/titles_el.tsv"),
    include_str!("../data/i18n/titles_yi.tsv"),
    include_str!("../data/i18n/titles_ru.tsv"),
];

type Entry = (&'static str, &'static str);
type Table = HashMap<Lang, HashMap<&'static str, Entry>>;

fn leak(s: &str) -> &'static str {
    Box::leak(unescape(s).into_boxed_str())
}

fn parse_into(m: &mut Table, src: &str) {
    for line in src.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut p = line.splitn(4, '\t');
        let (Some(id), Some(l), Some(t)) = (p.next(), p.next(), p.next()) else {
            continue;
        };
        let r = p.next().unwrap_or("");
        if let Some(l) = Lang::from_code(l) {
            // ids are 'static only through the leak.
            m.entry(l).or_default().insert(leak(id), (leak(t), leak(r)));
        }
    }
}

fn table() -> &'static RwLock<Table> {
    static T: OnceLock<RwLock<Table>> = OnceLock::new();
    T.get_or_init(|| {
        #[allow(unused_mut)]
        let mut m: Table = HashMap::new();
        #[cfg(feature = "embed-i18n")]
        for f in FILES {
            parse_into(&mut m, f);
        }
        RwLock::new(m)
    })
}

/// Adds (or overrides) entries from TSV text, same format as the embedded files
/// (`id<TAB>lang<TAB>title<TAB>rules`); empty fields keep what is already loaded. Used by the WebAssembly build, which does not embed
/// the 27-language data and fetches one language file at a time.
pub fn load_tsv(src: &str) {
    let mut m: Table = HashMap::new();
    parse_into(&mut m, src);
    let mut t = table().write().unwrap_or_else(|e| e.into_inner());
    for (l, es) in m {
        let dst = t.entry(l).or_default();
        for (id, (title, rules)) in es {
            // field-wise: a titles-only file and a rules-only file can arrive separately
            let cur = dst.entry(id).or_insert(("", ""));
            if !title.is_empty() {
                cur.0 = title;
            }
            if !rules.is_empty() {
                cur.1 = rules;
            }
        }
    }
}

/// Raw lookup of an id in a language (no fallback), as `(title, rules)`; either may be empty.
pub fn entry(id: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    table()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(&lang)?
        .get(id)
        .copied()
}

/// Lookup order before the catalog's Romanian text. The browser build embeds no Romanian
/// entries (they equal the catalog), so there Romanian must not fall through to English.
fn chain(lang: Lang) -> Vec<Lang> {
    #[cfg(not(feature = "embed-i18n"))]
    if lang == Lang::Ro {
        return vec![Lang::Ro];
    }
    vec![lang, Lang::En]
}

/// Title of game `id` in `lang`; falls back to English, then to the Romanian
/// `Playable.title`. `None` for unknown ids.
pub fn title(id: &str, lang: Lang) -> Option<&'static str> {
    let ro = crate::find(id)?;
    Some(
        chain(lang)
            .into_iter()
            .find_map(|l| entry(id, l).map(|e| e.0).filter(|t| !t.is_empty()))
            .unwrap_or(ro.title),
    )
}

/// Rules of game `id` in `lang`; falls back to English, then to the Romanian `Playable.rules`.
pub fn rules(id: &str, lang: Lang) -> Option<&'static str> {
    let ro = crate::find(id)?;
    Some(
        chain(lang)
            .into_iter()
            .find_map(|l| entry(id, l).map(|e| e.1).filter(|t| !t.is_empty()))
            .unwrap_or(ro.rules),
    )
}

#[cfg(all(test, feature = "embed-i18n"))]
mod tests {
    use super::*;

    #[test]
    fn chess_sample_all_languages() {
        let want = [
            "Chess",
            "Șah",
            "Échecs",
            "Scacchi",
            "Ajedrez",
            "Xadrez",
            "Schach",
            "Sakk",
            "Šach",
            "Шахмат",
            "Satranç",
            "Шахи",
            "Shahu",
            "Շախմատ",
            "Шах",
            "Šah",
        ];
        for (l, w) in Lang::ALL.into_iter().zip(want) {
            assert_eq!(title("chess", l), Some(w));
            assert!(rules("chess", l).unwrap().contains("e2e4"));
        }
    }

    #[test]
    fn chess_title_cs_el_yi_ru() {
        for (c, w) in [
            ("cs", "Šachy"),
            ("el", "Σκάκι"),
            ("yi", "שאָך"),
            ("ru", "Шахматы"),
        ] {
            let l = Lang::from_code(c).unwrap();
            assert_eq!(title("chess", l), Some(w));
            assert!(rules("chess", l).unwrap().contains("e2e4"));
        }
    }

    #[test]
    fn fallback_to_romanian() {
        let ro = crate::find("chess").unwrap();
        assert_eq!(rules("chess", Lang::Ro), Some(ro.rules));
        assert_eq!(title("no-such-game", Lang::De), None);
    }

    #[test]
    fn every_playable_game_is_translated_in_all_languages() {
        for p in crate::playable() {
            for l in Lang::ALL {
                let t = title(p.id, l).unwrap_or_else(|| panic!("no title {} {:?}", p.id, l));
                let r = rules(p.id, l).unwrap_or_else(|| panic!("no rules {} {:?}", p.id, l));
                assert!(
                    !t.trim().is_empty() && !r.trim().is_empty(),
                    "{} {:?}",
                    p.id,
                    l
                );
                if l == Lang::Ro {
                    assert_eq!(t, p.title, "{}", p.id);
                    assert_eq!(r, p.rules, "{}", p.id);
                }
            }
        }
    }
    #[test]
    fn move_tokens_are_kept_in_every_language() {
        let need: &[(&str, &[&str])] = &[
            ("pachisi", &["intră", "= 25", "= 10", "6, 10"]),
            (
                "roata",
                &[
                    "avansez facultate",
                    "avansez ucenicie",
                    "avansez afacere",
                    "avansez salariu",
                    "avansez cumpar",
                ],
            ),
            ("reverdire", &["generatie", "compra N", "pune c3"]),
            ("fanorona", &["c3-d3a-d4w-e5a", "e2-e3"]),
            (
                "tcg_cerneala",
                &[
                    "pesca",
                    "cerneala N",
                    "joaca N",
                    "misiune P",
                    "provocare P e Q",
                    "fin",
                ],
            ),
            (
                "tinuturi",
                &["24", "48", "pune e6-e7", "alege N", "descarta"],
            ),
            (
                "portret",
                &[
                    "intreb ochelari",
                    "raspund da/nu",
                    "ghicesc Matei",
                    "verdict corect / verdict gresit",
                ],
            ),
        ];
        for (id, toks) in need {
            for l in Lang::ALL {
                let r = rules(id, l).unwrap();
                for t in *toks {
                    // `raspund da/nu` apare în toate limbile ca atare; restul la fel.
                    assert!(r.contains(t), "{id} {:?}: lipsește «{t}» în: {r}", l);
                }
            }
        }
    }

    #[test]
    fn load_tsv_overrides_and_parses_escapes() {
        // a language file as the browser receives it: same format as the embedded data
        load_tsv("# c\nchess\tcs\tŠachy-test\tř1\\n2\\tx\nbogus line\n\n");
        assert_eq!(title("chess", Lang::Cs), Some("Šachy-test"));
        assert_eq!(rules("chess", Lang::Cs), Some("ř1\n2\tx"));
        // other languages and ids are untouched
        assert_eq!(title("chess", Lang::Ru), Some("Шахматы"));
    }
}
