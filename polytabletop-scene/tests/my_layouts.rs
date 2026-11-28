//! Teste pentru layout-urile de cărți / zaruri / cuvinte.
use polytabletop_core::Player;
use polytabletop_games as pg;
use polytabletop_scene::{build, Input, Prim};

fn scene(id: &str, moves: usize, w: f32, dark: bool) -> polytabletop_scene::Scene {
    let p = pg::find(id).unwrap();
    let mut g = (p.make)();
    g.set_viewer(Some(Player::One));
    let mut s = 7u64;
    for _ in 0..moves {
        let mv = g.legal_moves();
        if mv.is_empty() || g.outcome().is_some() {
            break;
        }
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let m = mv[(s >> 33) as usize % mv.len()].clone();
        let _ = g.play(&m);
    }
    let legal = g.legal_moves();
    let r = g.render();
    let mut i = Input::new(id, &r, &legal);
    i.category = p.category;
    i.title = p.title;
    i.width = w;
    i.dark = dark;
    build(&i)
}

#[test]
fn cards_tables_have_hand_hits() {
    for id in [
        "belote",
        "durak",
        "rummy",
        "tarot",
        "tressette",
        "tute",
        "scopa",
    ] {
        for w in [360.0, 900.0] {
            let sc = scene(id, 0, w, w < 500.0);
            if id == "belote" || id == "rummy" {
                assert!(
                    sc.hits.iter().any(|h| !h.tok.is_empty() || h.mv.is_some())
                        || sc.legal.is_empty(),
                    "{id}: fără zone clicabile"
                );
            }
            assert!(
                sc.items
                    .iter()
                    .filter(|p| matches!(p, Prim::Poly { .. }))
                    .count()
                    > 5,
                "{id}: fără artă"
            );
        }
    }
}

#[test]
fn dice_sheet_rows_play_legal_moves() {
    let sc = scene("yatzy", 3, 500.0, false);
    let mv: Vec<_> = sc.hits.iter().filter_map(|h| h.mv.clone()).collect();
    assert!(mv.iter().any(|m| m.starts_with("scor ")));
    assert!(mv.iter().all(|m| sc.legal.contains(m)));
}

#[test]
fn word_games_build() {
    for id in ["litere", "crossword", "conac", "perquackey", "hangman"] {
        let sc = scene(id, 2, 360.0, true);
        assert!(sc.h > 200.0, "{id}");
    }
    let c = scene("conac", 0, 760.0, false);
    assert!(c.hits.len() >= 20);
}
