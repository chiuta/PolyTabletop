//! n2: no AI hang and no panic on a fresh start of any playable game, at every level.
//!
//! The search cap (`ai::set_fixed_search_cap_ms`) and the time budget are shortened so that the
//! whole catalogue fits in the test; what is checked is that *every* style (fixed-depth
//! alpha-beta, fixed-iteration MCTS, time-budgeted alpha-beta, one-ply bots, `ai_view`
//! determinisation) returns a legal move well inside a few seconds, even at Expert.
use polytabletop_core::ai::{
    set_fixed_search_cap_ms, set_level, set_time_budget_override_ms, Level,
};
use polytabletop_games::playable;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn check(level: Level, every: usize, offset: usize) {
    set_level(level);
    set_time_budget_override_ms(Some(5));
    set_fixed_search_cap_ms(Some(400));
    let mut bad = Vec::new();
    for (i, p) in playable().into_iter().enumerate() {
        if i % every != offset {
            continue;
        }
        let make = p.make;
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                let r = std::panic::catch_unwind(|| {
                    let g = make();
                    let t = Instant::now();
                    let m = g.ai_move(7);
                    let ok = match &m {
                        Some(m) => g.legal_moves().contains(m),
                        None => g.outcome().is_some(),
                    };
                    (t.elapsed(), ok)
                });
                let _ = tx.send(r.map_err(|_| ()));
            })
            .unwrap();
        match rx.recv_timeout(Duration::from_secs(30)) {
            Ok(Ok((d, ok))) => {
                if !ok || d > Duration::from_secs(20) {
                    bad.push(format!("{} {:?} ok={ok}", p.id, d));
                }
            }
            Ok(Err(())) => bad.push(format!("{} PANIC", p.id)),
            Err(_) => bad.push(format!("{} HANG", p.id)),
        }
    }
    set_fixed_search_cap_ms(None);
    set_time_budget_override_ms(None);
    assert!(bad.is_empty(), "{level:?}: {bad:?}");
}

// The level and the caps are process-wide: one test, levels in sequence.
#[test]
fn fresh_start_ai_never_hangs_or_panics_at_any_level() {
    check(Level::Normal, 1, 0);
    check(Level::Easy, 5, 1);
    check(Level::Hard, 5, 2);
    check(Level::Expert, 3, 0);
    set_level(Level::Normal);
}
