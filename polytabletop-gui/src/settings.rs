//! Setări persistente minime (doar limba): `gui.conf`, linii `cheie=valoare`.
//! Cale: `$XDG_CONFIG_HOME/polytabletop/gui.conf`, altfel `~/.config/polytabletop/gui.conf`.
//! Orice eroare de citire/scriere este ignorată (fallback tăcut). Fără dependențe noi.

use crate::gui_i18n::Lang;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Largest `gui.conf` we read (bytes); a bigger file is treated as unreadable.
pub const MAX_CONF: u64 = 1 << 20;

/// Reads a settings file with a size cap; binary / non-UTF-8 content is `None`.
pub fn read_capped(path: &Path) -> Option<String> {
    let f = std::fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    f.take(MAX_CONF + 1).read_to_end(&mut buf).ok()?;
    if buf.len() as u64 > MAX_CONF {
        return None;
    }
    String::from_utf8(buf).ok()
}

/// Writes through a temp file and a rename, so a crash or a full disk never leaves
/// a truncated config; a symlink at `path` is followed (the link survives).
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "out".into());
    let tmp = target.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, &target).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

fn strip_bom(t: &str) -> &str {
    t.strip_prefix('\u{feff}').unwrap_or(t)
}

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
    strip_bom(text).lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        if k.trim() == "lang" {
            Lang::parse(v)
        } else {
            None
        }
    })
}

pub fn load_lang_from(path: &Path) -> Option<Lang> {
    parse_lang(&read_capped(path)?)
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
    // A value cannot carry a newline (it would forge further keys).
    let val: String = val.chars().filter(|c| !c.is_control()).collect();
    let key: String = key
        .chars()
        .filter(|c| !c.is_control() && *c != '=')
        .collect();
    let old = read_capped(path).unwrap_or_default();
    // Every other line (comments included) is kept as it is.
    let mut out: Vec<String> = strip_bom(&old)
        .lines()
        .filter(|l| {
            l.split_once('=')
                .map(|(k, _)| k.trim() != key)
                .unwrap_or(true)
        })
        .map(|l| l.to_string())
        .collect();
    out.push(format!("{key}={val}"));
    write_atomic(path, (out.join("\n") + "\n").as_bytes())
}

pub fn get_key_from(text: &str, key: &str) -> Option<String> {
    strip_bom(text).lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then(|| v.trim().to_string())
    })
}

/// Indicator boolean salvat (`1`/`0`).
pub fn load_flag(key: &str) -> Option<bool> {
    let t = read_capped(&conf_path()?)?;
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
    fn adversarial_conf_files() {
        let d = std::env::temp_dir().join(format!("pt-gui-adv-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("gui.conf");
        // binary, empty, BOM, CRLF, giant file, directory: never a panic, sane answers
        std::fs::write(&p, [0xffu8, 0xfe, 0, 1, 2]).unwrap();
        assert_eq!(load_lang_from(&p), None);
        save_lang_to(&p, Lang::De).unwrap(); // overwrites the garbage
        assert_eq!(load_lang_from(&p), Some(Lang::De));
        std::fs::write(&p, "").unwrap();
        assert_eq!(load_lang_from(&p), None);
        std::fs::write(&p, "\u{feff}lang=fr\r\nanim=0\r\n").unwrap();
        assert_eq!(load_lang_from(&p), Some(Lang::Fr));
        assert_eq!(
            get_key_from(&std::fs::read_to_string(&p).unwrap(), "anim").as_deref(),
            Some("0")
        );
        std::fs::write(&p, "x=".to_string() + &"a".repeat(2 << 20)).unwrap();
        assert_eq!(load_lang_from(&p), None); // over the cap: ignored, not slurped
        assert_eq!(load_lang_from(&d), None);
        // comments and unrelated lines survive a save; a newline in a value cannot forge keys
        std::fs::write(&p, "# my notes\nanim=1\nlang=ro\n").unwrap();
        set_key_in(&p, "lang", "en\nanim=9").unwrap();
        let t = std::fs::read_to_string(&p).unwrap();
        assert!(t.contains("# my notes"), "{t}");
        assert_eq!(get_key_from(&t, "anim").as_deref(), Some("1"), "{t}");
        // a key with '=' or control characters cannot break the format
        set_key_in(&p, "a=b\nc", "v").unwrap();
        // symlink is followed, no temp files left
        #[cfg(unix)]
        {
            let real = d.join("real.conf");
            let link = d.join("link.conf");
            std::fs::write(&real, "anim=1\n").unwrap();
            std::os::unix::fs::symlink(&real, &link).unwrap();
            save_lang_to(&link, Lang::Hu).unwrap();
            assert!(std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink());
            assert_eq!(load_lang_from(&real), Some(Lang::Hu));
            // loop and dangling links: errors, not panics
            let a = d.join("a");
            let b = d.join("b");
            std::os::unix::fs::symlink(&b, &a).unwrap();
            std::os::unix::fs::symlink(&a, &b).unwrap();
            assert_eq!(load_lang_from(&a), None);
            let _ = save_lang_to(&a, Lang::Ro);
        }
        let tmp: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(tmp.is_empty(), "{tmp:?}");
        // unicode directory name
        let u = d.join("ștefan_日本語").join("gui.conf");
        save_lang_to(&u, Lang::Ro).unwrap();
        assert_eq!(load_lang_from(&u), Some(Lang::Ro));
        let _ = std::fs::remove_dir_all(&d);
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
