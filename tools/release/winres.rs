//! Windows resources without any build dependency (no `winres`/`embed-resource`, no rc.exe, no windres).
//!
//! Writes a binary `.res` file (the format the MSVC and LLD linkers accept directly) with: application icon
//! (RT_GROUP_ICON + RT_ICON), version information (RT_VERSION) and an application manifest (RT_MANIFEST).
//! Shared by the `build.rs` of the shipped binaries (`#[path]` include) and by the test
//! `polytabletop/tests/winres.rs`, so the generator is checked on every platform, not only on Windows.

/// What goes into the executable's Properties dialog.
pub struct Info<'a> {
    pub product: &'a str,
    pub description: &'a str,
    pub version: &'a str,
    pub company: &'a str,
    pub copyright: &'a str,
    pub original_filename: &'a str,
    /// Contents of a `.ico` file (PNG or BMP images); `None` = no icon.
    pub icon: Option<&'a [u8]>,
}

/// "1.2.3-rc1" -> [1, 2, 3, 0]; missing or non-numeric parts count as 0.
pub fn parse_version(v: &str) -> [u16; 4] {
    let mut out = [0u16; 4];
    for (i, part) in v.split(['.', '-', '+']).take(4).enumerate() {
        match part.parse::<u16>() {
            Ok(n) => out[i] = n,
            Err(_) => break,
        }
    }
    out
}

fn pad4(v: &mut Vec<u8>) {
    while !v.len().is_multiple_of(4) {
        v.push(0);
    }
}
fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn wstr(v: &mut Vec<u8>, s: &str) {
    for u in s.encode_utf16() {
        u16le(v, u);
    }
    u16le(v, 0);
}

enum Id<'a> {
    Num(u16),
    #[allow(dead_code)]
    Name(&'a str),
}
fn id_bytes(v: &mut Vec<u8>, id: &Id) {
    match id {
        Id::Num(n) => {
            u16le(v, 0xFFFF);
            u16le(v, *n);
        }
        Id::Name(s) => wstr(v, s),
    }
}

/// One `.res` entry: header (aligned to 4) + data (padded to 4).
fn entry(out: &mut Vec<u8>, ty: Id, name: Id, mem_flags: u16, data: &[u8]) {
    let mut h = Vec::new();
    id_bytes(&mut h, &ty);
    id_bytes(&mut h, &name);
    pad4(&mut h);
    u32le(&mut h, 0); // DataVersion
    u16le(&mut h, mem_flags);
    u16le(&mut h, 0x0409); // LANGID: en-US (neutral text, the version block lists the same)
    u32le(&mut h, 0); // Version
    u32le(&mut h, 0); // Characteristics
    let header_size = 8 + h.len() as u32;
    u32le(out, data.len() as u32);
    u32le(out, header_size);
    out.extend_from_slice(&h);
    out.extend_from_slice(data);
    pad4(out);
}

/// A VS_VERSIONINFO node: wLength, wValueLength, wType, key, padding, value, padding, children.
fn node(key: &str, w_type: u16, value_len: u16, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let mut b = Vec::new();
    u16le(&mut b, 0); // wLength, patched below
    u16le(&mut b, value_len);
    u16le(&mut b, w_type);
    wstr(&mut b, key);
    pad4(&mut b);
    b.extend_from_slice(value);
    pad4(&mut b);
    for c in children {
        b.extend_from_slice(c);
        pad4(&mut b);
    }
    let len = b.len() as u16;
    b[0..2].copy_from_slice(&len.to_le_bytes());
    b
}

fn string_pair(key: &str, val: &str) -> Vec<u8> {
    let mut v = Vec::new();
    wstr(&mut v, val);
    // wValueLength counts UTF-16 units including the terminator
    node(key, 1, (v.len() / 2) as u16, &v, &[])
}

fn version_block(i: &Info) -> Vec<u8> {
    let [a, b, c, d] = parse_version(i.version);
    let mut f = Vec::new();
    u32le(&mut f, 0xFEEF04BD);
    u32le(&mut f, 0x0001_0000);
    u32le(&mut f, (u32::from(a) << 16) | u32::from(b)); // FileVersionMS
    u32le(&mut f, (u32::from(c) << 16) | u32::from(d)); // FileVersionLS
    u32le(&mut f, (u32::from(a) << 16) | u32::from(b)); // ProductVersionMS
    u32le(&mut f, (u32::from(c) << 16) | u32::from(d)); // ProductVersionLS
    u32le(&mut f, 0x3F); // FileFlagsMask
    u32le(&mut f, 0); // FileFlags
    u32le(&mut f, 0x0004_0004); // VOS_NT_WINDOWS32
    u32le(&mut f, 1); // VFT_APP
    u32le(&mut f, 0); // FileSubtype
    u32le(&mut f, 0); // FileDateMS
    u32le(&mut f, 0); // FileDateLS
    let strings = [
        ("CompanyName", i.company),
        ("FileDescription", i.description),
        ("FileVersion", i.version),
        ("InternalName", i.product),
        ("LegalCopyright", i.copyright),
        ("OriginalFilename", i.original_filename),
        ("ProductName", i.product),
        ("ProductVersion", i.version),
    ];
    let pairs: Vec<Vec<u8>> = strings.iter().map(|(k, v)| string_pair(k, v)).collect();
    let table = node("040904B0", 1, 0, &[], &pairs); // en-US, Unicode
    let sfi = node("StringFileInfo", 1, 0, &[], &[table]);
    let mut tr = Vec::new();
    u32le(&mut tr, 0x04B0_0409);
    let var = node("Translation", 0, 4, &tr, &[]);
    let vfi = node("VarFileInfo", 1, 0, &[], &[var]);
    node("VS_VERSION_INFO", 0, f.len() as u16, &f, &[sfi, vfi])
}

