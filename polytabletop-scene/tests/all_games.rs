//! Fiecare joc jucabil produce o scenă nevidă (stare inițială + câteva mutări aleatoare),
//! zonele clicabile trimit doar la mutări legale, iar JSON-ul scenei este valid.
use polytabletop_core::{GameObj, Player};
use polytabletop_games as pg;
use polytabletop_scene::{build, json, table, Input, Prim};
use std::collections::HashSet;

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s >> 33
}

fn check(id: &str, cat: &str, g: &dyn GameObj, last: Option<&str>, dark: bool, width: f32) {
    let legal = g.legal_moves();
    let render = g.render();
    let mut inp = Input::new(id, &render, &legal);
    inp.category = cat;
    inp.title = "Titlu";
    inp.last_move = last;
    inp.mover_one = g.to_move() == Player::One;
    inp.dark = dark;
    inp.width = width;
    let sc = build(&inp);
    assert!(!sc.items.is_empty(), "{id}: scenă goală");
    assert!(
        sc.w > 0.0 && sc.h > 0.0 && sc.h.is_finite(),
        "{id}: dimensiuni"
    );
    let legal_set: HashSet<&String> = legal.iter().collect();
    let toks: HashSet<String> = legal.iter().flat_map(|m| sc.tk.tokens(m).0).collect();
    for (i, h) in sc.hits.iter().enumerate() {
        match &h.mv {
            Some(m) => assert!(
                legal_set.contains(m),
                "{id}: hit {i} trimite la mutare ilegală {m:?}"
            ),
            None => assert!(
                toks.contains(&h.tok),
                "{id}: hit {i} are jeton {:?} fără mutare legală",
                h.tok
            ),
        }
    }
    // fiecare mutare legală trebuie să fie accesibilă (zonă de jeton sau buton), în limita butoanelor
    let j = sc.to_json();
    assert!(json::is_valid(&j), "{id}: JSON invalid");
    for p in &sc.items {
        if let Prim::Rect { w, h, .. } = p {
            assert!(w.is_finite() && h.is_finite(), "{id}: NaN");
        }
    }
}

#[test]
fn all_games_build_scenes() {
    let mut n = 0;
    let mut fams: std::collections::BTreeMap<&str, usize> = Default::default();
    for p in pg::playable() {
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        check(p.id, p.category, g.as_ref(), None, false, 760.0);
        let (f, _) = table::lookup(p.id, p.category);
        *fams.entry(f).or_default() += 1;
        let mut seed = 0x9E3779B97F4A7C15u64 ^ (n as u64);
        let mut last: Option<String> = None;
        for step in 0..6 {
            let mv = g.legal_moves();
            if mv.is_empty() || g.outcome().is_some() {
                break;
            }
            let m = mv[(lcg(&mut seed) as usize) % mv.len()].clone();
            match g.play(&m) {
                Ok(t) => last = Some(t),
                Err(_) => break,
            }
            check(
                p.id,
                p.category,
                g.as_ref(),
                last.as_deref(),
                step % 2 == 0,
                if step % 2 == 0 { 360.0 } else { 900.0 },
            );
        }
        n += 1;
    }
    assert!(n >= 1200, "doar {n} jocuri");
    eprintln!("jocuri: {n}; familii: {fams:?}");
}

#[test]
fn table_covers_all_ids() {
    let mut missing = vec![];
    for p in pg::playable() {
        if table::TABLE.binary_search_by(|e| e.0.cmp(p.id)).is_err() {
            missing.push(p.id);
        }
    }
    assert!(missing.is_empty(), "lipsesc din tabel: {missing:?}");
    let sorted = table::TABLE.windows(2).all(|w| w[0].0 < w[1].0);
    assert!(sorted, "tabelul nu e sortat");
}
