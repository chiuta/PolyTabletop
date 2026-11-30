//! The Windows-resource generator used by the build scripts (tools/release/winres.rs), tested on every platform.
#[path = "../../tools/release/winres.rs"]
#[allow(dead_code)]
mod winres;

#[test]
fn version_file_is_semver_like() {
    let v = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../VERSION")).unwrap();
    let v = v.trim();
    let core = v.split(['-', '+']).next().unwrap();
    let parts: Vec<&str> = core.split('.').collect();
    assert_eq!(
        parts.len(),
        3,
        "VERSION must be MAJOR.MINOR.PATCH[-pre]: {v:?}"
    );
    assert!(parts.iter().all(|p| p.parse::<u16>().is_ok()), "{v:?}");
    assert_eq!(
        env!("PT_VERSION"),
        v,
        "binary version must come from the VERSION file"
    );
}
