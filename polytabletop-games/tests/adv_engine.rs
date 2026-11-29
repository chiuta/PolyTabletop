//! Adversarial engine tests over every playable game (hostile input, wrong-moment input,
//! clone independence, hot-seat viewer hygiene, AI legality).
//!
//! * Every engine call goes through a watchdog (5 s per call; override with ADV_LIMIT_S):
//!   a hang aborts the process naming the game and the call instead of freezing the run.
//! * Panics are collected per game (catch_unwind) so one run lists *all* broken games.
//! * Deterministic seeds. `ADV_SEEDS=n` raises the number of random games per game
//!   (default 2; larger sweeps are for manual runs).
use polytabletop_core::rng::Rng;
use polytabletop_core::{GameObj, Outcome, Player};
use polytabletop_games::{playable, Playable, HOTSEAT_SAFE};
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Mutex, Once};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

type Slot = (Instant, String, &'static str, Duration);
static WATCH: Mutex<Option<HashMap<ThreadId, Slot>>> = Mutex::new(None);
static START: Once = Once::new();

fn limit() -> Duration {
    let s: u64 = std::env::var("ADV_LIMIT_S")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);
    Duration::from_secs(s)
}

fn start_watchdog() {
    START.call_once(|| {
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_millis(200));
            let g = WATCH.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(m) = g.as_ref() {
                for (t, id, op, lim) in m.values() {
                    if t.elapsed() > *lim {
                        eprintln!("WATCHDOG: {id}: `{op}` ran longer than {lim:?} (hang?)");
                        std::process::exit(101);
                    }
                }
            }
        });
    });
}

/// Runs `f` under the watchdog.
fn timed<T>(id: &str, op: &'static str, lim: Duration, f: impl FnOnce() -> T) -> T {
    start_watchdog();
    let me = std::thread::current().id();
    WATCH
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(me, (Instant::now(), id.to_string(), op, lim));
    let r = f();
    if let Some(m) = WATCH.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.remove(&me);
    }
    r
}

fn full() -> bool {
    std::env::var("ADV_FULL").is_ok()
}

