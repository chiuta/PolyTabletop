//! (1) Varianta 2D e „plată” (alt randor decât 3D) pentru toate jocurile, cu aceleași zone clicabile;
//! (2) camera 3D de pornire încadrează întreaga masă, mare (fit-to-view), la 390 / 820 / 1440 px, portret și peisaj,
//! inclusiv vederea de sus și după redimensionare.
use polytabletop_core::{GameObj, Player};
use polytabletop_games as pg;
use polytabletop_scene::d3::{home_camera, mesh::v3, render3, scene_width, top_camera, Camera};
use polytabletop_scene::flat::flattened;
use polytabletop_scene::{build, Input, Paint, Prim, Scene};

/// (lățime, înălțime) viewport 3D: telefon portret, tabletă, desktop.
const VPS: [(f32, f32); 4] = [
    (390.0, 520.0),
    (390.0, 700.0),
    (820.0, 600.0),
    (1440.0, 800.0),
];

fn scene_w(id: &str, cat: &str, g: &dyn GameObj, width: f32) -> Scene {
    let legal = g.legal_moves();
    let render = g.render();
    let mut inp = Input::new(id, &render, &legal);
    inp.category = cat;
    inp.title = "Titlu";
    inp.mover_one = g.to_move() == Player::One;
    inp.width = width;
    build(&inp)
}

/// Dreptunghiul ecranului ocupat de colțurile mesei (la z = 0 și la înălțimea pieselor).
fn extent(s: &Scene, cam: &Camera, vp: (f32, f32)) -> Option<[f32; 4]> {
    let pr = cam.proj((s.w, s.h), vp);
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for (x, y) in [(0.0, 0.0), (s.w, 0.0), (s.w, s.h), (0.0, s.h)] {
        for z in [0.0, 4.0] {
            let q = pr.project(v3(x, y, z))?;
            b = [
                b[0].min(q[0]),
                b[1].min(q[1]),
                b[2].max(q[0]),
                b[3].max(q[1]),
            ];
        }
    }
    Some(b)
}

#[test]
fn flat_2d_differs_from_3d_for_all_games() {
    let (mut differ, mut total) = (0, 0);
    for p in pg::playable() {
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        let s = scene_w(p.id, p.category, g.as_ref(), 760.0);
        let f = flattened(&s);
        total += 1;
        assert!(f.flat && !s.flat, "{}: indicatorul flat", p.id);
        // aceleași zone clicabile și același număr de primitive: click-ul nu depinde de stil
        assert_eq!(f.hits, s.hits, "{}: zonele clicabile s-au schimbat", p.id);
        assert_eq!(f.items.len(), s.items.len(), "{}", p.id);
        assert!(matches!(f.bg, Paint::Solid(_)));
        for it in &f.items {
            match it {
                Prim::Rect { fill, shadow, .. }
                | Prim::Circle { fill, shadow, .. }
                | Prim::Poly { fill, shadow, .. } => {
                    assert!(
                        !matches!(fill, Paint::VGrad(..) | Paint::Radial(..)),
                        "{}: gradient rămas",
                        p.id
                    );
                    assert_eq!(*shadow, 0.0, "{}: umbră rămasă", p.id);
                }
                Prim::Panel { fill, .. } => {
                    assert!(!matches!(fill, Paint::VGrad(..) | Paint::Radial(..)))
                }
                Prim::Text { size, .. } => assert!(*size >= 10.5, "{}: text mic", p.id),
                _ => {}
            }
        }
        if f.to_json() != s.to_json() {
            differ += 1;
        }
        assert!(f.to_json().contains("\"flat\":true"));
        assert!(!s.to_json().contains("\"flat\":true"));
        // idempotent
        assert_eq!(flattened(&f).to_json(), f.to_json(), "{}", p.id);
        // 3D-ul randează scena neplată: modelul 3D nu depinde de stilul plat
        let cam = home_camera(&s, (820.0, 600.0));
        assert!(!render3(&s, &cam, (820.0, 600.0), 0.0, s.dark)
            .ops
            .is_empty());
    }
    assert_eq!(
        differ, total,
        "2D trebuie să difere de scena 3D la toate jocurile"
    );
}

#[test]
fn home_camera_frames_every_game_at_three_widths() {
    let (mut n, mut worst_fill) = (0, 1.0_f32);
    let mut tall = 0;
    for p in pg::playable() {
        let mut g = (p.make)();
        g.set_viewer(Some(Player::One));
        for vp in VPS {
            let s = scene_w(p.id, p.category, g.as_ref(), scene_width(vp));
            let cam = home_camera(&s, vp);
            assert!(
                (0.79..=1.21).contains(&cam.pitch) && cam.dist == 1.0 && cam.pan.0 == 0.0,
                "{}: cameră de pornire {:?}",
                p.id,
                cam
            );
            // întreaga masă în cadru, cu margine
            let b =
                extent(&s, &cam, vp).unwrap_or_else(|| panic!("{}: colț în spatele camerei", p.id));
            let eps = 0.5;
            assert!(
                b[0] >= -eps && b[1] >= -eps && b[2] <= vp.0 + eps && b[3] <= vp.1 + eps,
                "{} @{:?}: iese din cadru {:?}",
                p.id,
                vp,
                b
            );
            // și mare: fie lățimea, fie înălțimea ocupă ≥ 72% din viewport
            let fill = ((b[2] - b[0]) / vp.0).max((b[3] - b[1]) / vp.1);
            assert!(fill >= 0.72, "{} @{:?}: prea mică ({:.2})", p.id, vp, fill);
            worst_fill = worst_fill.min(fill);
            // vederea de sus încape și ea
            let top = top_camera(&s, vp);
            let bt = extent(&s, &top, vp).expect("sus");
            assert!(
                bt[0] >= -eps && bt[1] >= -eps && bt[2] <= vp.0 + eps && bt[3] <= vp.1 + eps,
                "{} @{:?}: vederea de sus iese din cadru {:?}",
                p.id,
                vp,
                bt
            );
            // randarea merge cu camera de pornire și produce operații
            let f = render3(&s, &cam, vp, 0.0, s.dark);
            assert!(!f.ops.is_empty());
            n += 1;
            if s.h / s.w > 2.5 {
                tall += 1;
            }
        }
    }
    eprintln!(
        "{n} încadrări verificate; umplere minimă {worst_fill:.2}; scene foarte înalte {tall}"
    );
}

#[test]
fn home_pitch_follows_aspect_and_refits_on_resize() {
    // masă lată într-un viewport portret (telefon): lățimea limitează și rămâne loc pe verticală → vedere mai de sus
    let wide = Camera::home((800.0, 400.0), (390.0, 700.0));
    // masă înaltă într-un viewport lat: înălțimea limitează → înclinare joasă (masa se lărgește pe orizontală)
    let tall = Camera::home((400.0, 900.0), (1440.0, 800.0));
    assert!(wide.pitch > tall.pitch, "{} vs {}", wide.pitch, tall.pitch);
    assert!((0.8..=1.2).contains(&wide.pitch) && (0.8..=1.2).contains(&tall.pitch));
    // redimensionare: camera de pornire se recalculează pentru noul viewport
    let a = Camera::home((760.0, 560.0), (390.0, 700.0));
    let b = Camera::home((760.0, 560.0), (1440.0, 500.0));
    assert!(a.dist == 1.0 && b.dist == 1.0);
    assert_ne!(a.pitch, b.pitch);
}
