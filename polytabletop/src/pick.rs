//! `polytabletop starter` and `polytabletop pick`: help choosing a game.
//!
//! * `starter` prints a fixed list of ten games to begin with (simple rules, short, traditional
//!   or abstract games with public rules).
//! * `pick [--category NAME] [--length short|medium|long]` lists playable games filtered by
//!   category and by *measured* length. Length is not a hand-written label: it is the median
//!   number of plies of five seeded random playouts (cap [`CAP`]). It is a rough guide to how
//!   long a game takes, not a promise: strong play is usually shorter than random play.
//!
//! The program's games are all for one person against the computer, or two people (hot seat or
//! network), so there is no "number of players" filter.

use polytabletop_core::i18n;
use polytabletop_core::rng::Rng;
use polytabletop_games::{find, playable, Playable};

/// Ten games to start with, in teaching order.
pub const STARTER: [&str; 10] = [
    "tictactoe",
    "nim",
    "connect4",
    "draughts",
    "reversi",
    "kalah",
    "morris",
    "puncte",
    "hex",
    "gomoku",
];

/// Playout length cap, in plies. Games that reach it count as `long`.
pub const CAP: usize = 400;

/// Length class of a game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Length {
    /// Median random playout of at most 30 plies.
    Short,
    /// 31 to 120 plies.
    Medium,
    /// More than 120 plies (or the cap was reached).
    Long,
}

impl Length {
    fn of(plies: usize) -> Length {
        match plies {
            0..=30 => Length::Short,
            31..=120 => Length::Medium,
            _ => Length::Long,
        }
    }
    fn parse(s: &str) -> Option<Length> {
        match s {
            "short" => Some(Length::Short),
            "medium" => Some(Length::Medium),
            "long" => Some(Length::Long),
            _ => None,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Length::Short => "short",
            Length::Medium => "medium",
            Length::Long => "long",
        }
    }
}

/// Median plies of five seeded random playouts of `p` (seed derived from the id, so the result
/// is reproducible).
pub fn measure(p: &Playable) -> usize {
    let mut results = Vec::with_capacity(5);
    for k in 0..5u64 {
        Rng::set_global_seed(Some(1000 + k));
        let mut g = (p.make)();
        let mut rng = Rng::new(7 + k);
        let mut plies = 0;
        while g.outcome().is_none() && plies < CAP {
            let moves = g.legal_moves();
            if moves.is_empty() {
                break;
            }
            let m = moves[rng.below(moves.len())].clone();
            if g.play(&m).is_err() {
                break;
            }
            plies += 1;
        }
        results.push(plies);
    }
    Rng::set_global_seed(None);
    results.sort_unstable();
    results[2]
}

fn title_of(p: &Playable) -> String {
    polytabletop_games::i18n::title(p.id, i18n::lang())
        .unwrap_or(p.title)
        .to_string()
}

/// `polytabletop starter`
pub fn cmd_starter() {
    for (i, id) in STARTER.iter().enumerate() {
        if let Some(p) = find(id) {
            let rules = polytabletop_games::i18n::rules(p.id, i18n::lang()).unwrap_or(p.rules);
            println!(
                "{:>2}. {:<10} {}\n    {}\n",
                i + 1,
                p.id,
                title_of(&p),
                rules
            );
        }
    }
    println!("polytabletop play ID");
}

/// `polytabletop pick [--category NAME] [--length short|medium|long]`
pub fn cmd_pick(args: &[String]) -> i32 {
    let get = |f: &str| args.windows(2).find(|w| w[0] == f).map(|w| w[1].clone());
    let cat = get("--category").map(|c| c.to_lowercase());
    let len = match get("--length") {
        None => None,
        Some(s) => match Length::parse(&s) {
            Some(l) => Some(l),
            None => {
                eprintln!("--length: short, medium or long");
                return 2;
            }
        },
    };
    let mut n = 0;
    for p in playable() {
        if let Some(c) = &cat {
            if p.category.to_lowercase() != *c {
                continue;
            }
        }
        let plies = measure(&p);
        let l = Length::of(plies);
        if len.is_some_and(|w| w != l) {
            continue;
        }
        println!(
            "{:<22} {:<14} {:<7} ~{:>3} plies  {}",
            p.id,
            p.category,
            l.name(),
            plies,
            title_of(&p)
        );
        n += 1;
    }
    eprintln!("{n}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_games_exist_and_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for id in STARTER {
            assert!(find(id).is_some(), "{id} is not playable");
            assert!(seen.insert(id), "{id} repeated");
        }
    }

    #[test]
    fn length_classes() {
        assert_eq!(Length::of(9), Length::Short);
        assert_eq!(Length::of(30), Length::Short);
        assert_eq!(Length::of(31), Length::Medium);
        assert_eq!(Length::of(121), Length::Long);
    }

    #[test]
    fn measure_is_reproducible_and_sensible() {
        let ttt = find("tictactoe").unwrap();
        let a = measure(&ttt);
        assert_eq!(a, measure(&ttt));
        assert!(
            (5..=9).contains(&a),
            "tic-tac-toe lasts 5 to 9 plies, got {a}"
        );
        // Every starter game finishes or hits the cap, never panics.
        for id in STARTER {
            let p = find(id).unwrap();
            assert!(measure(&p) <= CAP);
        }
    }
}
