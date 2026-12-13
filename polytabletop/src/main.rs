//! PolyTabletop command-line front-end.
//!
//!   polytabletop list                      games you can play now
//!   polytabletop catalog [--kind KIND]     all target games and their status
//!   polytabletop play ID [--you one|two|both|none] [--seed N]
//!   polytabletop langs                     available interface languages
//!   polytabletop --lang CODE <command>     interface language (en ro fr it es pt de hu)
//!
//! While playing: type a move; `?` lists legal moves, `hint` asks the AI for
//! a suggestion, `q` quits.

mod level;

mod export;
mod record;
mod replay;

mod arena;

use polytabletop_core::i18n::{self, tr, tr_fmt, Lang};
use polytabletop_core::rng::Rng;
use polytabletop_core::{Outcome, Player};
use polytabletop_games::{catalog, find, playable, Kind};
use std::io::{self, Write};

fn usage() {
    println!(
        "{}\n  \
         polytabletop list [WORD...]      (only games whose id, title or category contains every WORD)\n  \
         polytabletop random [WORD...]    (prints the id of a random game, e.g. polytabletop play $(polytabletop random))\n  \
         polytabletop catalog [--kind implemented|traditional|branded|toolkit]\n  \
         polytabletop play ID [--you one|two|both|none] [--seed N] [--level easy|normal|hard|expert]\n  \
         polytabletop arena ID [--games N] [--ms A:B[:C]] [--level easy:hard] [--threads T]\n  \
         polytabletop bench | polytabletop ladder ID\n  \
         polytabletop host ID [--port P] [--seed N] [--side 1|2|random]\n  \
         polytabletop join HOST:PORT\n{}\n",
        tr_fmt("cli.usage_head", &[("app", polytabletop_core::APP_NAME)]),
        tr("cli.usage_tail")
    );
}

/// Extracts the global `--lang CODE` flag (anywhere in the arguments) and sets the language.
fn init_lang(args: &mut Vec<String>) {
    let mut flag = None;
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        match args.get(i + 1) {
            Some(c) => flag = Some(c.clone()),
            None => {
                i18n::set_lang(i18n::detect(None));
                eprintln!(
                    "{}",
                    tr_fmt("cli.lang_missing", &[("list", &i18n::codes_list())])
                );
                std::process::exit(2);
            }
        }
        args.drain(i..i + 2);
    }
    if let Some(c) = &flag {
        let Some(l) = Lang::from_code(c) else {
            i18n::set_lang(i18n::detect(None));
            eprintln!(
                "{}",
                tr_fmt(
                    "cli.unknown_lang",
                    &[("code", c), ("list", &i18n::codes_list())]
                )
            );
            std::process::exit(2);
        };
        i18n::set_lang(l);
    } else {
        i18n::set_lang(i18n::detect(None));
    }
}

/// Restore the default SIGPIPE action so `polytabletop list | head` ends quietly
/// instead of panicking in `println!` (Rust ignores SIGPIPE by default).
#[cfg(unix)]
fn reset_sigpipe() {
    extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
    }
    // SAFETY: plain libc call at startup, before any thread exists; 13 = SIGPIPE, 0 = SIG_DFL.
    unsafe {
        signal(13, 0);
    }
}
#[cfg(not(unix))]
fn reset_sigpipe() {}

fn main() {
    reset_sigpipe();
    // Arguments that are not valid UTF-8 (possible on Unix) are converted lossily
    // instead of panicking inside `std::env::args()`.
    let mut args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    init_lang(&mut args);
    match args.first().map(String::as_str) {
        // version of the release (the VERSION file, see build.rs); also what the release smoke test checks
        Some("--version" | "-V" | "version") => println!("polytabletop {}", env!("PT_VERSION")),
        Some("list") => std::process::exit(cmd_list(&args[1..])),
        Some("random") => std::process::exit(cmd_random(&args[1..])),
        Some("catalog") => cmd_catalog(&args[1..]),
        Some("play") => cmd_play(&args[1..]),
        Some("replay") => replay::cmd_replay(&args[1..]),
        Some("export") => export::cmd_export(&args[1..]),
        Some("import-pgn") => export::cmd_import_pgn(&args[1..]),
        Some(c @ ("arena" | "bench" | "ladder")) => arena::dispatch(c, &args[1..]),
        Some("langs") => cmd_langs(),
        Some("host") => std::process::exit(polytabletop_net::net::cmd_host(&args[1..])),
        Some("join") => std::process::exit(polytabletop_net::net::cmd_join(&args[1..])),
        _ => usage(),
    }
}

