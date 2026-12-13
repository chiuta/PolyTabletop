use std::process::Command;

fn run(args: &[&str]) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_polytabletop"))
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

#[test]
fn list_filters_by_id_case_insensitively() {
    let (c, all) = run(&["list"]);
    let (c2, one) = run(&["list", "CHESS"]);
    assert_eq!((c, c2), (0, 0));
    assert!(one.contains("chess"));
    assert!(one.len() < all.len());
}

#[test]
fn list_without_match_is_silent_and_fails() {
    let (c, out) = run(&["list", "zzzz-no-such-game"]);
    assert_eq!(c, 1);
    assert!(out.is_empty());
}

#[test]
fn random_prints_one_valid_id() {
    let (c, out) = run(&["random", "chess"]);
    assert_eq!(c, 0);
    let id = out.trim();
    assert!(!id.contains(char::is_whitespace) && polytabletop_games::find(id).is_some());
    assert_eq!(run(&["random", "zzzz-no-such-game"]).0, 1);
}
