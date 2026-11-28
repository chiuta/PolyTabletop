//! Dev: `peek <moves> <id>...` afișează randarea și mutările după N mutări aleatoare.
use polytabletop_core::Player;
use polytabletop_games as pg;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a[1].parse().unwrap();
    let mut seed = 99u64;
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
        let mv = g.legal_moves();
        println!(
            "=== {id} | {}\n{}\n--- moves({}): {}",
            p.title,
            g.render(),
            mv.len(),
            mv.iter().take(40).cloned().collect::<Vec<_>>().join(" ; ")
        );
    }
}