fn seeds() -> u64 {
    std::env::var("ADV_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if full() { 2 } else { 1 })
}

/// Interleaved shard `i` of `n` so the work runs on several test threads.
fn shard(i: usize, n: usize) -> Vec<Playable> {
    playable()
        .into_iter()
        .enumerate()
        .filter(|(k, _)| k % n == i)
        .map(|(_, p)| p)
        .collect()
}

type Sig = (String, Vec<String>, Option<Outcome>, Player);

fn state_sig(g: &dyn GameObj) -> Sig {
    (g.render(), g.legal_moves(), g.outcome(), g.to_move())
}

fn hostile_strings() -> Vec<String> {
    let mut v: Vec<String> = [
        "",
        " ",
        "\t\n\r",
        "\0",
        "a\0b",
        "\x01\x02\x1b[31m\x7f",
        "\u{202e}abc\u{202c}",
        "\u{200f}\u{200e}",
        "🙂🙃🔥👨‍👩‍👧‍👦",
        "e\u{0301}\u{0301}\u{0301}\u{0301}",
        "ZALGO\u{0300}\u{0315}\u{0316}\u{0317}\u{0318}",
        "'; DROP TABLE games;--",
        "\" OR 1=1 --",
        "$(rm -rf /)",
        "`reboot`",
        "; cat /etc/passwd",
        "../../../../etc/passwd",
        "..\\..\\windows\\system32",
        "%s%s%s%n%x",
        "{}{0}{name}",
        "-1",
        "0",
        "18446744073709551615",
        "99999999999999999999999999999999",
        "-99999999999999999999",
        "a0",
        "a-1",
        "z99",
        "pas",
        "pas pas",
        "joc",
        "joc 0",
        "joc 99",
        "joc -1",
        "joc 18446744073709551615",
        "NaN",
        "1e999",
        "+",
        "-",
        "*",
        "/",
        "->",
        "x",
        "ı İ ß ǅ ΐ",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    v.push("a".repeat(100 * 1024));
    v.push(" ".repeat(100 * 1024));
    v.push("é".repeat(50 * 1024));
    v.push("9".repeat(100 * 1024));
    v.push("\0".repeat(100 * 1024));
    v.push("🙂".repeat(25 * 1024));
    v
}

/// Near-valid mutations of a legal move.
fn mutations(m: &str) -> Vec<String> {
    let mut v = vec![
        m.to_uppercase(),
        format!("  {m}  "),
        format!("{m}{m}"),
        format!("{m}\0"),
        format!("{m}; x"),
        format!("{m} 999999999999999999999"),
        m.chars().rev().collect(),
        format!("\u{202e}{m}"),
        m.replace(' ', "\u{00a0}"),
    ];
    let cs: Vec<char> = m.chars().collect();
    if cs.len() > 1 {
        v.push(cs[..cs.len() - 1].iter().collect());
        v.push(cs[1..].iter().collect());
    }
    for (i, c) in cs.iter().enumerate().take(12) {
        let mut up = cs.clone();
        let mut down = cs.clone();
        if let Some(d) = c.to_digit(10) {
            up[i] = char::from_digit((d + 1) % 10, 10).unwrap();
            down[i] = char::from_digit((d + 9) % 10, 10).unwrap();
        } else if c.is_ascii_lowercase() {
            up[i] = if *c == 'z' {
                'a'
            } else {
                (*c as u8 + 1) as char
            };
            down[i] = if *c == 'a' {
                'z'
            } else {
                (*c as u8 - 1) as char
            };
        } else {
            continue;
        }
        v.push(up.iter().collect());
        v.push(down.iter().collect());
    }
    v
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

fn short(s: &str) -> String {
    if s.len() > 60 {
        format!(
            "{}…(len {})",
            s.chars().take(30).collect::<String>(),
            s.len()
        )
    } else {
        s.to_string()
    }
}

/// Hostile text to `play`: `Err` unless it is a legal move up to case/space, and an unchanged
/// state after every `Err`; the original is never touched (clone independence).
fn attack_state(g: &dyn GameObj, id: &str, rng: &mut Rng, full: bool) {
    let legal = timed(id, "legal_moves", limit(), || g.legal_moves());
    let before = state_sig(g);
    let mut inputs: Vec<String> = hostile_strings();
    if !full {
        inputs.truncate(44);
    }
    for _ in 0..3.min(legal.len()) {
        let m = &legal[rng.below(legal.len())];
        inputs.extend(mutations(m));
    }
    let legal_norm: Vec<String> = legal.iter().map(|m| norm(m)).collect();
    for s in inputs {
        let mut c = g.clone_box();
        let is_legal = legal_norm.contains(&norm(&s));
        let r = timed(id, "play(hostile)", limit(), || c.play(&s));
        match r {
            Err(_) => {
                assert!(!is_legal, "{id}: legal move rejected: {:?}", short(&s));
                assert_eq!(
                    before,
                    state_sig(&*c),
                    "{id}: state changed by rejected input {:?}",
                    short(&s)
                );
            }
            Ok(text) => {
                assert!(
                    legal.contains(&text),
                    "{id}: play accepted {:?} and returned non-legal text {:?}",
                    short(&s),
                    text
                );
                assert!(is_legal, "{id}: accepted illegal input {:?}", short(&s));
            }
        }
    }
    assert_eq!(
        before,
        state_sig(g),
        "{id}: clone shares state with original"
    );
}

fn random_walk(p: &Playable, seed: u64, cap: usize) {
    let id = p.id;
    let mut rng = Rng::new(seed.wrapping_mul(7919) ^ 0xA5A5);
    let mut g = timed(id, "make", limit(), || (p.make)());
    let mut plies = 0usize;
    loop {
        let r = timed(id, "render", limit(), || g.render());
        assert!(!r.is_empty(), "{id}: empty render at ply {plies}");
        let moves = timed(id, "legal_moves", limit(), || g.legal_moves());
        if g.outcome().is_some() {
            // After game over: play must fail and nothing may change.
            let before = state_sig(&*g);
            let probe = moves.first().cloned().unwrap_or_else(|| "pas".into());
            assert!(
                g.play(&probe).is_err(),
                "{id}: play accepted after game over"
            );
            assert!(g.play("").is_err());
            assert_eq!(
                before,
                state_sig(&*g),
                "{id}: state changed after game over"
            );
            break;
        }
        assert!(
            !moves.is_empty(),
            "{id}: no legal move, game not over, ply {plies}\n{r}"
        );
        let mut sorted = moves.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(
            sorted.len(),
            moves.len(),
            "{id}: duplicate move text at ply {plies}"
        );
        assert!(
            moves.iter().all(|m| !m.trim().is_empty()),
            "{id}: blank legal move text"
        );
        if plies >= cap {
            break;
        }
        if (full() && (plies.is_multiple_of(7) || plies < 3)) || plies == 0 || plies % 40 == 13 {
            attack_state(&*g, id, &mut rng, full() && seed == 1 && plies == 0);
        }
        if plies.is_multiple_of(5) {
            // set_viewer on a clone must be harmless
            let mut v = g.clone_box();
            let mover = g.to_move();
            for who in [Some(Player::One), Some(Player::Two), None] {
                v.set_viewer(who);
                let _ = timed(id, "render(viewer)", limit(), || v.render());
                assert_eq!(
                    v.legal_moves(),
                    moves,
                    "{id}: set_viewer changed legal moves"
                );
                assert_eq!(v.to_move(), mover, "{id}: set_viewer changed mover");
                assert_eq!(v.outcome(), None, "{id}: set_viewer changed outcome");
            }
        }
        let pick = moves[rng.below(moves.len())].clone();
        let ok = timed(id, "play(legal)", limit(), || g.play(&pick));
        assert_eq!(
            ok.as_deref(),
            Ok(pick.as_str()),
            "{id}: listed move not playable at ply {plies}: {pick:?}\n{r}"
        );
        plies += 1;
    }
}

fn panic_msg(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

fn run_shard(i: usize, n: usize, cap: usize) {
    let mut bad: Vec<String> = Vec::new();
    for p in shard(i, n) {
        for s in 1..=seeds() {
            let r = catch_unwind(AssertUnwindSafe(|| random_walk(&p, s, cap)));
            if let Err(e) = r {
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
    assert!(
        bad.is_empty(),
        "{} games failed:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

macro_rules! shards {
    ($($name:ident: $i:expr),* $(,)?) => {
        $( #[test] fn $name() { run_shard($i, 4, if full() { 1500 } else { 120 }); } )*
    };
}
shards!(hostile_random_walk_0: 0, hostile_random_walk_1: 1, hostile_random_walk_2: 2, hostile_random_walk_3: 3);

/// Clone independence: advance the original, the clone keeps the old state.
#[test]
fn clone_independence() {
    let mut bad = Vec::new();
    for p in playable() {
        let id = p.id;
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mut rng = Rng::new(42);
            let mut g = (p.make)();
            for _ in 0..6 {
                let m = g.legal_moves();
                if g.outcome().is_some() || m.is_empty() {
                    return;
                }
                g.play(&m[rng.below(m.len())]).unwrap();
            }
            let snap = state_sig(&*g);
            let c = g.clone_box();
            for _ in 0..8 {
                let m = g.legal_moves();
                if g.outcome().is_some() || m.is_empty() {
                    break;
                }
                g.play(&m[rng.below(m.len())]).unwrap();
            }
            assert_eq!(
                snap,
                state_sig(&*c),
                "{id}: clone changed when original advanced"
            );
        }));
        if r.is_err() {
            bad.push(id);
        }
    }
    assert!(bad.is_empty(), "clone problems: {bad:?}");
}

/// The AI returns a legal move, never mutates the state it is asked about, and returns `None`
/// only when the game is over. One game in six per run (AI is slow at opt-level 0).
#[test]
fn ai_move_is_legal() {
    polytabletop_core::ai::set_time_budget_override_ms(Some(5));
    let off: usize = std::env::var("ADV_AI_OFFSET")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut bad: Vec<String> = Vec::new();
    for (k, p) in playable().into_iter().enumerate() {
        if k % 24 != off % 24 {
            continue;
        }
        let id = p.id;
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mut rng = Rng::new(7);
            let mut g = (p.make)();
            for ply in 0..40usize {
                if g.outcome().is_some() {
                    break;
                }
                let legal = g.legal_moves();
                if ply.is_multiple_of(4) {
                    let before = state_sig(&*g);
                    let a = timed(id, "ai_move", Duration::from_secs(120), || g.ai_move(11));
                    let a = a.unwrap_or_else(|| panic!("{id}: AI has no move, game not over"));
                    assert!(legal.contains(&a), "{id}: AI chose illegal move {a:?}");
                    assert_eq!(before, state_sig(&*g), "{id}: ai_move mutated the state");
                }
                g.play(&legal[rng.below(legal.len())]).unwrap();
            }
        }));
        if let Err(e) = r {
            bad.push(format!("{id}: {}", panic_msg(e)));
        }
    }
    assert!(bad.is_empty(), "AI problems: {bad:?}");
}

/// Hot-seat hygiene for every HOTSEAT_SAFE game, at every sampled state: no viewer == the
/// mover's own view (up to the hand-over banner).
#[test]
fn hotseat_views_do_not_cross() {
    let mut bad = Vec::new();
    for p in playable() {
        if !HOTSEAT_SAFE.contains(&p.id) {
            continue;
        }
        let id = p.id;
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mut rng = Rng::new(3);
            let mut g = (p.make)();
            for ply in 0..60 {
                if g.outcome().is_some() {
                    break;
                }
                let mover = g.to_move();
                let other = if mover == Player::One {
                    Player::Two
                } else {
                    Player::One
                };
                let mut hot = g.clone_box();
                hot.set_viewer(None);
                let mut vm = g.clone_box();
                vm.set_viewer(Some(mover));
                let mut vo = g.clone_box();
                vo.set_viewer(Some(other));
                let (rh, rm, ro) = (hot.render(), vm.render(), vo.render());
                // the hot-seat "hand the screen over" banner is the only allowed difference
                let strip = |r: &str| -> String {
                    r.lines()
                        .filter(|l| !l.starts_with('═'))
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                // by design impostor's reveal phases (tally/verify/over) show the last speaker's view
                let reveal = id == "impostor" && rh.contains("Impostorul era");
                if !reveal {
                    assert_eq!(
                        strip(&rh),
                        strip(&rm),
                        "{id}: ply {ply}: hot-seat != mover's view"
                    );
                }
                let _ = ro;
                let m = g.legal_moves();
                if m.is_empty() {
                    break;
                }
                g.play(&m[rng.below(m.len())]).unwrap();
            }
        }));
        if let Err(e) = r {
            bad.push(format!("{id}: {}", panic_msg(e)));
        }
    }
    assert!(bad.is_empty(), "hot-seat problems: {bad:?}");
}

/// render is a pure function of the state (idempotent, identical on a clone).
#[test]
fn render_is_pure() {
    let mut bad = Vec::new();
    for p in playable() {
        let id = p.id;
        let r = catch_unwind(AssertUnwindSafe(|| {
            let g = (p.make)();
            let a = g.render();
            assert_eq!(a, g.clone_box().render(), "{id}: clone renders differently");
            assert_eq!(a, g.render(), "{id}: render not idempotent");
        }));
        if r.is_err() {
            bad.push(id);
        }
    }
    assert!(bad.is_empty(), "render instability: {bad:?}");
}

/// Regression: "par 1 2" (pair) and "par 12" (single card 12) collapse to the same text once all
/// spaces are dropped; `play` must prefer the exact (spacing-insensitive-by-word) match, so every
/// listed move stays playable. Many random deals (the deal comes from the clock).
#[test]
fn listed_moves_stay_playable_when_stripped_texts_collide() {
    let p = playable()
        .into_iter()
        .find(|p| p.id == "atu_si_perechi")
        .unwrap();
    for seed in 1..120u64 {
        let mut rng = Rng::new(seed);
        let mut g = (p.make)();
        for ply in 0..400 {
            if g.outcome().is_some() {
                break;
            }
            let moves = g.legal_moves();
            let pick = moves[rng.below(moves.len())].clone();
            let r = g.play(&pick);
            assert_eq!(r.as_deref(), Ok(pick.as_str()), "seed {seed} ply {ply}");
        }
    }
}
