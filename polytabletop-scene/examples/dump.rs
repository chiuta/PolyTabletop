use polytabletop_games as pg;
fn main() {
    for p in pg::playable() {
        let g = (p.make)();
        println!("=== {} | {} | {}", p.id, p.category, p.title);
        println!("{}", g.render());
        let m = g.legal_moves();
        println!(
            "--- moves({}): {}",
            m.len(),
            m.iter().take(12).cloned().collect::<Vec<_>>().join(" ; ")
        );
    }
}
