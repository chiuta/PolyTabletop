//! `tutorial_snaps [--out DIR] [--force] [--ids-file F] [id...]` — pentru fiecare joc jucabil scrie
//! 4 instantanee SVG deterministe: `DIR/<id>/s0.svg` (start), `s1` (după 2 mutări), `s2` (mijloc,
//! ~10 mutări) și `s3` (târziu / final, max. 60 de mutări). Mutările sunt aleatoare cu sămânță fixă
//! derivată din id; privitorul este Jucătorul 1 (fără secrete străine); ultima mutare e evidențiată,
//! indiciile de mutări legale sunt oprite.
//! Bugetul: fiecare SVG <= 45 KB (se coboară nivelul de simplificare până încape) și un raport
//! cu totalul se scrie pe stderr.
use polytabletop_core::Player;
use polytabletop_games as pg;
use polytabletop_scene::svg::{to_svg, SvgOpts};
use polytabletop_scene::{build, Input};
use std::fs;
use std::path::PathBuf;

const MAX_BYTES: usize = 45 * 1024;
const MAX_PLIES: usize = 60;

fn fnv(s: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn snap(
    id: &str,
    p: &pg::Playable,
    g: &dyn polytabletop_core::GameObj,
    last: Option<&str>,
) -> (String, u8) {
    let render = g.render();
    let legal: Vec<String> = Vec::new();
    let mut inp = Input::new(id, &render, &legal);
    inp.category = p.category;
    inp.title = p.title;
    inp.mover_one = g.to_move() == Player::One;
    inp.last_move = last;
    inp.dark = false;
    inp.width = 560.0;
    let sc = build(&inp);
    let mut best = (String::new(), 0u8);
    for level in 0..=6u8 {
        let s = to_svg(
            &sc,
            &SvgOpts {
                width: 560.0,
                level,
            },
        );
        let ok = s.len() <= MAX_BYTES;
        best = (s, level);
        if ok {
            break;
        }
    }
    best
}

fn main() {
    let mut out = PathBuf::from("docs/jocuri/img");
    let mut force = false;
    let mut ids: Vec<String> = Vec::new();
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        match x.as_str() {
            "--out" => out = PathBuf::from(a.next().unwrap()),
            "--force" => force = true,
            "--ids-file" => {
                let f = fs::read_to_string(a.next().unwrap()).unwrap();
                ids.extend(
                    f.lines()
                        .map(|l| l.trim().to_string())
                        .filter(|l| !l.is_empty()),
                );
            }
            _ => ids.push(x),
        }
    }
    let all = pg::playable();
    if ids.is_empty() {
        ids = all.iter().map(|p| p.id.to_string()).collect();
    }
    let (mut total, mut n, mut maxb, mut over, mut lv_hist) =
        (0usize, 0usize, 0usize, 0usize, [0usize; 7]);
    for id in &ids {
        let Some(p) = all.iter().find(|p| p.id == id) else {
            eprintln!("? {id}");
            continue;
        };
        let dir = out.join(id);
        if !force && (0..4).all(|i| dir.join(format!("s{i}.svg")).exists()) {
            continue;
        }
        eprintln!("> {id}");
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let mut seed = fnv(id) | 1;
        let mut states: Vec<(Box<dyn polytabletop_core::GameObj>, Option<String>)> =
            vec![(g.clone_box(), None)];
        for _ in 0..MAX_PLIES {
            let mv = g.legal_moves();
            if mv.is_empty() || g.outcome().is_some() {
                break;
            }
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let m = mv[(seed >> 33) as usize % mv.len()].clone();
            let Ok(t) = g.play(&m) else { break };
            g.set_viewer(Some(Player::One));
            states.push((g.clone_box(), Some(t)));
        }
        let t = states.len() - 1;
        let k1 = 2.min(t);
        let k2 = if t >= 12 { 10 } else { (t / 2).max(k1) };
        let idx = [0, k1, k2, t];
        let _ = fs::create_dir_all(&dir);
        for (si, &k) in idx.iter().enumerate() {
            let (gs, lm) = &states[k];
            let (svg, level) = snap(id, p, gs.as_ref(), lm.as_deref());
            if svg.len() > MAX_BYTES {
                over += 1;
                eprintln!("!! {id} s{si}: {} B (nivel {level})", svg.len());
            }
            total += svg.len();
            n += 1;
            maxb = maxb.max(svg.len());
            lv_hist[level as usize] += 1;
            fs::write(dir.join(format!("s{si}.svg")), svg).unwrap();
        }
    }
    eprintln!(
        "gata: {n} fisiere, total {} B ({:.1} MiB), max {} B, peste {} KB: {over}, niveluri {:?}",
        total,
        total as f64 / 1048576.0,
        maxb,
        MAX_BYTES / 1024,
        lv_hist
    );
}
