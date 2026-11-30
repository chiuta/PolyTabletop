//! Adversarial tests for the RPG CLI: random / hostile command lines and files
//! must never panic (errors are fine).

use polytabletop_core::rng::Rng;
use polytabletop_rpg::cli::Session;
use polytabletop_rpg::journal::Journal;
use polytabletop_rpg::sheet::Sheet;
use std::panic::{catch_unwind, AssertUnwindSafe};

const WORDS: &[&str] = &[
    "roll",
    "check",
    "sheet",
    "new",
    "show",
    "text",
    "attr",
    "skill",
    "res",
    "adj",
    "item",
    "add",
    "rm",
    "cond",
    "tick",
    "init",
    "start",
    "next",
    "remove",
    "set",
    "reset",
    "table",
    "list",
    "dungeon",
    "bestiary",
    "spawn",
    "note",
    "log",
    "search",
    "md",
    "battle",
    "demo",
    "chargen",
    "gen",
    "spell",
    "ability",
    "encounter",
    "budget",
    "rate",
    "build",
    "loot",
    "hexmap",
    "travel",
    "weather",
    "season",
    "seed",
    "use",
    "presets",
    "x",
    "Orc",
    "0",
    "1",
    "-1",
    "2147483647",
    "-2147483648",
    "4294967295",
    "4294967296",
    "99999999999999999999",
    "d20",
    "4d6kh3",
    "1000d100000",
    "d%",
    "dF",
    "2d10!>=9",
    "8d6s>=5",
    "d0",
    "0d6",
    "-d6",
    "d6!",
    "d6!>0",
    "1d1!",
    "kh",
    "é",
    "ééé",
    "\u{0}",
    "rounds=999999999",
    "rounds=-1",
    "pace=0",
    "pace=-5",
    "edge=2147483647",
    "mod=-2147483648",
    "attrs=,,,",
    "a,b,c",
    "-",
    "|",
    "\\",
    "=",
    "[",
    "]",
    "#",
    "/dev/null",
    "/nonexistent/x",
];

