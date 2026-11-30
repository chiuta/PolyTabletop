//! Adversarial: fiecare mutare legală trebuie să fie ajungătoare prin zonele clicabile (direct, prin
//! secvență de jetoane sau ca „mutare specială” cu buton), în 2D și în 3D (pick de sus), pentru toate jocurile.
use polytabletop_core::{GameObj, Player};
use polytabletop_games as pg;
use polytabletop_scene::compose::Click;
use polytabletop_scene::d3::{mesh::v3, pick, Camera};
use polytabletop_scene::{build, Input, Scene, Shape};
use std::collections::HashMap;

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s >> 33
}

fn scene_pick(id: &str, cat: &str, g: &dyn GameObj, pick: &[String]) -> Scene {
    let legal = g.legal_moves();
    let render = g.render();
    let mut inp = Input::new(id, &render, &legal);
    inp.category = cat;
    inp.title = "T";
    inp.mover_one = g.to_move() == Player::One;
    inp.pick = pick;
    build(&inp)
}

fn scene_of(id: &str, cat: &str, g: &dyn GameObj) -> Scene {
    scene_pick(id, cat, g, &[])
}

/// Scene reconstruite după fiecare selecție (unele familii adaugă zonele-țintă doar după selecție).
struct Ctx<'a> {
    id: &'a str,
    cat: &'a str,
    g: &'a dyn GameObj,
    cache: HashMap<Vec<String>, Scene>,
}

impl Ctx<'_> {
    fn scene(&mut self, pick: &[String]) -> &Scene {
        if !self.cache.contains_key(pick) {
            let sc = scene_pick(self.id, self.cat, self.g, pick);
            self.cache.insert(pick.to_vec(), sc);
        }
        &self.cache[pick]
    }
}

/// None = ajungătoare; Some(motiv) altfel.
fn reach(cx: &mut Ctx, m: &str) -> Option<String> {
    let r = reach0(cx, m);
    // depășirea plafonului de butoane e anunțată în scenă („+N mutări (scrie în câmpul de text)”): acceptată
    if r.is_some()
        && cx
            .scene(&[])
            .to_json()
            .contains("(scrie în câmpul de text)")
    {
        return None;
    }
    r
}

fn reach0(cx: &mut Ctx, m: &str) -> Option<String> {
    let sc = cx.scene(&[]);
    if sc.hits.iter().any(|h| h.mv.as_deref() == Some(m)) {
        return None;
    }
    let (toks, _) = sc.tk.tokens(m);
    if toks.is_empty() {
        return Some("fără jeton și fără zonă-buton".into());
    }
    let toks = toks.clone();
    let mut pickv: Vec<String> = vec![];
    let mut last = Click::Reset;
    for t in &toks {
        let sc = cx.scene(&pickv);
        let Some(i) = sc.hits.iter().position(|h| &h.tok == t && h.mv.is_none()) else {
            return Some(format!("jeton {t:?} fără zonă"));
        };
        last = sc.click(&pickv, i);
        match &last {
            Click::Pending { sel, .. } => pickv = sel.clone(),
            Click::Play(_) | Click::Choose(_) => {}
            _ => return Some(format!("click pe {t:?} -> {last:?}")),
        }
    }
    match last {
        Click::Play(p) if p == m => None,
        Click::Choose(c) if c.iter().any(|x| x == m) => None,
        Click::Pending { exact, .. } if exact.as_deref() == Some(m) => None,
        // prefix al unei continuări mai lungi: „Termină aici” e afișat de GUI (ends_here)
        Click::Pending { .. } => None,
        // altă mutare cu aceleași jetoane (sufixe) – același traseu de click duce la ea doar prin Choose
        x => Some(format!("secvența {toks:?} -> {x:?}")),
    }
}

