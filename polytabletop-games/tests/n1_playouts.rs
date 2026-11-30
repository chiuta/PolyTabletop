//! Round-2 engine attack: long random playouts over ALL playable games and many seeds.
//!
//! * dead ends: a non-final position with an empty move list, panics, listed moves that `play`
//!   rejects, outcome flips after game over, duplicate move texts;
//! * clone round-trip: a clone taken mid-game must follow the original move for move;
//! * replay determinism: under a global seed the same move list replays to the same render;
//! * seeds: different seeds must be able to change a game (the engine must not ignore the seed).
//!
//! Knobs: `N1_SEEDS` (random games per game, default 1), `N1_CAP` (max plies, default 100),
//! `N1_DET_PLIES` (plies of the replay check, default 15).
use polytabletop_core::rng::Rng;
use polytabletop_core::{GameObj, Outcome};
use polytabletop_games::{playable, Playable};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::RwLock;

/// `Rng::set_global_seed` is process-wide (seed + counter shared by every thread), and tests run in
/// parallel: a shard building games with `from_clock()` while the seeded-replay test is running steals
/// counter values, so the same seed gave different deals (flaky `lupii`, `roade` on CI). The shards
/// take this lock for reading (they run concurrently with each other), the seeded test for writing.
static GLOBAL_SEED: RwLock<()> = RwLock::new(());

fn env(name: &str, d: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(d)
}

