//! n2: survey of AI time/panics on a fresh start of every playable game (all levels).
//! `cargo test -p polytabletop-games --test n2_ai_survey -- --ignored --nocapture`
//! (env N2_LEVELS=easy,normal,hard,expert; N2_SKIP=<n> games to skip; N2_TAKE=<n>).
use polytabletop_core::ai::{set_level, Level};
use polytabletop_games::playable;
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
#[ignore]
fn survey_fresh_start_ai_times() {
    let levels: Vec<Level> = std::env::var("N2_LEVELS")
        .unwrap_or_else(|_| "normal".into())
        .split(',')
        .filter_map(Level::parse)
        .collect();
    let skip: usize = std::env::var("N2_SKIP")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let take: usize = std::env::var("N2_TAKE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(usize::MAX);
    let id = std::env::var("N2_ID").ok();
    for p in playable()
        .into_iter()
        .filter(|p| id.as_deref().is_none_or(|i| i == p.id))
        .skip(skip)
        .take(take)
    {
        for &lv in &levels {
            set_level(lv);
            let make = p.make;
            let (tx, rx) = mpsc::channel();
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    let r = std::panic::catch_unwind(|| {
                        let g = make();
                        let t = Instant::now();
                        let m = g.ai_move(7);
                        let ok = m
                            .map(|m| g.legal_moves().contains(&m))
                            .unwrap_or(g.outcome().is_some());
                        (t.elapsed(), ok)
                    });
                    let _ = tx.send(r.map_err(|_| ()));
                })
                .unwrap();
            match rx.recv_timeout(Duration::from_secs(40)) {
                Ok(Ok((d, ok))) => {
                    if d.as_millis() > 1500 || !ok {
                        println!("SLOW {} {} {:?} ok={}", p.id, lv.name(), d, ok);
                    }
                }
                Ok(Err(())) => println!("PANIC {} {}", p.id, lv.name()),
                Err(_) => println!("HANG {} {}", p.id, lv.name()),
            }
        }
    }
    println!("SURVEY DONE");
}