fn cmd_langs() {
    println!(
        "{}",
        tr_fmt("cli.langs_header", &[("cur", i18n::lang().code())])
    );
    for l in Lang::ALL {
        println!("  {}  {}", l.code(), l.name_native());
    }
}

fn kind_label(k: Kind) -> &'static str {
    tr(match k {
        Kind::Implemented => "kind.implemented",
        Kind::Traditional => "kind.traditional",
        Kind::Branded => "kind.branded",
        Kind::Toolkit => "kind.toolkit",
    })
}

/// Lower-cases and strips common Latin diacritics so `rominia`/`Română` style queries match.
fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ă' | 'â' | 'á' | 'à' | 'ä' | 'Ă' | 'Â' | 'Á' | 'À' | 'Ä' => 'a',
            'î' | 'í' | 'ì' | 'ï' | 'Î' | 'Í' | 'Ì' | 'Ï' => 'i',
            'ș' | 'ş' | 'š' | 'ś' | 'Ș' | 'Ş' | 'Š' | 'Ś' => 's',
            'ț' | 'ţ' | 'Ț' | 'Ţ' => 't',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            c => c.to_lowercase().next().unwrap_or(c),
        })
        .collect()
}

/// Playable games matching every word (case- and diacritic-insensitive) in id, localised title or category.
fn matching_games(words: &[String]) -> Vec<polytabletop_games::Playable> {
    let l = i18n::lang();
    let words: Vec<String> = words.iter().map(|w| fold(w)).collect();
    playable()
        .into_iter()
        .filter(|p| {
            let title = polytabletop_games::i18n::title(p.id, l).unwrap_or(p.title);
            let hay = fold(&format!("{} {} {} {}", p.id, title, p.title, p.category));
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect()
}

/// `list [WORD...]`: prints the games; exit status 1 (nothing printed) when a filter matches nothing.
fn cmd_list(args: &[String]) -> i32 {
    let l = i18n::lang();
    let found = matching_games(args);
    for p in &found {
        let title = polytabletop_games::i18n::title(p.id, l).unwrap_or(p.title);
        let rules = polytabletop_games::i18n::rules(p.id, l).unwrap_or(p.rules);
        println!("{:<9} {title}\n          {rules}\n", p.id);
    }
    if found.is_empty() && !args.is_empty() {
        1
    } else {
        0
    }
}

/// `random [WORD...]`: prints only the id of one matching game (clock-seeded); exit 1 when none matches.
fn cmd_random(args: &[String]) -> i32 {
    let found = matching_games(args);
    if found.is_empty() {
        return 1;
    }
    let i = (Rng::from_clock().next_u64() % found.len() as u64) as usize;
    println!("{}", found[i].id);
    0
}

fn cmd_catalog(args: &[String]) {
    let want = args
        .windows(2)
        .find(|w| w[0] == "--kind")
        .map(|w| w[1].as_str());
    let kind_of = |s: &str| match s {
        "implemented" => Some(Kind::Implemented),
        "traditional" => Some(Kind::Traditional),
        "branded" => Some(Kind::Branded),
        "toolkit" => Some(Kind::Toolkit),
        _ => None,
    };
    let filter = want.and_then(kind_of);
    let mut counts = [0usize; 4];
    for e in catalog() {
        let i = match e.kind {
            Kind::Implemented => 0,
            Kind::Traditional => 1,
            Kind::Branded => 2,
            Kind::Toolkit => 3,
        };
        counts[i] += 1;
        if filter.is_none() || filter == Some(e.kind) {
            println!(
                "{:<44} {:<12} {:<22} {}",
                e.name,
                e.category,
                e.origin,
                kind_label(e.kind)
            );
        }
    }
    let n = |v: usize| v.to_string();
    println!(
        "{}",
        tr_fmt(
            "cli.catalog_total",
            &[
                ("total", &n(catalog().len())),
                ("impl", &n(counts[0])),
                ("trad", &n(counts[1])),
                ("own", &n(counts[2])),
                ("toolkit", &n(counts[3])),
            ]
        )
    );
}

fn cmd_play(args: &[String]) {
    let Some(id) = args.first() else {
        usage();
        return;
    };
    let Some(p) = find(id) else {
        eprintln!("{}", tr_fmt("cli.unknown_game", &[("id", id)]));
        std::process::exit(2);
    };
    let you = args
        .windows(2)
        .find(|w| w[0] == "--you")
        .map(|w| w[1].as_str())
        .unwrap_or("one");
    if let Err(e) = level::apply(&args[1..]) {
        eprintln!("{e}");
        std::process::exit(2);
    }
    let human = |pl: Player| match you {
        "both" => true,
        "none" => false,
        "two" => pl == Player::Two,
        _ => pl == Player::One,
    };
    // --seed N seeds the whole process (deals, dice, AI) before any game is made.
    let seed = args
        .windows(2)
        .find(|w| w[0] == "--seed")
        .map(|w| w[1].parse::<u64>());
    let flag = |name: &str| args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone());
    let rec_path = flag("--record");
    let seed = if rec_path.is_some() && seed.is_none() {
        Some(Ok(record::fresh_seed()))
    } else {
        seed
    };
    if let Some(Ok(n)) = seed {
        Rng::set_global_seed(Some(n));
    }
    let mut game = (p.make)();
    // Private hands: show the human's own hand (or hand over the screen in hot-seat).
    game.set_viewer(match you {
        "both" => None,
        "two" => Some(Player::Two),
        _ => Some(Player::One),
    });
    let mut hot_seat_leaks = false;
    if matches!(you, "both" | "two") && !polytabletop_games::HOTSEAT_SAFE.contains(&p.id) {
        // Randomised state (hidden hands, stock, dice) and no per-viewer rendering:
        // the screen would show Player 1's private information.
        let a = (p.make)().render();
        let b = (p.make)().render();
        if a != b {
            hot_seat_leaks =
                you == "both" && !matches!(p.category, "Abstract" | "Clasic" | "Zaruri");
            eprintln!("{}", tr("play.hotseat_warn"));
        }
    }
    // AI / hint move choices are seeded too.
    let mut rng = match seed {
        Some(Ok(n)) => {
            println!("(seed {n})");
            Rng::new(n)
        }
        Some(Err(_)) => {
            eprintln!("{}", tr("play.seed_bad"));
            std::process::exit(2);
        }
        None => Rng::from_clock(),
    };
    let mut recorder = rec_path.as_ref().map(|path| {
        let mut r = record::Record::new(p.id, seed_value(&seed), you);
        r.level = flag("--level");
        record::Recorder::new(path, r)
    });
    let stdin = io::stdin();
    let mut stdin = stdin.lock();
    // Bounded lines; invalid UTF-8 is replaced instead of ending the game.
    let mut next_line = move || -> Option<String> {
        match polytabletop_net::proto::read_line_capped(&mut stdin, 4096) {
            Ok(polytabletop_net::proto::Line::Text(t)) => Some(t),
            Ok(polytabletop_net::proto::Line::TooLong | polytabletop_net::proto::Line::BadUtf8) => {
                Some(String::from("\u{0}invalid"))
            }
            _ => None,
        }
    };
    let lg = i18n::lang();
    let title = polytabletop_games::i18n::title(p.id, lg).unwrap_or(p.title);
    let rules = polytabletop_games::i18n::rules(p.id, lg).unwrap_or(p.rules);
    println!("{title} — {rules}\n");

    loop {
        println!("{}", game.render());
        if let Some(o) = game.outcome() {
            match o {
                Outcome::Win(Player::One) => println!("{}", tr("play.win1")),
                Outcome::Win(Player::Two) => println!("{}", tr("play.win2")),
                Outcome::Draw => println!("{}", tr("play.draw")),
            }
            return;
        }
        let who = game.to_move();
        let label = if who == Player::One { "1" } else { "2" };
        if human(who) {
            print!("{}", tr_fmt("play.prompt", &[("n", label)]));
            io::stdout().flush().ok();
            let Some(line) = next_line() else {
                println!();
                return;
            };
            let line = line.trim();
            match line {
                "q" | "quit" => return,
                "?" => println!(
                    "{}",
                    tr_fmt("play.moves", &[("list", &game.legal_moves().join(" "))])
                ),
                "hint" if hot_seat_leaks => {
                    println!("{}", tr("play.hint_unavailable"))
                }
                "hint" => match game.ai_move(rng.next_u64()) {
                    Some(m) => println!("{}", tr_fmt("play.hint", &[("m", &m)])),
                    None => println!("{}", tr("play.no_move")),
                },
                "" => {}
                mv => match game.play(mv) {
                    Ok(t) => {
                        if let Some(r) = recorder.as_mut() {
                            r.push(game.as_ref(), &t);
                        }
                    }
                    Err(e) => println!("{e}"),
                },
            }
        } else {
            match game.ai_move(rng.next_u64()) {
                Some(m) => {
                    if let Ok(t) = game.play(&m) {
                        if let Some(r) = recorder.as_mut() {
                            r.push(game.as_ref(), &t);
                        }
                    }
                    println!("{}\n", tr_fmt("play.ai_plays", &[("n", label), ("m", &m)]));
                }
                None => return,
            }
        }
    }
}

fn seed_value(seed: &Option<Result<u64, std::num::ParseIntError>>) -> u64 {
    match seed {
        Some(Ok(n)) => *n,
        _ => 0,
    }
}
