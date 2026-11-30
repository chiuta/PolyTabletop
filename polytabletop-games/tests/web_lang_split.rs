//! The browser engine embeds no translations: `tools/wasm/split_i18n.py` writes one titles file and one
//! rules file per language, which the page feeds to `i18n::load_tsv`. These tests check that the split
//! is lossless against the embedded table (the native behaviour) and that `load_tsv` is robust.
use polytabletop_core::i18n::{unescape, Lang};
use polytabletop_games::i18n;
use std::path::PathBuf;
use std::process::Command;

fn split_dir() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let script = root.join("tools/wasm/split_i18n.py");
    if !script.exists() {
        return None; // sparse checkouts / packaged crate
    }
    let out = std::env::temp_dir().join(format!("pt_lang_split_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let st = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg(&out)
        .output()
        .ok()?;
    assert!(
        st.status.success(),
        "{}",
        String::from_utf8_lossy(&st.stderr)
    );
    Some(out)
}

#[test]
fn split_files_reproduce_the_embedded_table() {
    let Some(dir) = split_dir() else { return };
    let ids: Vec<&str> = polytabletop_games::playable()
        .iter()
        .map(|p| p.id)
        .collect();
    assert!(ids.len() >= 1000);
    let mut checked = 0usize;
    for l in Lang::ALL {
        if l == Lang::Ro {
            assert!(
                !dir.join("ro.t.tsv").exists(),
                "ro must come from the catalog"
            );
            continue;
        }
        for (kind, rules) in [("t", false), ("r", true)] {
            let txt =
                std::fs::read_to_string(dir.join(format!("{}.{kind}.tsv", l.code()))).unwrap();
            let mut seen = 0usize;
            for line in txt.lines() {
                let p: Vec<&str> = line.splitn(4, '\t').collect();
                assert_eq!(p.len(), 4, "{line:.60}");
                assert_eq!(p[1], l.code());
                let (t, r) = i18n::entry(p[0], l).expect(p[0]);
                let want = if rules { r } else { t };
                let got = unescape(if rules { p[3] } else { p[2] });
                assert!(!got.is_empty());
                assert_eq!(got, want, "{} {}", l.code(), p[0]);
                seen += 1;
            }
            // nothing non-empty was dropped
            let expect = ids
                .iter()
                .filter(|id| {
                    i18n::entry(id, l).is_some_and(|e| !(if rules { e.1 } else { e.0 }).is_empty())
                })
                .count();
            assert!(seen >= expect, "{} {kind}: {seen} < {expect}", l.code());
            checked += seen;
        }
    }
    assert!(checked > 60_000, "{checked}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn load_tsv_is_robust_and_fieldwise() {
    // hostile / malformed lines must not panic and must not corrupt other entries
    i18n::load_tsv("\n#\n\t\t\n x\nid-only\nchess\t??\tT\tR\nchess\tzz\n\u{0}\t\u{0}\t\u{0}\n\r\n");
    let before = i18n::title("chess", Lang::De);
    i18n::load_tsv("chess\tde\t\t\n");
    assert_eq!(
        i18n::title("chess", Lang::De),
        before,
        "empty fields keep loaded data"
    );
    i18n::load_tsv("no-such-game\tde\tX\tY\n");
    assert_eq!(i18n::title("no-such-game", Lang::De), None);
}