pub fn manifest() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#
}

/// Splits an .ico into (width, height, colors, planes, bitcount, image bytes); Err on a malformed file.
struct IcoImage {
    /// width, height, colour count as stored in the directory entry
    whc: [u8; 3],
    /// planes, bit count
    pb: [u16; 2],
    data: Vec<u8>,
}

fn parse_ico(ico: &[u8]) -> Result<Vec<IcoImage>, String> {
    let rd16 = |o: usize| -> Result<u16, String> {
        ico.get(o..o + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .ok_or("ico: truncated".to_string())
    };
    let rd32 = |o: usize| -> Result<u32, String> {
        ico.get(o..o + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .ok_or("ico: truncated".to_string())
    };
    if rd16(0)? != 0 || rd16(2)? != 1 {
        return Err("ico: bad header".into());
    }
    let n = rd16(4)? as usize;
    let mut out = Vec::new();
    for k in 0..n {
        let e = 6 + 16 * k;
        let size = rd32(e + 8)? as usize;
        let off = rd32(e + 12)? as usize;
        let data = ico
            .get(off..off.checked_add(size).ok_or("ico: overflow")?)
            .ok_or("ico: image out of range")?;
        out.push(IcoImage {
            whc: [ico[e], ico[e + 1], ico[e + 2]],
            pb: [rd16(e + 4)?, rd16(e + 6)?],
            data: data.to_vec(),
        });
    }
    if out.is_empty() {
        return Err("ico: no images".into());
    }
    Ok(out)
}

/// The complete `.res` file.
pub fn build_res(i: &Info) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    // mandatory empty first entry (32 bytes)
    for w in [0u32, 32, 0x0000_FFFF, 0x0000_FFFF, 0, 0, 0, 0] {
        u32le(&mut out, w);
    }
    if let Some(ico) = i.icon {
        let imgs = parse_ico(ico)?;
        let mut grp = Vec::new();
        u16le(&mut grp, 0);
        u16le(&mut grp, 1);
        u16le(&mut grp, imgs.len() as u16);
        for (k, img) in imgs.iter().enumerate() {
            let (wh_c, pb, data) = (&img.whc, &img.pb, &img.data);
            let id = (k + 1) as u16;
            grp.extend_from_slice(&[wh_c[0], wh_c[1], wh_c[2], 0]);
            u16le(&mut grp, pb[0]);
            u16le(&mut grp, pb[1]);
            u32le(&mut grp, data.len() as u32);
            u16le(&mut grp, id);
            entry(&mut out, Id::Num(3), Id::Num(id), 0x1030, data);
        }
        entry(&mut out, Id::Num(14), Id::Num(1), 0x1030, &grp);
    }
    entry(&mut out, Id::Num(16), Id::Num(1), 0x0030, &version_block(i));
    entry(
        &mut out,
        Id::Num(24),
        Id::Num(1),
        0x0030,
        manifest().as_bytes(),
    );
    Ok(out)
}

/// Used by the build scripts: emits the link argument when (and only when) the target is Windows/MSVC.
/// `manifest_dir` is the crate directory; the icon is `<workspace>/packaging/icon.ico`, the version `<workspace>/VERSION`.
#[allow(dead_code)]
pub fn emit_for_cargo(bin_name: &str, description: &str) {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let root = std::path::PathBuf::from(env("CARGO_MANIFEST_DIR")).join("..");
    let version_file = root.join("VERSION");
    let icon_file = root.join("packaging").join("icon.ico");
    println!("cargo:rerun-if-changed={}", version_file.display());
    println!("cargo:rerun-if-changed={}", icon_file.display());
    println!("cargo:rerun-if-changed=build.rs");
    let version = std::fs::read_to_string(&version_file)
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| env("CARGO_PKG_VERSION"));
    // the CLI prints this (`polytabletop --version`), so the binary and the release tag cannot disagree
    println!("cargo:rustc-env=PT_VERSION={version}");
    if env("CARGO_CFG_TARGET_OS") != "windows" || env("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let icon = std::fs::read(&icon_file).ok();
    let res = build_res(&Info {
        product: "PolyTabletop",
        description,
        version: &version,
        company: "PolyTabletop contributors",
        copyright: "MIT OR Apache-2.0",
        original_filename: &format!("{bin_name}.exe"),
        icon: icon.as_deref(),
    })
    .expect("windows resources");
    let path = std::path::PathBuf::from(env("OUT_DIR")).join("polytabletop.res");
    std::fs::write(&path, res).expect("write .res");
    println!("cargo:rustc-link-arg-bins={}", path.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rd32(b: &[u8], o: usize) -> u32 {
        u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
    }

    #[test]
    fn version_parsing() {
        assert_eq!(parse_version("1.1.0"), [1, 1, 0, 0]);
        assert_eq!(parse_version("2.10.3-rc1"), [2, 10, 3, 0]);
        assert_eq!(parse_version("1.2.3.4"), [1, 2, 3, 4]);
        assert_eq!(parse_version(""), [0, 0, 0, 0]);
        assert_eq!(parse_version("x.y"), [0, 0, 0, 0]);
        assert_eq!(parse_version("99999.1"), [0, 0, 0, 0]); // does not fit a WORD: no wrap-around
    }

    fn walk(res: &[u8]) -> Vec<(u32, u32, u32)> {
        // (type ordinal, name ordinal, data size); asserts alignment of every entry
        let mut o = 0;
        let mut v = Vec::new();
        while o < res.len() {
            assert_eq!(o % 4, 0, "entry not DWORD aligned");
            let (ds, hs) = (rd32(res, o) as usize, rd32(res, o + 4) as usize);
            assert_eq!(hs % 4, 0);
            assert_eq!(rd32(res, o + 8) & 0xFFFF, 0xFFFF, "type must be an ordinal");
            let ty = rd32(res, o + 8) >> 16;
            let name = rd32(res, o + 12) >> 16;
            v.push((ty, name, ds as u32));
            o += hs + ds;
            o = (o + 3) & !3;
        }
        assert_eq!(o, res.len(), "entries do not tile the file");
        v
    }

    fn info(icon: Option<&[u8]>) -> Info<'_> {
        Info {
            product: "P",
            description: "D",
            version: "1.1.0",
            company: "C",
            copyright: "(c)",
            original_filename: "p.exe",
            icon,
        }
    }

    #[test]
    fn res_structure_with_real_icon() {
        let ico = include_bytes!("../../packaging/icon.ico");
        let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert!(n >= 5, "icon.ico should carry several sizes");
        let res = build_res(&info(Some(ico))).unwrap();
        let e = walk(&res);
        assert_eq!(e[0], (0, 0, 0), "empty first entry");
        assert_eq!(e.iter().filter(|x| x.0 == 3).count(), n);
        assert_eq!(e.iter().filter(|x| x.0 == 14).count(), 1);
        assert_eq!(e.iter().filter(|x| x.0 == 16).count(), 1);
        assert_eq!(e.iter().filter(|x| x.0 == 24).count(), 1);
        // GRPICONDIR size = 6 + 14 per image
        assert_eq!(e.iter().find(|x| x.0 == 14).unwrap().2 as usize, 6 + 14 * n);
    }

    #[test]
    fn version_block_is_consistent() {
        let res = build_res(&info(None)).unwrap();
        let e = walk(&res);
        assert!(e.iter().all(|x| x.0 != 3 && x.0 != 14), "no icon requested");
        let vi_pos = {
            let mut o = 0;
            let mut found = None;
            while o < res.len() {
                let (ds, hs) = (rd32(&res, o) as usize, rd32(&res, o + 4) as usize);
                if rd32(&res, o + 8) >> 16 == 16 {
                    found = Some((o + hs, ds));
                }
                o = (o + hs + ds + 3) & !3;
            }
            found.unwrap()
        };
        let (p, ds) = vi_pos;
        let wlen = u16::from_le_bytes([res[p], res[p + 1]]) as usize;
        assert_eq!(wlen, ds, "VS_VERSIONINFO wLength == resource size");
        // fixed info: after "VS_VERSION_INFO\0" (16 UTF-16 units) the 6-byte head, aligned to 4
        let fixed = (6 + 32 + 3) & !3;
        assert_eq!(rd32(&res, p + fixed), 0xFEEF04BD);
        assert_eq!(rd32(&res, p + fixed + 8), 0x0001_0001); // FileVersionMS 1.1
        let text: String = res[p..p + wlen]
            .chunks_exact(2)
            .map(|c| char::from_u32(u32::from(u16::from_le_bytes([c[0], c[1]]))).unwrap_or('?'))
            .collect();
        for k in [
            "CompanyName",
            "FileDescription",
            "ProductVersion",
            "OriginalFilename",
            "040904B0",
            "Translation",
        ] {
            assert!(text.contains(k), "{k} missing");
        }
    }

    #[test]
    fn malformed_icons_are_errors_not_panics() {
        for bad in [
            &[][..],
            &[0, 0, 1, 0][..],
            &[0, 0, 2, 0, 1, 0][..],
            &[
                0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0, 255, 255, 255, 127, 22, 0, 0, 0,
            ][..],
            &[0, 0, 1, 0, 0, 0][..],
        ] {
            assert!(build_res(&info(Some(bad))).is_err());
        }
    }

    #[test]
    fn manifest_is_wellformed_enough() {
        let m = manifest();
        assert!(m.starts_with("<?xml") && m.trim_end().ends_with("</assembly>"));
        assert_eq!(m.matches('<').count(), m.matches('>').count());
    }
}
