//! `covc <familie> <mutări>...` — listează jocurile unei familii a căror scenă cade pe varianta generică.
use polytabletop_core::Player;
use polytabletop_games as pg;
use polytabletop_scene::{layout_mini, layout_tcg, table};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let fam = a[1].as_str();
    let steps: Vec<usize> = a[2..].iter().map(|x| x.parse().unwrap()).collect();
    let mut bad = vec![];
    let mut n = 0;
    for p in pg::playable() {
        let (f, _) = table::lookup(p.id, p.category);
        if f != fam {
            continue;
        }
        n += 1;
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let mut seed = 99u64;
        let mut done = 0;
        for &s in &steps {
            while done < s {
                let mv = g.legal_moves();
                if mv.is_empty() || g.outcome().is_some() {
                    break;
                }
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let m = mv[(seed >> 33) as usize % mv.len()].clone();
                let _ = g.play(&m);
                done += 1;
            }
            let r = g.render();
            let ok = match fam {
                "tcg" => {
                    let m = layout_tcg::parse(&r);
                    m.sides[0].present && m.sides[1].present
                }
                "mini" => layout_mini::has_map(&r),
                _ => true,
            };
            if !ok {
                bad.push(format!("{}@{}", p.id, s));
            }
        }
    }
    println!(
        "{fam}: {n} jocuri, {} fallback: {}",
        bad.len(),
        bad.join(" ")
    );
}
