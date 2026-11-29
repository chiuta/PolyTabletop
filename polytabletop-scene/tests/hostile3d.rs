//! Test advers pentru modulul 3D: numere ostile (NaN, ±inf, 0, negative, 1e30, u32::MAX), viewport
//! degenerat, click în afara canvasului și text de scenă ostil. Nimic nu are voie să dea panică,
//! să atârne sau să emită NaN/Infinity în JSON.
use polytabletop_core::{GameObj, Player};
use polytabletop_games as pg;
use polytabletop_scene::d3::{frame_json, pick, render3, Camera, MAX_OPS};
use polytabletop_scene::{build, json, Input, Scene};

fn scene_of(id: &str, cat: &str, g: &dyn GameObj, width: f32) -> Scene {
    let legal = g.legal_moves();
    let render = g.render();
    let mut inp = Input::new(id, &render, &legal);
    inp.category = cat;
    inp.title = "Titlu";
    inp.mover_one = g.to_move() == Player::One;
    inp.width = width;
    build(&inp)
}

const BAD: [f32; 14] = [
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    0.0,
    -0.0,
    -1.0,
    1.0e-30,
    1.0e9,
    1.0e30,
    -1.0e30,
    f32::MAX,
    f32::MIN,
    4_294_967_295.0,
    100.0,
];

fn hostile_cams() -> Vec<Camera> {
    let d = Camera::default();
    let mut v = Vec::new();
    for &b in &BAD {
        v.push(Camera { yaw: b, ..d });
        v.push(Camera { pitch: b, ..d });
        v.push(Camera { dist: b, ..d });
    }
    v.push(Camera { fov: f32::NAN, ..d });
    v.push(Camera { fov: 0.0, ..d });
    v.push(Camera { fov: 1e9, ..d });
    v.push(Camera {
        pan: (1e30, -1e30),
        ..d
    });
    v.push(Camera {
        pan: (f32::NAN, f32::INFINITY),
        ..d
    });
    v.push(Camera {
        yaw: 1e7,
        pitch: 1e7,
        dist: 1e9,
        fov: -3.0,
        pan: (f32::MAX, f32::MAX),
    });
    v
}

const VPS: [(f32, f32); 10] = [
    (0.0, 0.0),
    (1.0, 1.0),
    (-5.0, -5.0),
    (f32::NAN, f32::NAN),
    (f32::INFINITY, 10.0),
    (10.0, f32::INFINITY),
    (1.0e30, 1.0e30),
    (4_294_967_295.0, 1.0),
    (1.0, 4_294_967_295.0),
    (1000.0, 700.0),
];

fn assert_json_ok(j: &str, what: &str) {
    assert!(json::is_valid(j), "{what}: JSON invalid");
    // în afara șirurilor nu există NaN/inf: validatorul le-ar respinge; verificăm și token-urile numerice
    for bad in ["NaN", "Infinity", ":inf", ",inf", "[inf", "-inf"] {
        assert!(!j.contains(bad), "{what}: conține {bad}");
    }
}

#[test]
fn hostile_cameras_and_viewports_all_games_sample() {
    // toate cele 1200 de jocuri × 20 camere ostile (viewport normal), apoi viewport-uri ostile pe un eșantion
    let mut n = 0usize;
    let cams = hostile_cams();
    for (k, p) in pg::playable().into_iter().enumerate() {
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let sc = scene_of(p.id, p.category, g.as_ref(), 760.0);
        for (ci, cam) in cams.iter().enumerate() {
            // toate camerele ostile pe fiecare al 24-lea joc, iar pe restul câte 1-2 (rotit): viteză la opt-level 0
            if k % 24 != 0 && (ci + k) % 17 != 0 {
                continue;
            }
            let f = render3(&sc, cam, (1000.0, 700.0), 0.5, k % 2 == 1);
            assert!(f.ops.len() <= MAX_OPS);
            let j = frame_json(&f);
            assert_json_ok(&j, &format!("{}/cam{ci}", p.id));
        }
        if k % 97 == 0 {
            for vp in VPS {
                for cam in [Camera::default(), Camera::top_down(), Camera::bottom_up()] {
                    let f = render3(&sc, &cam, vp, 0.0, false);
                    assert!(f.ops.len() <= MAX_OPS);
                    assert_json_ok(&frame_json(&f), &format!("{}/vp{vp:?}", p.id));
                    let _ = pick(&sc, &cam, vp, 5.0, 5.0);
                }
            }
        }
        n += 1;
    }
    assert!(n >= 1200);
}

#[test]
fn hostile_clicks_never_panic() {
    let g = (pg::playable().into_iter().next().unwrap().make)();
    let sc = scene_of("x", "", g.as_ref(), 760.0);
    let coords = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -1.0e9,
        1.0e30,
        -0.0,
        0.0,
        5000.0,
        -5000.0,
    ];
    for cam in hostile_cams().iter().take(12) {
        for vp in VPS {
            for &x in &coords {
                for &y in &coords {
                    if let Some(i) = pick(&sc, cam, vp, x, y) {
                        assert!(i < sc.hits.len());
                    }
                }
            }
        }
    }
}

