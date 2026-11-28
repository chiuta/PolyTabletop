//! Setări persistente minime (doar limba): `gui.conf`, linii `cheie=valoare`.
//! Cale: `$XDG_CONFIG_HOME/polytabletop/gui.conf`, altfel `~/.config/polytabletop/gui.conf`.
//! Orice eroare de citire/scriere este ignorată (fallback tăcut). Fără dependențe noi.

use crate::gui_i18n::Lang;
use std::path::{Path, PathBuf};

pub fn conf_path() -> Option<PathBuf> {
    conf_path_from(
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}

pub fn conf_path_from(xdg: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    let base = xdg
        .filter(|p| p.is_absolute())
        .or_else(|| home.map(|h| h.join(".config")))?;
    Some(base.join("polytabletop").join("gui.conf"))
}

pub fn parse_lang(text: &str) -> Option<Lang> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        if k.trim() == "lang" {
            Lang::parse(v)
        } else {
            None
        }
    })
}

pub fn load_lang_from(path: &Path) -> Option<Lang> {
    parse_lang(&std::fs::read_to_string(path).ok()?)
}

pub fn save_lang_to(path: &Path, l: Lang) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    set_key_in(path, "lang", l.code())
}

/// Scrie `cheie=valoare` păstrând celelalte linii.
pub fn set_key_in(path: &Path, key: &str, val: &str) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let mut out: Vec<String> = old
        .lines()
        .filter(|l| {
            l.split_once('=')
                .map(|(k, _)| k.trim() != key)
                .unwrap_or(false)
        })
        .map(|l| l.to_string())
        .collect();
    out.push(format!("{key}={val}"));
    std::fs::write(path, out.join("\n") + "\n")
}

pub fn get_key_from(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then(|| v.trim().to_string())
    })
}

/// Indicator boolean salvat (`1`/`0`).
pub fn load_flag(key: &str) -> Option<bool> {
    let t = std::fs::read_to_string(conf_path()?).ok()?;
    match get_key_from(&t, key)?.as_str() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

pub fn save_flag(key: &str, v: bool) {
    if let Some(p) = conf_path() {
        let _ = set_key_in(&p, key, if v { "1" } else { "0" });
    }
}

/// Limba salvată (dacă există și e validă).
pub fn load_lang() -> Option<Lang> {
    load_lang_from(&conf_path()?)
}

/// Salvează limba; erorile se ignoră.
pub fn save_lang(l: Lang) {
    if let Some(p) = conf_path() {
        let _ = save_lang_to(&p, l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        let h = Some(PathBuf::from("/home/u"));
        assert_eq!(
            conf_path_from(Some("/x/cfg".into()), h.clone()),
            Some("/x/cfg/polytabletop/gui.conf".into())
        );
        // XDG relativ sau lipsă → ~/.config
        for x in [None, Some(PathBuf::from("rel")), Some(PathBuf::new())] {
            assert_eq!(
                conf_path_from(x, h.clone()),
                Some("/home/u/.config/polytabletop/gui.conf".into())
            );
        }
        assert_eq!(conf_path_from(None, None), None);
    }

    #[test]
    fn parse_and_roundtrip() {
        assert_eq!(parse_lang("x=1\n lang = hu \n"), Some(Lang::Hu));
        assert_eq!(parse_lang("lang=xx"), None);
        assert_eq!(parse_lang(""), None);
        let d = std::env::temp_dir().join(format!("pt-gui-conf-{}", std::process::id()));
        let p = d.join("sub").join("gui.conf");
        for l in Lang::ALL {
            save_lang_to(&p, l).unwrap();
            assert_eq!(load_lang_from(&p), Some(l));
        }
        let _ = std::fs::remove_dir_all(&d);
        // cale imposibilă: eroare, nu panică
        assert!(save_lang_to(Path::new("/proc/nu/exista/gui.conf"), Lang::Ro).is_err());
        // celelalte chei se păstrează
        set_key_in(&p, "anim", "0").unwrap();
        save_lang_to(&p, Lang::Fr).unwrap();
        let t = std::fs::read_to_string(&p).unwrap();
        assert_eq!(get_key_from(&t, "anim").as_deref(), Some("0"));
        assert_eq!(parse_lang(&t), Some(Lang::Fr));
        assert_eq!(load_lang_from(Path::new("/nu/exista")), None);
    }
}
