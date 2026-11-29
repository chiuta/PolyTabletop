//! Adversarial tests for the `polytabletop` command line: hostile arguments,
//! stdin, transcript files, paths, closed pipes.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_polytabletop"))
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pt-adv-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs with stdin bytes, a wall-clock limit, and returns the output.
fn run(mut c: Command, stdin: &[u8], secs: u64) -> Output {
    c.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut ch = c.spawn().unwrap();
    let mut si = ch.stdin.take().unwrap();
    let data = stdin.to_vec();
    std::thread::spawn(move || {
        let _ = si.write_all(&data);
    });
    let mut so = ch.stdout.take().unwrap();
    let mut se = ch.stderr.take().unwrap();
    let t1 = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = so.read_to_end(&mut v);
        v
    });
    let t2 = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = se.read_to_end(&mut v);
        v
    });
    let t0 = Instant::now();
    let status = loop {
        if let Some(s) = ch.try_wait().unwrap() {
            break s;
        }
        if t0.elapsed() > Duration::from_secs(secs) {
            let _ = ch.kill();
            panic!("process still running after {secs}s");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    Output {
        status,
        stdout: t1.join().unwrap(),
        stderr: t2.join().unwrap(),
    }
}

fn no_panic(o: &Output) {
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(!e.contains("panicked"), "panic: {e}");
    assert_ne!(o.status.code(), Some(101), "{e}");
}

fn args(a: &[&str]) -> Command {
    let mut c = bin();
    c.args(a);
    c
}

#[cfg(unix)]
#[test]
fn invalid_utf8_arguments_do_not_panic() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let bad = OsStr::from_bytes(b"\xff\xfe\xc3");
    for pre in [
        &["list"][..],
        &["play"][..],
        &["replay"][..],
        &["host"][..],
        &["join"][..],
        &["--lang"][..],
    ] {
        let mut c = bin();
        c.args(pre).arg(bad);
        let o = run(c, b"", 20);
        no_panic(&o);
    }
    let mut c = bin();
    c.arg("play").arg(bad).arg("--you").arg(bad);
    no_panic(&run(c, b"q\n", 20));
}

#[test]
fn lang_flag_abuse() {
    for a in [
        vec!["--lang"],
        vec!["--lang", "xx", "list"],
        vec!["--lang", "ro", "--lang", "xx", "list"],
        vec!["--lang", "--lang"],
        vec!["--lang", ""],
        vec!["--lang", "ROMANIAN", "list"],
        vec!["--lang", &"x".repeat(100_000), "list"],
    ] {
        let o = run(args(&a), b"", 20);
        no_panic(&o);
    }
    assert_eq!(
        run(args(&["--lang", "xx", "list"]), b"", 20).status.code(),
        Some(2)
    );
    assert_eq!(run(args(&["--lang"]), b"", 20).status.code(), Some(2));
    assert!(run(args(&["--lang", "ro", "list"]), b"", 30)
        .status
        .success());
}

#[test]
fn argument_fuzz_never_panics() {
    let toks = [
        "list",
        "catalog",
        "play",
        "replay",
        "export",
        "import-pgn",
        "arena",
        "bench",
        "ladder",
        "langs",
        "host",
        "join",
        "chess",
        "connect4",
        "nope",
        "--you",
        "both",
        "two",
        "none",
        "--seed",
        "-1",
        "99999999999999999999",
        "0",
        "--level",
        "zzz",
        "easy",
        "--kind",
        "--games",
        "--ms",
        "0",
        "10:",
        ":",
        "1:2:3",
        "--threads",
        "--port",
        "70000",
        "--timeout",
        "--format",
        "pgn",
        "json",
        "--record",
        "/nonexistent/x",
        "--step",
        "--max-plies",
        "--only",
        "",
    ];
    let mut rng = polytabletop_core::rng::Rng::new(0xC11);
    for i in 0..60 {
        let n = 1 + rng.below(5);
        let mut v: Vec<&str> = (0..n).map(|_| toks[rng.below(toks.len())]).collect();
        // avoid commands that legitimately run for long or open a listening socket
        if v.iter().any(|t| matches!(*t, "host" | "bench" | "ladder")) {
            continue;
        }
        if v[0] == "arena" {
            v.extend(["--games", "1", "--ms", "1"]);
        }
        let mut c = bin();
        c.args(&v);
        let o = run(c, b"q\n", 60);
        let e = String::from_utf8_lossy(&o.stderr);
        assert!(!e.contains("panicked"), "#{i} {v:?}: {e}");
    }
}

