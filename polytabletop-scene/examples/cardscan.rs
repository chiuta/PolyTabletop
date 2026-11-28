//! Dev: acoperirea jetoanelor de carte per joc și pachet: `cardscan fr|it|es|frj id...`
use polytabletop_core::Player;
use polytabletop_games as pg;
use polytabletop_scene::cards::{self, Deck, Role, Spec, SpecKind};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (deck, jokers) = match a[1].as_str() {
        "it" => (Deck::Italian, false),
        "es" => (Deck::Spanish, false),
        "frj" => (Deck::French, true),
        _ => (Deck::French, false),
    };
    let spec = Spec {
        kind: SpecKind::Cards(deck),
        jokers,
    };
    for id in &a[2..] {
        let Some(p) = pg::find(id) else {
            println!("{id}: ?");
            continue;
        };
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let mut seed = 777u64;
        let (
            mut states,
            mut hand_rows,
            mut hid,
            mut tab,
            mut mv_tok,
            mut mv_all,
            mut mv_in_hand,
            mut mv_in_any,
        ) = (0, 0, 0, 0, 0, 0, 0, 0);
        for _ in 0..14 {
            let legal = g.legal_moves();
            if legal.is_empty() || g.outcome().is_some() {
                break;
            }
            let rows = cards::rows(spec, &g.render());
            states += 1;
            let mut hand_t = std::collections::HashSet::new();
            let mut any_t = std::collections::HashSet::new();
            for r in &rows {
                match r.role {
                    Role::Hand => hand_rows += 1,
                    Role::Hidden => hid += 1,
                    _ => tab += 1,
                }
                for s in &r.slots {
                    if let cards::Slot::Card(c) = s {
                        any_t.insert(c.token());
                        if r.role == Role::Hand {
                            hand_t.insert(c.token());
                        }
                    }
                }
            }
            for m in &legal {
                mv_all += 1;
                if let Some(parts) = cards::parse_move(m, spec) {
                    let toks: Vec<String> = parts
                        .iter()
                        .filter_map(|p| {
                            if let cards::Part::Card(c) = p {
                                Some(c.token())
                            } else {
                                None
                            }
                        })
                        .collect();
                    if toks.is_empty() {
                        continue;
                    }
                    mv_tok += 1;
                    if toks.iter().all(|t| hand_t.contains(t)) {
                        mv_in_hand += 1;
                    }
                    if toks.iter().all(|t| any_t.contains(t)) {
                        mv_in_any += 1;
                    }
                }
            }
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let m = legal[(seed >> 33) as usize % legal.len()].clone();
            if g.play(&m).is_err() {
                break;
            }
        }
        println!("{id:18} st={states:2} hand={hand_rows:2} hid={hid:2} tab={tab:2} | moves {mv_all:4} tok {mv_tok:4} inhand {mv_in_hand:4} inany {mv_in_any:4}");
    }
}