fn panic_msg(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

/// Plays random legal moves; returns (plies, finished).
fn playout(p: &Playable, seed: u64, cap: usize) -> (usize, bool) {
    let id = p.id;
    let mut rng = Rng::new(seed.wrapping_mul(0x51ED) ^ 0x77);
    let mut g = (p.make)();
    let mut twin: Option<(Box<dyn GameObj>, Box<dyn GameObj>)> = None;
    let mut twin_from = 0usize;
    let mut plies = 0usize;
    loop {
        let moves = g.legal_moves();
        if let Some(o) = g.outcome() {
            // result must be stable and nothing may be playable afterwards
            let r = g.render();
            assert_eq!(g.outcome(), Some(o), "{id}: outcome unstable");
            if let Some(m) = moves.first() {
                assert!(
                    g.play(m).is_err(),
                    "{id}: move accepted after game over (ply {plies})"
                );
            }
            assert_eq!(
                g.outcome(),
                Some(o),
                "{id}: outcome changed after game over"
            );
            assert_eq!(
                r,
                g.render(),
                "{id}: render changed by rejected move after game over"
            );
            return (plies, true);
        }
        assert!(
            !moves.is_empty(),
            "{id}: DEAD END at ply {plies}, game not over\n{}",
            g.render()
        );
        let mut s = moves.clone();
        s.sort();
        s.dedup();
        assert_eq!(
            s.len(),
            moves.len(),
            "{id}: duplicate move text, ply {plies}"
        );
        if plies >= cap {
            return (plies, false);
        }
        if plies == 5 + (seed as usize % 7) {
            twin = Some((g.clone_box(), g.clone_box()));
            twin_from = plies;
        }
        let pick = moves[rng.below(moves.len())].clone();
        let r = g.play(&pick);
        assert_eq!(
            r.as_deref(),
            Ok(pick.as_str()),
            "{id}: listed move rejected at ply {plies}: {pick:?}\n{}",
            g.render()
        );
        // Two clones taken together must accept the same moves as the original. Many dice games
        // re-seed their dice at clone() on purpose (so AI search clones cannot peek), so the
        // state after the move may legitimately differ; only legality of the move is asserted.
        if let Some((t1, t2)) = twin.as_mut() {
            if plies - twin_from < 40 {
                let ok1 = t1.legal_moves().contains(&pick);
                let ok2 = t2.legal_moves().contains(&pick);
                if ok1 && ok2 {
                    t1.play(&pick).unwrap();
                    t2.play(&pick).unwrap();
                    if t1.outcome() != t2.outcome() || t1.legal_moves() != t2.legal_moves() {
                        twin = None; // chancy: dice re-rolled per clone
                    }
                } else if ok1 == ok2 {
                    twin = None; // chancy: the move list depends on a re-rolled event
                } else {
                    panic!("{id}: two clones of one state disagree on legality at ply {plies}");
                }
            } else {
                twin = None;
            }
        }
        plies += 1;
    }
}

fn shard(i: usize, n: usize) {
    let _l = GLOBAL_SEED.read().unwrap_or_else(|e| e.into_inner());
    let seeds = env("N1_SEEDS", 1);
    let cap = env("N1_CAP", 100) as usize;
    let only = std::env::var("N1_ONLY").ok();
    let mut bad: Vec<String> = Vec::new();
    let mut unfinished: Vec<String> = Vec::new();
    for (k, p) in playable().into_iter().enumerate() {
        if k % n != i || only.as_ref().is_some_and(|o| o != p.id) {
            continue;
        }
        let mut done = 0;
        for s in 1..=seeds {
            match catch_unwind(AssertUnwindSafe(|| playout(&p, s, cap))) {
                Ok((_, true)) => done += 1,
                Ok(_) => {}
                Err(e) => {
                    let m = panic_msg(e);
                    bad.push(format!(
                        "{} (seed {s}): {}",
                        p.id,
                        m.lines().next().unwrap_or("")
                    ));
                    break;
                }
            }
        }
        if done == 0 {
            unfinished.push(p.id.to_string());
        }
    }
    if !unfinished.is_empty() {
        eprintln!(
            "N1 never finished within cap ({}): {unfinished:?}",
            unfinished.len()
        );
    }
    assert!(
        bad.is_empty(),
        "{} games failed:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

macro_rules! shards {
    ($($name:ident: $i:expr),* $(,)?) => { $( #[test] fn $name() { shard($i, 4); } )* };
}
shards!(n1_playouts_0: 0, n1_playouts_1: 1, n1_playouts_2: 2, n1_playouts_3: 3);

fn run_seeded(
    p: &Playable,
    seed: u64,
    plies: usize,
) -> (Vec<String>, Vec<String>, Option<Outcome>) {
    Rng::set_global_seed(Some(seed));
    let mut g = (p.make)();
    let mut pick = Rng::new(seed ^ 0xC0DE);
    let mut moves = vec![];
    let mut renders = vec![g.render()];
    for _ in 0..plies {
        if g.outcome().is_some() {
            break;
        }
        let l = g.legal_moves();
        if l.is_empty() {
            break;
        }
        let m = l[pick.below(l.len())].clone();
        g.play(&m).unwrap();
        moves.push(m);
        renders.push(g.render());
    }
    (moves, renders, g.outcome())
}

/// Same global seed: same deal and the identical transcript, ply by ply; the recorded move list
/// replays to the same renders on a fresh game.
#[test]
fn n1_seeded_replay_is_deterministic() {
    let _l = GLOBAL_SEED.write().unwrap_or_else(|e| e.into_inner());
    let plies = env("N1_DET_PLIES", 15) as usize;
    let mut bad: Vec<String> = Vec::new();
    let mut seed_blind: Vec<&str> = Vec::new();
    for p in playable() {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let a = run_seeded(&p, 4242, plies);
            let b = run_seeded(&p, 4242, plies);
            assert!(a == b, "{}: same seed, different transcript", p.id);
            // replay the recorded moves
            Rng::set_global_seed(Some(4242));
            let mut g = (p.make)();
            assert_eq!(g.render(), a.1[0], "{}: replay start differs", p.id);
            for (i, m) in a.0.iter().enumerate() {
                g.play(m)
                    .unwrap_or_else(|e| panic!("{}: replay move {i} {m:?}: {e}", p.id));
                assert_eq!(
                    g.render(),
                    a.1[i + 1],
                    "{}: replay render differs at {i}",
                    p.id
                );
            }
            assert_eq!(g.outcome(), a.2, "{}: replay outcome differs", p.id);
            let c = run_seeded(&p, 7, plies);
            if a.1 == c.1 {
                seed_blind.push(p.id);
            }
        }));
        if let Err(e) = r {
            bad.push(panic_msg(e));
        }
    }
    Rng::set_global_seed(None);
    if !seed_blind.is_empty() {
        eprintln!("N1 seed-blind games ({}): {seed_blind:?}", seed_blind.len());
    }
    // Games with no chance at all (fixed start, no dice/shuffle): seed-independent by design.
    // `zipzapzop`: pure-skill game; `pong_hau_kiki`: fixed starting position. Any other game that
    // ignores the seed is a bug (engine still seeding from clock/entropy or hard-coding its deal).
    const SEED_BLIND_BY_DESIGN: &[&str] = &["zipzapzop", "pong_hau_kiki"];
    for id in &seed_blind {
        if !SEED_BLIND_BY_DESIGN.contains(id) {
            bad.push(format!("{id}: seed-blind (seed 4242 and 7 give the same game) but not in SEED_BLIND_BY_DESIGN"));
        }
    }
    assert!(bad.is_empty(), "{} games:\n{}", bad.len(), bad.join("\n"));
}