#[test]
fn stdin_edge_cases_in_play() {
    // 0-byte stdin
    let o = run(args(&["play", "connect4", "--seed", "1"]), b"", 30);
    no_panic(&o);
    assert!(o.status.success());
    // closes mid-game after one move
    let o = run(args(&["play", "connect4", "--seed", "1"]), b"4\n", 30);
    no_panic(&o);
    // invalid UTF-8 line, then a real quit: the bad line is just an illegal move
    let o = run(
        args(&["play", "connect4", "--seed", "1"]),
        b"\xff\xfe\x80\nq\n",
        30,
    );
    no_panic(&o);
    assert!(o.status.success());
    // 8 MB line without newline then EOF: bounded memory, finishes
    let big = vec![b'9'; 8 << 20];
    let o = run(args(&["play", "connect4", "--seed", "1"]), &big, 60);
    no_panic(&o);
    // NULs and CRLF
    let o = run(
        args(&["play", "connect4", "--seed", "1"]),
        b"\0\0\r\n4\r\nq\r\n",
        30,
    );
    no_panic(&o);
}

#[test]
fn closed_stdout_is_not_a_panic() {
    // `list | head -1`: the reader goes away while the program is still printing.
    let mut ch = bin()
        .arg("list")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut so = ch.stdout.take().unwrap();
    let mut b = [0u8; 16];
    let _ = so.read(&mut b);
    drop(so);
    let mut se = ch.stderr.take().unwrap();
    let st = ch.wait().unwrap();
    let mut e = String::new();
    let _ = se.read_to_string(&mut e);
    assert!(!e.contains("panicked"), "{e}");
    assert_ne!(st.code(), Some(101));
}

fn good_record(dir: &Path) -> PathBuf {
    let f = dir.join("g.rec");
    let o = run(
        args(&[
            "play",
            "connect4",
            "--seed",
            "5",
            "--record",
            f.to_str().unwrap(),
        ]),
        b"4\n4\n4\nq\n",
        30,
    );
    no_panic(&o);
    assert!(f.exists());
    f
}