#[test]
fn hostile_scene_width_is_sane() {
    let g = (pg::playable().into_iter().nth(3).unwrap().make)();
    for w in BAD {
        let sc = scene_of("x", "", g.as_ref(), w);
        assert!(
            sc.w.is_finite() && sc.w > 0.0 && sc.w < 1.0e5,
            "w={w} -> {}",
            sc.w
        );
        assert!(
            sc.h.is_finite() && sc.h > 0.0 && sc.h < 1.0e6,
            "w={w} -> h {}",
            sc.h
        );
        assert_json_ok(&sc.to_json(), &format!("scene width {w}"));
    }
}

#[test]
fn hostile_text_in_scene() {
    // stare cu text ostil: linii foarte lungi, control chars, unicode, multe linii
    let id = pg::playable().into_iter().next().unwrap().id;
    let mut long = String::new();
    for i in 0..3000 {
        long.push_str(&format!(
            "L{i}: \u{0}\u{7}\t\u{202e}שלום\u{200b}😀𝔘 \"q\" \\ {}\n",
            "x".repeat(2000)
        ));
    }
    long.push_str(&"y".repeat(200_000));
    let legal: Vec<String> = (0..100_000).map(|i| format!("m{i}")).collect();
    let mut inp = Input::new(id, &long, &legal);
    inp.title = "T\u{0}\u{1b}[31m\n\"\\ 日本語 \u{1F600}";
    let sc = build(&inp);
    let j = sc.to_json();
    assert!(json::is_valid(&j), "scena ostilă: JSON invalid");
    for cam in [Camera::default(), Camera::top_down()] {
        let f = render3(&sc, &cam, (800.0, 600.0), 0.0, false);
        assert!(f.ops.len() <= MAX_OPS);
        assert!(json::is_valid(&frame_json(&f)));
    }
}

#[test]
fn orbit_robust_against_hostile_input() {
    use std::f32::consts::FRAC_PI_2;
    let mut c = Camera::default();
    for &a in &BAD {
        for &b in &BAD {
            c.orbit(a, b);
            c.zoom(a);
            c.pan_by(a, b);
            c.pan_px(a, b, (760.0, 500.0), (1000.0, 700.0));
            let s = c.sanitized();
            assert!(s.yaw.is_finite() && s.pitch.abs() <= FRAC_PI_2 && s.dist.is_finite());
            assert!(
                c.yaw.is_finite() && c.pitch.is_finite() && c.dist.is_finite(),
                "{a} {b}"
            );
            assert!(c.pan.0.is_finite() && c.pan.1.is_finite());
        }
    }
}

#[test]
fn huge_single_drag_never_ends_under_the_table() {
    // bug real: un singur salt mare de drag arunca camera sub masă
    for dy in [
        -1.0e6f32,
        -5000.0,
        -800.0,
        -300.0,
        f32::MIN,
        f32::NEG_INFINITY,
    ] {
        let mut c = Camera::default();
        c.orbit(0.0, dy);
        assert!(
            c.pitch > 0.0,
            "dy={dy}: pitch={} sub masă după un singur eveniment",
            c.pitch
        );
        let pr = c.proj((760.0, 500.0), (1000.0, 700.0));
        assert!(!pr.below_table(), "dy={dy}: ochiul sub masă");
    }
    // din vedere de sus, un singur eveniment nu trece de orizont
    let mut c = Camera::top_down();
    c.orbit(0.0, -1.0e9);
    assert!(c.pitch > 0.0);
    // dar utilizatorul poate ajunge intenționat sub masă prin drag repetat
    let mut c = Camera::default();
    for _ in 0..200 {
        c.orbit(0.0, -40.0);
    }
    assert!(
        c.pitch < 0.0,
        "drag repetat trebuie să poată merge sub masă"
    );
    // un drag orizontal uriaș nu strică pitch-ul și yaw rămâne în (-pi, pi]
    let mut c = Camera::default();
    c.orbit(1.0e30, 0.0);
    assert!((c.pitch - Camera::default().pitch).abs() < 1e-6);
    assert!(c.yaw.abs() <= std::f32::consts::PI + 1e-4);
}

#[test]
fn default_view_fills_the_viewport() {
    // tabla trebuie să ocupe o parte mare din cadru în vederea implicită (nu mică pe masă)
    let g = (pg::playable().into_iter().nth(10).unwrap().make)();
    let sc = scene_of("x", "", g.as_ref(), 760.0);
    let vp = (1000.0, 700.0);
    let pr = Camera::default().proj((sc.w, sc.h), vp);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y) in [(0.0, 0.0), (sc.w, 0.0), (sc.w, sc.h), (0.0, sc.h)] {
        let p = pr
            .project(polytabletop_scene::d3::mesh::v3(x, y, 0.0))
            .unwrap();
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    let frac = ((x1 - x0) / vp.0).max((y1 - y0) / vp.1);
    assert!(
        frac > 0.8 && x0 >= 0.0 && y0 >= 0.0 && x1 <= vp.0 && y1 <= vp.1,
        "tabla {frac:.2} din cadru: [{x0},{y0},{x1},{y1}]"
    );
}