fn rnd_cmd(r: &mut Rng) -> String {
    let n = 1 + r.below(6);
    (0..n)
        .map(|_| WORDS[r.below(WORDS.len())])
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn fuzz_commands_never_panic() {
    let mut r = Rng::new(0xADD1);
    let mut s = Session::new(7);
    let mut bad = Vec::new();
    for i in 0..4000 {
        let c = rnd_cmd(&mut r);
        // a fresh session now and then keeps state shallow; a long one keeps deep state
        if i % 500 == 0 {
            s = Session::new(i as u64);
        }
        if catch_unwind(AssertUnwindSafe(|| {
            let _ = s.exec(&c);
        }))
        .is_err()
        {
            bad.push(c);
        }
    }
    assert!(bad.is_empty(), "panics on: {bad:?}");
}

#[test]
fn hostile_fixed_commands() {
    let cmds = [
        "roll 1000d100000kh999",
        "roll 1000d100000!",
        "roll 99999999999999999999d6",
        "roll d99999999999999999999",
        "roll 1d6+2147483647+2147483647",
        "roll 1000d100000+1000d100000+1000d100000",
        "sheet new X",
        "sheet attr STR 2147483647",
        "sheet attr STR -2147483648",
        "sheet adj HP 2147483647",
        "sheet res HP 2147483647 2147483647",
        "sheet adj HP -2147483648",
        "sheet item add Sword 4294967295",
        "sheet item add Sword 4294967295",
        "sheet cond add Burn 4294967295",
        "sheet tick",
        "check 2147483647 2147483647",
        "check -2147483648 -2147483648 edge=2147483647 mod=-2147483648",
        "init add A 2147483647",
        "init add B -2147483648",
        "init roll A 2147483647",
        "init start",
        "init next",
        "dungeon 99999999 99999999 99999999",
        "dungeon 0 0 0",
        "dungeon -1 -1 -1",
        "hexmap 99999999 99999999",
        "hexmap 0 0",
        "travel 0 0 99999999 99999999",
        "travel -2147483648 -2147483648 2147483647 2147483647",
        "loot 9223372036854775807",
        "loot 99999999999999999999 a b c",
        "loot -5",
        "encounter budget 99999999 99999999",
        "encounter build 2147483647 2147483647 hard max=4294967295",
        "battle demo rounds=4294967295",
        "chargen list",
        "gen spell 99999999",
        "log 18446744073709551615",
        "log -1",
        "note \u{0}\u{1b}[31m",
        "weather ",
        "season zzz",
        "seed 18446744073709551615",
        "seed -1",
    ];
    let mut s = Session::new(1);
    let mut bad = Vec::new();
    for c in cmds {
        eprintln!("cmd: {c}");
        if catch_unwind(AssertUnwindSafe(|| {
            let _ = s.exec(c);
        }))
        .is_err()
        {
            bad.push(c);
        }
    }
    assert!(bad.is_empty(), "panics on: {bad:?}");
}

fn garbage(r: &mut Rng, len: usize) -> String {
    let alphabet: Vec<char> = "abcXYZ019 \t\n\r|=:[]#,.-+\\\u{e9}\u{3b1}\u{1f600}!<>%"
        .chars()
        .collect();
    (0..len)
        .map(|_| alphabet[r.below(alphabet.len())])
        .collect()
}

#[test]
fn fuzz_file_parsers_never_panic() {
    let mut r = Rng::new(0xF11E);
    let mut bad = Vec::new();
    let seeds = [
        "1 | note | hello\n2 | roll | 4d6\n",
        "1 | note | hello\n4294967295 | note | x\n",
        "name: Aria\nattr STR 10\n",
        "table: Loot\n1-3: coin\n4-6: gem\n",
        "[creature.rat]\nhp = 2\nattack = 1\n",
        "[battle]\nrounds = 3\n[unit.a]\ncount = 5\n",
    ];
    for i in 0..3000 {
        let mut t = if i % 2 == 0 {
            {
                let n = r.below(300);
                garbage(&mut r, n)
            }
        } else {
            // mutate a valid seed
            let mut s: Vec<char> = seeds[i % seeds.len()].chars().collect();
            for _ in 0..1 + r.below(6) {
                if s.is_empty() {
                    break;
                }
                let k = r.below(s.len());
                match r.below(3) {
                    0 => {
                        s.remove(k);
                    }
                    1 => s.insert(k, garbage(&mut r, 1).chars().next().unwrap()),
                    _ => s[k] = '9',
                }
            }
            s.into_iter().collect()
        };
        if i % 7 == 0 {
            t = t.repeat(20);
        }
        let tt = t.clone();
        if catch_unwind(AssertUnwindSafe(|| {
            let _ = Journal::from_text(&tt);
            let _ = Sheet::from_text(&tt);
            let _ = polytabletop_rpg::data::Compendium::parse(&tt);
            let _ = polytabletop_rpg::data::Document::parse(&tt);
            let _ = polytabletop_rpg::tables::TableSet::default();
        }))
        .is_err()
        {
            bad.push(t);
        }
    }
    assert!(
        bad.is_empty(),
        "panics on {} inputs, first: {:?}",
        bad.len(),
        bad.first()
    );
}

#[test]
fn journal_seq_overflow_is_safe() {
    let mut j = Journal::from_text("4294967295 | note | x\n").unwrap();
    // must not panic in debug (overflow) nor wrap to a duplicate sequence number
    let s = j.add("note", "again");
    assert!(s >= 1);
    let t = j.to_text();
    let j2 = Journal::from_text(&t);
    assert!(j2.is_ok(), "own output must reload: {t:?}");
}

#[test]
fn files_from_the_cli_are_bounded_and_safe() {
    let d = std::env::temp_dir().join(format!("pt-adv-rpg-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let mut s = Session::new(3);
    // binary / non-UTF-8 files are errors, not panics
    let bin = d.join("bin.dat");
    std::fs::write(&bin, [0xffu8, 0xfe, 0x00, 0x80, b'\n', 0xc3]).unwrap();
    for cmd in [
        "sheet load",
        "table load",
        "bestiary load",
        "log load",
        "gen load",
        "chargen",
        "battle",
    ] {
        let c = format!("{cmd} {}", bin.display());
        let r = catch_unwind(AssertUnwindSafe(|| {
            let _ = s.exec(&c);
        }));
        assert!(r.is_ok(), "{c}");
    }
    // empty file and directory in place of a file
    let empty = d.join("empty");
    std::fs::write(&empty, b"").unwrap();
    for cmd in ["sheet load", "table load", "bestiary load", "log load"] {
        for p in [empty.display().to_string(), d.display().to_string()] {
            let c = format!("{cmd} {p}");
            assert!(catch_unwind(AssertUnwindSafe(|| {
                let _ = s.exec(&c);
            }))
            .is_ok());
        }
    }
    // round trips keep working after hostile loads
    assert!(s.exec("sheet new Aria").is_ok());
    let f = d.join("sheet.txt");
    assert!(s.exec(&format!("sheet save {}", f.display())).is_ok());
    assert!(s.exec(&format!("sheet load {}", f.display())).is_ok());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn oversize_and_endless_files_are_refused() {
    let d = std::env::temp_dir().join(format!("pt-adv-rpg-big-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let big = d.join("big.txt");
    std::fs::File::create(&big)
        .unwrap()
        .set_len(9 << 20)
        .unwrap(); // sparse
    let mut s = Session::new(4);
    let mut paths = vec![big.display().to_string()];
    if std::path::Path::new("/dev/zero").exists() {
        paths.push("/dev/zero".into());
    }
    for p in paths {
        for cmd in ["sheet load", "table load", "bestiary load", "log load"] {
            let r = s.exec(&format!("{cmd} {p}"));
            assert!(r.is_err(), "{cmd} {p} must be refused");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}
