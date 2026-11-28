//! Familiile tcg / mini / strategy: scenă dedicată, zone clicabile utile și clickuri valide.
use polytabletop_core::Player;
use polytabletop_games as pg;
use polytabletop_scene::compose::Click;
use polytabletop_scene::{build, layout_mini, layout_tcg, table, Input};

fn play_n(g: &mut dyn polytabletop_core::GameObj, n: usize, seed: &mut u64) {
    for _ in 0..n {
        let mv = g.legal_moves();
        if mv.is_empty() || g.outcome().is_some() {
            break;
        }
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let m = mv[((*seed >> 33) as usize) % mv.len()].clone();
        if g.play(&m).is_err() {
            break;
        }
    }
}

#[test]
fn tcg_and_mini_are_dedicated() {
    let mut seed = 5u64;
    for p in pg::playable() {
        let (f, _) = table::lookup(p.id, p.category);
        if f != "tcg" && f != "mini" {
            continue;
        }
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        for step in [0usize, 6, 14] {
            play_n(g.as_mut(), step.min(6), &mut seed);
            let r = g.render();
            if f == "tcg" {
                let m = layout_tcg::parse(&r);
                assert!(
                    m.sides[0].present && m.sides[1].present,
                    "{}: tcg nerecunoscut",
                    p.id
                );
            } else {
                assert!(layout_mini::has_map(&r), "{}: mini fără hartă", p.id);
            }
        }
    }
}

#[test]
fn clicks_on_hits_are_never_dead() {
    let mut seed = 11u64;
    let mut checked = 0;
    for p in pg::playable() {
        let (f, _) = table::lookup(p.id, p.category);
        if !matches!(f, "tcg" | "mini") {
            continue;
        }
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        play_n(g.as_mut(), 4, &mut seed);
        let legal = g.legal_moves();
        let render = g.render();
        let mut inp = Input::new(p.id, &render, &legal);
        inp.category = p.category;
        inp.title = p.title;
        inp.mover_one = g.to_move() == Player::One;
        let sc = build(&inp);
        for i in 0..sc.hits.len() {
            let c = sc.click(&[], i);
            assert!(
                c != Click::Reset,
                "{}: zona {} ({:?}) nu duce nicăieri",
                p.id,
                i,
                sc.hits[i].tok
            );
            checked += 1;
        }
    }
    assert!(checked > 100, "prea puține zone verificate: {checked}");
}

#[test]
fn tcg_hand_cards_are_clickable() {
    let mut found = 0;
    for id in [
        "altarul_sutelor",
        "caravane_nisip",
        "arena_aliatilor",
        "duel_fulger",
        "cavalerii_stelelor",
    ] {
        let p = pg::find(id).unwrap();
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let legal = g.legal_moves();
        let render = g.render();
        let mut inp = Input::new(p.id, &render, &legal);
        inp.category = p.category;
        inp.title = p.title;
        inp.mover_one = g.to_move() == Player::One;
        let sc = build(&inp);
        if legal
            .iter()
            .any(|m| m.starts_with("sursa") || m.starts_with("joc"))
            && inp.mover_one
        {
            assert!(
                sc.hits.iter().any(|h| h.tok.starts_with('h')),
                "{id}: cărțile din mână nu sunt clicabile"
            );
            found += 1;
        }
    }
    assert!(found >= 1, "nicio stare de test cu cărți jucabile");
}
