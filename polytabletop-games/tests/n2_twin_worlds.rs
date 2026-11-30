//! n2: "twin worlds" no-cheating audit for every `HOTSEAT_SAFE` game.
//!
//! Two games dealt from different seeds are played with the same public moves. Whenever the
//! mover's own view (`render` with `set_viewer(Some(mover))`) and the legal moves are identical
//! in the two worlds, the mover cannot tell them apart, so the AI must choose the very same move
//! at every level: any difference means the AI read information hidden from its seat (the
//! opponent's cards, a secret code, the stock order, a dice roll still to come...).
use polytabletop_core::ai::{
    set_fixed_search_cap_ms, set_level, set_time_budget_override_ms, Level,
};
use polytabletop_core::rng::Rng;
use polytabletop_core::{GameObj, Player};
use polytabletop_games::{find, playable, HOTSEAT_SAFE};

fn world(make: fn() -> Box<dyn GameObj>, seed: u64) -> Box<dyn GameObj> {
    Rng::set_global_seed(Some(seed));
    let g = make();
    Rng::set_global_seed(None);
    g
}

fn view(g: &dyn GameObj, who: Player) -> String {
    let mut c = g.clone_box();
    c.set_viewer(Some(who));
    c.render()
}

/// Games whose AI chooses a *secret of its own* (a hidden word, cell, code...) from the game's
/// own seeded noise: two worlds legitimately differ there. They are audited by `ai_view_check`
/// tests inside their modules.
const OWN_SECRET: &[&str] = &[
    "crima",
    "mima",
    "comori",
    "ispy",
    "douazeci",
    "hangman",
    "ascunselea",
];

/// Both worlds, played with the same random public moves; returns the (id, detail) of each
/// position where the mover could not tell the worlds apart and the AI chose differently.
fn audit(id: &str, make: fn() -> Box<dyn GameObj>, max_cmp: usize, plies: usize) -> Vec<String> {
    let mut bad = Vec::new();
    for (sa, sb) in [(11u64, 22u64), (33, 44)] {
        // a game that ignores the global seed cannot be compared
        let probe = world(make, sa);
        if view(&*probe, probe.to_move()) != view(&*world(make, sa), probe.to_move()) {
            break;
        }
        // pass 1: does the seed matter at all? pass 2: compare the AI where the views coincide
        for compare in [false, true] {
            let (mut a, mut b) = (world(make, sa), world(make, sb));
            let mut rng = Rng::new(sa ^ sb);
            let mut compared = 0;
            let mut differs = false;
            for ply in 0..plies {
                if a.outcome().is_some() || b.outcome().is_some() {
                    break;
                }
                let mover = a.to_move();
                if b.to_move() != mover {
                    break;
                }
                let (la, lb) = (a.legal_moves(), b.legal_moves());
                if la == lb && view(&*a, mover) == view(&*b, mover) {
                    if compare && compared < max_cmp && !OWN_SECRET.contains(&id) {
                        compared += 1;
                        for lv in [Level::Normal, Level::Hard, Level::Expert] {
                            set_level(lv);
                            let (ma, mb) = (a.ai_move(5), b.ai_move(5));
                            if ma != mb {
                                if std::env::var("N2_DEBUG").is_ok() {
                                    println!(
                                        "--- {id} ply {ply}\n{}\n--- B\n{}",
                                        a.render(),
                                        b.render()
                                    );
                                }
                                bad.push(format!(
                                    "{id} seeds {sa}/{sb} ply {ply} {lv:?}: {ma:?} != {mb:?}"
                                ));
                            }
                        }
                    }
                } else {
                    differs = true;
                }
                let common: Vec<&String> = la.iter().filter(|m| lb.contains(m)).collect();
                if common.is_empty() {
                    break;
                }
                let m = common[rng.below(common.len())].clone();
                if b.play(&m).is_err() {
                    break;
                }
                a.play(&m).unwrap();
            }
            if !compare && !differs {
                break; // the seed never shows: nothing to audit
            }
        }
    }
    bad
}

#[test]
fn ai_choice_is_the_same_in_worlds_the_mover_cannot_tell_apart() {
    set_time_budget_override_ms(Some(5));
    set_fixed_search_cap_ms(Some(300));
    let only = std::env::var("N2_ONLY").ok();
    let all = std::env::var("N2_ALL").is_ok();
    let mut bad: Vec<String> = Vec::new();
    let games: Vec<_> = if all {
        playable()
    } else {
        HOTSEAT_SAFE.iter().filter_map(|id| find(id)).collect()
    };
    for p in games {
        if only.as_deref().is_some_and(|o| o != p.id) {
            continue;
        }
        bad.extend(audit(p.id, p.make, 4, if all { 30 } else { 12 }));
    }
    set_level(Level::Normal);
    set_fixed_search_cap_ms(None);
    set_time_budget_override_ms(None);
    assert!(bad.is_empty(), "{} leaks:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn hotseat_safe_ids_exist() {
    for id in HOTSEAT_SAFE {
        assert!(find(id).is_some(), "{id}");
    }
}
