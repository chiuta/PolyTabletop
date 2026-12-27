//! `polytabletop-rpg` — interactive tabletop-RPG toolkit.
//!
//!   polytabletop-rpg                 interactive prompt
//!   polytabletop-rpg roll 4d6kh3     run a single command and exit
//!   polytabletop-rpg check-update    ask GitHub for a newer release (only when typed)

use polytabletop_core::i18n::Lang;
use polytabletop_core::update;
use polytabletop_rpg::cli::Session;
use std::io::{self, BufRead, Write};

/// `check-update`: says who is contacted, asks GitHub, reports. `false` if there was no answer.
fn check_update() -> bool {
    let current = env!("PT_VERSION");
    println!("{}", update::notice(Lang::Ro));
    let outcome = update::check(current);
    println!("{}", update::report(&outcome, current, Lang::Ro));
    outcome.answered()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [a] if a == "--version" || a == "-V") {
        println!("polytabletop-rpg {}", env!("PT_VERSION"));
        return;
    }
    if matches!(args.as_slice(), [a] if a == "check-update") {
        std::process::exit(i32::from(!check_update()));
    }
    let mut s = Session::new_from_clock();
    if !args.is_empty() {
        match s.exec(&args.join(" ")) {
            Ok(o) => print!("{}", o.text),
            Err(e) => {
                eprintln!("eroare: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    println!("PolyTabletop-RPG — trusă generică pentru jocuri de rol. Scrie `help`, `q` iese.");
    let stdin = io::stdin();
    loop {
        print!("rpg> ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if line.trim() == "check-update" {
            check_update();
            continue;
        }
        match s.exec(&line) {
            Ok(o) => {
                print!("{}", o.text);
                if o.quit {
                    break;
                }
            }
            Err(e) => println!("eroare: {e}"),
        }
    }
}
