//! `midgame <moves> id...` — afișează render() și mutările după N mutări aleatoare.
use polytabletop_core::Player;
use polytabletop_games as pg;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a[1].parse().unwrap();
    let mut seed = 777u64;
    for id in &a[2..] {
        let Some(p) = pg::find(id) else { continue };
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        for _ in 0..n {
            let mv = g.legal_moves();
            if mv.is_empty() || g.outcome().is_some() {
                break;
            }
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let m = mv[(seed >> 33) as usize % mv.len()].clone();
            let _ = g.play(&m);
        }
        println!(
            "=== {id}\n{}\n--- moves: {}",
            g.render(),
            g.legal_moves().join(" ; ")
        );
    }
}
