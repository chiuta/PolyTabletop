//! Scrie scenele (JSON) pentru jocurile cerute: `scenes <width> <dark 0/1> <moves> id1 id2 ...`
use polytabletop_core::Player;
use polytabletop_games as pg;
use polytabletop_scene::{build, Input};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let width: f32 = a[1].parse().unwrap();
    let dark = a[2] == "1";
    let nmoves: usize = a[3].parse().unwrap();
    let mut seed = 12345u64;
    for id in &a[4..] {
        let Some(p) = pg::find(id) else {
            eprintln!("? {id}");
            continue;
        };
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let mut last: Option<String> = None;
        for _ in 0..nmoves {
            let mv = g.legal_moves();
            if mv.is_empty() || g.outcome().is_some() {
                break;
            }
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let m = mv[(seed >> 33) as usize % mv.len()].clone();
            if let Ok(t) = g.play(&m) {
                last = Some(t);
            }
        }
        let legal = g.legal_moves();
        let render = g.render();
        let mut inp = Input::new(id, &render, &legal);
        inp.category = p.category;
        inp.title = p.title;
        inp.mover_one = g.to_move() == Player::One;
        inp.last_move = last.as_deref();
        inp.dark = dark;
        inp.width = width;
        let s = build(&inp);
        println!("{}\t{}", id, s.to_json());
    }
}