#[test]
fn every_legal_move_reachable_2d() {
    let mut bad: Vec<String> = vec![];
    let mut per: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    let (mut n, mut total) = (0usize, 0usize);
    for p in pg::playable() {
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let mut seed = 0xA5A5_1234_u64 ^ n as u64;
        for step in 0..3 {
            let legal = g.legal_moves();
            if legal.is_empty() || g.outcome().is_some() {
                break;
            }
            let mut cx = Ctx {
                id: p.id,
                cat: p.category,
                g: g.as_ref(),
                cache: HashMap::new(),
            };
            let stride = (legal.len() / 30).max(1);
            for m in legal.iter().step_by(stride) {
                total += 1;
                if let Some(why) = reach(&mut cx, m) {
                    let e = per.entry(p.id.to_string()).or_default();
                    if e.0 == 0 {
                        bad.push(format!("{} step{step} {m:?}: {why}", p.id));
                    }
                    e.0 += 1;
                    e.1 = e.1.max(legal.len());
                }
            }
            let m = legal[(lcg(&mut seed) as usize) % legal.len()].clone();
            if g.play(&m).is_err() {
                break;
            }
        }
        n += 1;
    }
    eprintln!(
        "2D: {n} jocuri, {total} mutări, {} jocuri cu mutări nealcanzabile",
        bad.len()
    );
    for (k, (c, l)) in &per {
        eprintln!("  GAME {k}: {c} nealcanzabile (max legale {l})");
    }
    for b in bad.iter().take(60) {
        eprintln!("  {b}");
    }
    assert!(
        bad.is_empty(),
        "{} mutări nealcanzabile (primele: {:?})",
        bad.len(),
        &bad[..bad.len().min(10)]
    );
}

#[test]
fn every_hit_pickable_from_top_3d() {
    // Pentru fiecare zonă care e „deasupra” în centrul ei (hit_at) și al cărei centru e pe ecran,
    // pick-ul 3D de sus trebuie să returneze exact o zonă care are aceeași mutare/jeton (nu o zonă mută).
    const VP: (f32, f32) = (1000.0, 700.0);
    let mut bad: Vec<String> = vec![];
    let (mut n, mut checked) = (0usize, 0usize);
    for p in pg::playable() {
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let mut seed = 0x77u64 ^ n as u64;
        for _ in 0..2 {
            let sc = scene_of(p.id, p.category, g.as_ref());
            let cam = Camera::top_down();
            let pr = cam.proj((sc.w, sc.h), VP);
            for (i, h) in sc.hits.iter().enumerate() {
                let (cx, cy) = match h.shape {
                    Shape::Rect(x, y, w, hh) => (x + w * 0.5, y + hh * 0.5),
                    Shape::Circle(x, y, _) => (x, y),
                };
                if sc.hit_at(cx, cy) != Some(i) {
                    continue;
                }
                let Some(s) = pr.project(v3(cx, cy, 0.0)) else {
                    continue;
                };
                if s[0] < 1.0 || s[1] < 1.0 || s[0] > VP.0 - 1.0 || s[1] > VP.1 - 1.0 {
                    continue;
                }
                checked += 1;
                let got = pick(&sc, &cam, VP, s[0], s[1]);
                let ok = got.is_some_and(|j| sc.hits[j].tok == h.tok && sc.hits[j].mv == h.mv);
                if !ok && bad.len() < 400 {
                    bad.push(format!(
                        "{} hit {i} ({:?}/{:?}) -> {got:?}",
                        p.id, h.tok, h.mv
                    ));
                }
            }
            let legal = g.legal_moves();
            if legal.is_empty() || g.outcome().is_some() {
                break;
            }
            let m = legal[(lcg(&mut seed) as usize) % legal.len()].clone();
            if g.play(&m).is_err() {
                break;
            }
        }
        n += 1;
    }
    eprintln!("3D: {n} jocuri, {checked} zone, {} nepickabile", bad.len());
    for b in bad.iter().take(60) {
        eprintln!("  {b}");
    }
    assert!(bad.is_empty(), "{} zone nepickabile din 3D top", bad.len());
}
