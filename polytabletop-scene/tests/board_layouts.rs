//! Tablele dedicate ale familiei „board”: fiecare produce primitive proprii, zone clicabile
//! doar pentru mutări legale, iar mutările fără pătrate rămân butoane.
use polytabletop_core::Player;
use polytabletop_games as pg;
use polytabletop_scene::{build, Input, Prim, Scene};
use std::collections::HashSet;

/// Joc → (mutări aleatoare înainte de verificare).
const DEDICATED: &[&str] = &[
    "chess",
    "crazyhouse",
    "sah960",
    "shatranj",
    "chaturanga",
    "sittuyin",
    "makruk",
    "draughts",
    "shashki",
    "damas",
    "dame10",
    "salta",
    "dama",
    "coloane",
    "reversi",
    "go",
    "gomoku",
    "pente",
    "renju",
    "tictactoe",
    "xiangqi",
    "janggi",
    "shogi",
    "dara",
    "amazoane",
    "izolare",
    "linii",
    "strapungere",
    "konane",
    "hasami",
    "fanorona",
    "alquerque",
    "coganh",
    "tigri",
    "surakarta",
    "ludo",
    "pachisi",
    "fia",
    "petitschevaux",
    "puncte",
    "rotire",
    "coridor",
    "drum",
    "tripierd",
    "nim",
    "hnefatafl",
    "brandubh",
    "tablut",
];

fn scene_for(id: &str, moves: usize, dark: bool, width: f32) -> (Scene, Vec<String>) {
    let p = pg::find(id).unwrap_or_else(|| panic!("lipsește {id}"));
    let mut g = (p.make)();
    g.set_viewer(Some(Player::One));
    let mut seed = 0x1234_5678_9abc_def0u64 ^ id.len() as u64;
    let mut last = None;
    for _ in 0..moves {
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
    (build(&inp), legal)
}

#[test]
fn dedicated_boards_have_own_geometry_and_legal_hits() {
    for id in DEDICATED {
        for (moves, dark, width) in [(0, false, 360.0), (5, true, 900.0), (12, false, 520.0)] {
            let (sc, legal) = scene_for(id, moves, dark, width);
            let legal_set: HashSet<&String> = legal.iter().collect();
            let toks: HashSet<String> = legal.iter().flat_map(|m| sc.tk.tokens(m).0).collect();
            assert!(
                sc.w > 0.0 && sc.h < 3000.0 && sc.h.is_finite(),
                "{id}: dimensiuni {}x{}",
                sc.w,
                sc.h
            );
            let polys = sc.items.len();
            assert!(polys >= 25, "{id}: prea puține primitive ({polys})");
            for h in &sc.hits {
                match &h.mv {
                    Some(m) => assert!(legal_set.contains(m), "{id}: hit spre mutare ilegală {m}"),
                    None => assert!(
                        toks.contains(&h.tok),
                        "{id}: jeton fără mutare legală {}",
                        h.tok
                    ),
                }
            }
            // zonele nu ies din scenă
            for h in &sc.hits {
                if let polytabletop_scene::Shape::Rect(x, y, w, hh) = h.shape {
                    assert!(
                        x >= -1.0 && y >= -1.0 && x + w <= sc.w + 1.0 && y + hh <= sc.h + 1.0,
                        "{id}: hit în afara scenei {:?}",
                        h.shape
                    );
                }
            }
            // jocurile cu mutări pe pătrate au zone clicabile
            if toks.iter().any(|t| !t.is_empty()) && moves == 0 && !matches!(*id, "nim") {
                assert!(!sc.hits.is_empty(), "{id}: nicio zonă clicabilă la început");
            }
        }
    }
}

#[test]
fn chess_has_silhouettes_not_letters() {
    let (sc, _) = scene_for("chess", 0, false, 480.0);
    // piesele sunt poligoane (siluete), nu jetoane cu literă
    let polys = sc
        .items
        .iter()
        .filter(|p| matches!(p, Prim::Poly { .. }))
        .count();
    assert!(polys > 60, "{polys}");
    assert!(!sc.items.iter().any(|p| matches!(
        p,
        Prim::Token {
            shape: polytabletop_scene::TokenShape::Piece,
            ..
        }
    )));
    // 20 de mutări legale la început: fiecare pătrat de plecare e clicabil
    assert!(sc.hits.len() >= 20);
}

#[test]
fn every_square_game_click_roundtrips() {
    // un click pe un pătrat de plecare apoi pe unul de sosire joacă o mutare legală
    for id in ["chess", "draughts", "linii", "hasami", "tigri", "makruk"] {
        let (sc, legal) = scene_for(id, 0, false, 480.0);
        let first = &legal[0];
        let (toks, _) = sc.tk.tokens(first);
        if toks.len() < 2 {
            continue;
        }
        let find = |t: &str| {
            sc.hits
                .iter()
                .position(|h| h.tok == t)
                .unwrap_or_else(|| panic!("{id}: fără zonă pentru {t}"))
        };
        let a = find(&toks[0]);
        let r1 = sc.click(&[], a);
        let sel = match r1 {
            polytabletop_scene::compose::Click::Pending { sel, .. } => sel,
            other => panic!("{id}: {other:?}"),
        };
        let b = find(&toks[1]);
        match sc.click(&sel, b) {
            polytabletop_scene::compose::Click::Play(m) => assert!(legal.contains(&m)),
            polytabletop_scene::compose::Click::Choose(v) => {
                assert!(v.iter().all(|m| legal.contains(m)))
            }
            polytabletop_scene::compose::Click::Pending { .. } => {}
            other => panic!("{id}: {other:?}"),
        }
    }
}

#[test]
fn race_footer_has_no_brackets() {
    let (sc, _) = scene_for("fia", 0, false, 420.0);
    let txt: String = sc
        .items
        .iter()
        .filter_map(|p| {
            if let Prim::Text { s, .. } = p {
                Some(s.clone())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("|");
    assert!(!txt.contains('['), "{txt}");
}

#[test]
fn id_based_boards_draw_and_sudoku_candidates_play_legal_moves() {
    for id in ["sudoku", "battleship", "bao", "hus", "omweso", "toguz"] {
        for (moves, dark, width) in [(0, false, 360.0), (6, true, 900.0)] {
            let (sc, legal) = scene_for(id, moves, dark, width);
            assert!(sc.items.len() >= 40, "{id}: {}", sc.items.len());
            assert!(sc.h < 3000.0, "{id}: înălțime {}", sc.h);
            let legal_set: HashSet<&String> = legal.iter().collect();
            for h in &sc.hits {
                if let Some(m) = &h.mv {
                    assert!(legal_set.contains(m), "{id}: {m}");
                }
            }
        }
    }
    let (sc, _) = scene_for("sudoku", 0, false, 700.0);
    assert!(
        sc.hits.iter().filter(|h| h.mv.is_some()).count() > 20,
        "candidați clicabili"
    );
}