#[test]
fn replay_and_export_reject_hostile_files() {
    let d = scratch("replay");
    let f = good_record(&d);
    let ok = run(args(&["replay", f.to_str().unwrap()]), b"", 30);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let text = std::fs::read_to_string(&f).unwrap();

    let mut cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", vec![]),
        ("binary", (0..=255u8).cycle().take(5000).collect()),
        ("header_only", b"PolyTabletop-RECORD 1\n".to_vec()),
        (
            "bom",
            [b"\xef\xbb\xbf".as_slice(), text.as_bytes()].concat(),
        ),
        ("crlf", text.replace('\n', "\r\n").into_bytes()),
        ("truncated", text.as_bytes()[..text.len() / 2].to_vec()),
        (
            "huge_moves",
            text.replace("moves: 3", "moves: 18446744073709551615")
                .into_bytes(),
        ),
        (
            "huge_seed",
            text.replace("seed: 5", "seed: 99999999999999999999999")
                .into_bytes(),
        ),
        ("neg_seed", text.replace("seed: 5", "seed: -5").into_bytes()),
        (
            "unknown_game",
            text.replace("game: connect4", "game: ../../etc/passwd")
                .into_bytes(),
        ),
        (
            "nul_game",
            text.replace("game: connect4", "game: conn\0ect4")
                .into_bytes(),
        ),
        (
            "illegal_moves",
            text.replace("---\n", "---\nzzz\n\u{0}\n")
                .replace("moves: 3", "moves: 5")
                .into_bytes(),
        ),
        (
            "bad_result",
            text.replace("result: none", "result: win1").into_bytes(),
        ),
        ("non_utf8_move", [text.as_bytes(), b"\xff\xfe\n"].concat()),
        (
            "you_garbage",
            text.replace("you: one", "you: \u{1F600}\u{1F600}")
                .into_bytes(),
        ),
    ];
    // 300 000 identical (illegal) move lines
    let mut many = text.replace("moves: 3", "moves: 300000").into_bytes();
    for _ in 0..300_000 {
        many.extend_from_slice(b"1\n");
    }
    cases.push(("many_moves", many));
    for (name, bytes) in &cases {
        let p = d.join(format!("{name}.rec"));
        std::fs::write(&p, bytes).unwrap();
        for sub in [
            vec!["replay", p.to_str().unwrap()],
            vec!["export", p.to_str().unwrap(), "--format", "text"],
            vec!["export", p.to_str().unwrap(), "--format", "json"],
            vec!["export", p.to_str().unwrap(), "--format", "pgn"],
            vec!["import-pgn", p.to_str().unwrap()],
        ] {
            let o = run(args(&sub), b"", 60);
            let e = String::from_utf8_lossy(&o.stderr);
            assert!(!e.contains("panicked"), "{name} {sub:?}: {e}");
            assert_ne!(o.status.code(), Some(101), "{name} {sub:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn oversize_special_and_odd_paths_are_refused_not_slurped() {
    let d = scratch("paths");
    // /dev/zero would never end; a >64 MiB sparse file must be refused quickly
    let big = d.join("big.rec");
    let f = std::fs::File::create(&big).unwrap();
    f.set_len(200 << 20).unwrap();
    for p in [
        big.to_str().unwrap(),
        "/dev/zero",
        "/dev/null",
        d.to_str().unwrap(),
        "/nonexistent/file",
        "",
    ] {
        let o = run(args(&["replay", p]), b"", 60);
        no_panic(&o);
        assert_eq!(o.status.code(), Some(2), "{p:?}");
        let o = run(args(&["export", p]), b"", 60);
        no_panic(&o);
        let o = run(args(&["import-pgn", p]), b"", 60);
        no_panic(&o);
    }
    // path traversal in names is just a path: it must resolve like any other, no panic
    let rec = good_record(&d);
    let trav = format!(
        "{}/../{}/g.rec",
        d.display(),
        d.file_name().unwrap().to_str().unwrap()
    );
    assert!(run(args(&["replay", &trav]), b"", 30).status.success());
    // unicode path
    let uni = d.join("ștefan_日本語_🎲.rec");
    std::fs::copy(&rec, &uni).unwrap();
    assert!(run(args(&["replay", uni.to_str().unwrap()]), b"", 30)
        .status
        .success());
    // symlink, symlink loop, dangling symlink
    #[cfg(unix)]
    {
        let ln = d.join("ln.rec");
        std::os::unix::fs::symlink(&rec, &ln).unwrap();
        assert!(run(args(&["replay", ln.to_str().unwrap()]), b"", 30)
            .status
            .success());
        let a = d.join("a");
        let b = d.join("b");
        std::os::unix::fs::symlink(&b, &a).unwrap();
        std::os::unix::fs::symlink(&a, &b).unwrap();
        let o = run(args(&["replay", a.to_str().unwrap()]), b"", 30);
        no_panic(&o);
        assert_eq!(o.status.code(), Some(2));
        let dang = d.join("dang");
        std::os::unix::fs::symlink(d.join("missing"), &dang).unwrap();
        assert_eq!(
            run(args(&["replay", dang.to_str().unwrap()]), b"", 30)
                .status
                .code(),
            Some(2)
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn recording_is_atomic_follows_symlinks_and_survives_bad_targets() {
    let d = scratch("rec");
    // unwritable target: the game still plays, no panic
    let o = run(
        args(&[
            "play",
            "connect4",
            "--seed",
            "2",
            "--record",
            "/nonexistent/dir/x.rec",
        ]),
        b"4\nq\n",
        30,
    );
    no_panic(&o);
    // a directory as the target
    let o = run(
        args(&[
            "play",
            "connect4",
            "--seed",
            "2",
            "--record",
            d.to_str().unwrap(),
        ]),
        b"4\nq\n",
        30,
    );
    no_panic(&o);
    // recording through a symlink keeps the link and writes the target
    #[cfg(unix)]
    {
        let real = d.join("real.rec");
        let link = d.join("link.rec");
        std::fs::write(&real, "old").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let o = run(
            args(&[
                "play",
                "connect4",
                "--seed",
                "2",
                "--record",
                link.to_str().unwrap(),
            ]),
            b"4\nq\n",
            30,
        );
        no_panic(&o);
        assert!(std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        let t = std::fs::read_to_string(&real).unwrap();
        assert!(t.starts_with("PolyTabletop-RECORD 1"), "{t}");
    }
    // no temp files are left behind
    let left: Vec<_> = std::fs::read_dir(&d)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn arena_resource_limits() {
    for a in [
        vec![
            "arena",
            "connect4",
            "--games",
            "2",
            "--threads",
            "100000000",
            "--ms",
            "1",
        ],
        vec!["arena", "connect4", "--games", "0"],
        vec!["arena", "connect4", "--games", "1", "--ms", "0"],
        vec!["arena", "connect4", "--games", "1", "--ms", "1:"],
        vec![
            "arena",
            "connect4",
            "--games",
            "1",
            "--ms",
            "1:2:3:4:5:6:7:8",
            "--max-plies",
            "3",
        ],
        vec!["arena", "connect4", "--games", "1", "--max-plies", "0"],
        vec!["arena", "connect4", "--games", "-1"],
        vec!["arena", "connect4", "--games", "99999999999999999999999"],
        vec!["arena", "--games", "1"],
        vec!["arena", "../../x"],
        vec!["bench", "--only", "nope", "--threads", "100000000"],
        vec!["ladder", "connect4", "--games", "0"],
    ] {
        let o = run(args(&a), b"", 120);
        no_panic(&o);
    }
}

#[test]
fn host_and_join_argument_abuse() {
    for (a, code) in [
        (vec!["host"], 2),
        (vec!["host", "nope"], 2),
        (vec!["host", "connect4", "--port", "70000"], 2),
        (vec!["host", "connect4", "--port", "-1"], 2),
        (vec!["host", "connect4", "--seed", "x"], 2),
        (vec!["host", "connect4", "--side", "3"], 2),
        (vec!["host", "connect4", "--timeout", "abc"], 2),
        (vec!["host", "connect4", "--timeout", "0"], 2),
        (vec!["join"], 2),
    ] {
        let o = run(args(&a), b"", 30);
        no_panic(&o);
        assert_eq!(o.status.code(), Some(code), "{a:?}");
    }
    for a in [
        vec!["join", "not an address"],
        vec!["join", "127.0.0.1:1"],
        vec!["join", "127.0.0.1:99999"],
        vec!["join", "::::"],
        vec!["join", ""],
        vec!["join", "localhost"],
    ] {
        let o = run(args(&a), b"", 60);
        no_panic(&o);
        assert_eq!(o.status.code(), Some(1), "{a:?}");
    }
    // absurd timeout must not overflow; stdin closed => the host leaves at once
    let o = run(
        args(&[
            "host",
            "connect4",
            "--port",
            "0",
            "--timeout",
            "18446744073709551615",
        ]),
        b"",
        30,
    );
    no_panic(&o);
}
