//! Randarea 3D pentru toate jocurile jucabile: coordonate finite, număr de operații plafonat,
//! JSON valid, selecție (pick) coerentă cu zonele 2D, camere extreme (sub masă, de sus, zoom).
use polytabletop_core::{GameObj, Player};
use polytabletop_games as pg;
use polytabletop_scene::d3::{frame_json, mesh::v3, pick, render3, Camera, Frame3, Op3, MAX_OPS};
use polytabletop_scene::{build, json, Input, Scene, Shape};

const VP: (f32, f32) = (1000.0, 700.0);

fn scene_of(id: &str, cat: &str, g: &dyn GameObj, dark: bool) -> Scene {
    let legal = g.legal_moves();
    let render = g.render();
    let mut inp = Input::new(id, &render, &legal);
    inp.category = cat;
    inp.title = "Titlu";
    inp.mover_one = g.to_move() == Player::One;
    inp.dark = dark;
    inp.width = 760.0;
    build(&inp)
}

fn cams() -> Vec<(&'static str, Camera)> {
    let d = Camera::default();
    vec![
        ("default", d),
        ("top", Camera::top_down()),
        (
            "yaw_extreme",
            Camera {
                yaw: 2.9,
                pitch: 0.3,
                ..d
            },
        ),
        (
            "yaw_neg",
            Camera {
                yaw: -4.0,
                pitch: 0.05,
                ..d
            },
        ),
        ("below", Camera { pitch: -0.8, ..d }),
        ("bottom_up", Camera::bottom_up()),
        ("zoom_min", Camera { dist: 0.06, ..d }),
        ("zoom_max", Camera { dist: 12.0, ..d }),
        (
            "pan",
            Camera {
                pan: (900.0, -700.0),
                ..d
            },
        ),
        (
            "garbage",
            Camera {
                yaw: f32::NAN,
                pitch: 9.0,
                dist: -3.0,
                fov: 0.0,
                pan: (f32::INFINITY, 0.0),
            },
        ),
    ]
}

fn finite(v: f32) -> bool {
    v.is_finite() && v.abs() < 1.0e7
}

fn check_frame(id: &str, cn: &str, f: &Frame3, below: bool) {
    assert!(f.w > 0.0 && f.h > 0.0);
    assert!(!f.ops.is_empty(), "{id}/{cn}: cadru gol");
    assert!(
        f.ops.len() <= MAX_OPS,
        "{id}/{cn}: {} operații",
        f.ops.len()
    );
    for o in &f.ops {
        match o {
            Op3::Poly { pts, .. } | Op3::Shadow { pts, .. } => {
                assert!(pts.len() >= 3, "{id}/{cn}: poligon degenerat");
                assert!(
                    pts.iter().all(|p| finite(p[0]) && finite(p[1])),
                    "{id}/{cn}: coordonate nefinite"
                );
            }
            Op3::Ellipse {
                cx,
                cy,
                rx,
                ry,
                rot,
                ..
            } => {
                assert!(
                    [cx, cy, rx, ry, rot].iter().all(|v| finite(**v)),
                    "{id}/{cn}: elipsă nefinită"
                );
                assert!(*rx >= 0.0 && *ry >= 0.0);
            }
            Op3::Text {
                x,
                y,
                size,
                rot,
                skew,
                ..
            } => {
                assert!(
                    [x, y, size, rot, &skew[0], &skew[1]]
                        .iter()
                        .all(|v| finite(**v)),
                    "{id}/{cn}: text nefinit"
                );
                assert!(*size > 0.0);
            }
        }
    }
    if below {
        assert!(
            !f.ops.iter().any(|o| matches!(o, Op3::Text { .. })),
            "{id}/{cn}: text vizibil prin masă"
        );
    }
}

#[test]
fn all_games_render_3d() {
    let mut n = 0;
    let mut max_ops = 0;
    let (mut picks, mut bad) = (0usize, 0usize);
    for p in pg::playable() {
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let sc = scene_of(p.id, p.category, g.as_ref(), n % 2 == 1);
        for (cn, cam) in cams() {
            let f = render3(&sc, &cam, VP, 1.25, sc.dark);
            check_frame(p.id, cn, &f, cn == "bottom_up");
            max_ops = max_ops.max(f.ops.len());
            if cn == "default" || cn == "top" {
                let j = frame_json(&f);
                assert!(json::is_valid(&j), "{}: JSON 3D invalid ({cn})", p.id);
            }
        }
        // pick: proiecția centrului fiecărei zone (pe masă) trebuie să dea aceeași zonă ca în 2D
        for (cn, cam) in [("default", Camera::default()), ("top", Camera::top_down())] {
            let pr = cam.proj((sc.w, sc.h), VP);
            for (i, h) in sc.hits.iter().enumerate() {
                let (cx, cy) = match h.shape {
                    Shape::Rect(x, y, w, hh) => (x + w * 0.5, y + hh * 0.5),
                    Shape::Circle(x, y, _) => (x, y),
                };
                let Some(s) = pr.project(v3(cx, cy, 0.0)) else {
                    continue;
                };
                if s[0] < 0.0 || s[1] < 0.0 || s[0] > VP.0 || s[1] > VP.1 {
                    continue;
                }
                picks += 1;
                let want = sc.hit_at(cx, cy);
                let got = pick(&sc, &cam, VP, s[0], s[1]);
                if got != want {
                    bad += 1;
                    if bad < 8 {
                        eprintln!("{}: {cn} hit {i}: pick {got:?} != {want:?}", p.id);
                    }
                }
            }
        }
        n += 1;
    }
    assert!(n >= 1200, "doar {n} jocuri");
    eprintln!("3D: {n} jocuri, max operații {max_ops}, pick {picks}, diferite {bad}");
    assert!(picks > 1000);
    assert!(
        bad * 100 <= picks,
        "prea multe selecții diferite: {bad}/{picks}"
    );
}

#[test]
fn pick_below_table_is_none_and_camera_helpers() {
    let g = (pg::playable().into_iter().next().unwrap().make)();
    let sc = scene_of("x", "", g.as_ref(), false);
    assert_eq!(pick(&sc, &Camera::bottom_up(), VP, 500.0, 350.0), None);
    let mut c = Camera::default();
    for _ in 0..1000 {
        c.orbit(37.0, 55.0);
        c.zoom(0.9);
    }
    assert!(c.pitch.abs() <= std::f32::consts::FRAC_PI_2 && c.yaw.abs() <= 3.2 && c.dist >= 0.06);
    for _ in 0..1000 {
        c.zoom(1.3);
    }
    assert!(c.dist <= 12.0);
    let a = Camera::default();
    let b = Camera { yaw: 3.0, ..a };
    let m = a.lerp(&b, 0.5);
    assert!((m.yaw - 1.5).abs() < 1e-3);
    // top-down: centrul mesei cade în centrul ecranului
    let pr = Camera::top_down().proj((sc.w, sc.h), VP);
    let s = pr.project(v3(sc.w / 2.0, sc.h / 2.0, 0.0)).unwrap();
    assert!((s[0] - 500.0).abs() < 0.5 && (s[1] - 350.0).abs() < 0.5);
}
