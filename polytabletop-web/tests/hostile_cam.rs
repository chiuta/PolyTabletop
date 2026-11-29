//! Pe partea Rust a API-ului wasm (testabil nativ): `scene3d_json`, `scene3d_click`, `cam3_*` cu numere ostile.
use polytabletop_scene::json;
use polytabletop_web::Match;

const BAD: [f32; 10] = [
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    0.0,
    -1.0,
    1.0e-30,
    1.0e9,
    1.0e30,
    f32::MAX,
    4_294_967_295.0,
];

fn parse_ok(j: &str, what: &str) {
    assert!(
        json::is_valid(j),
        "{what}: JSON invalid: {}",
        &j[..j.len().min(200)]
    );
}

#[test]
fn match_3d_api_survives_hostile_numbers() {
    let ids: Vec<&str> = polytabletop_games::playable()
        .into_iter()
        .step_by(150)
        .map(|p| p.id)
        .collect();
    assert!(ids.len() >= 8);
    for id in ids {
        let mut m = Match::new(id, 0, 1.0).expect("joc");
        let _ = m.scene_json(760.0, false, "T");
        for &a in &BAD {
            for &b in &BAD {
                parse_ok(&m.cam3_orbit(a, b), "orbit");
                parse_ok(&m.cam3_zoom(a), "zoom");
                parse_ok(&m.cam3_pan(a, b, 1000.0, 700.0), "pan");
                parse_ok(&m.cam3_pan(10.0, 10.0, a, b), "pan vp");
                let j = m.scene3d_json(a, b, a, b, a, a, false);
                parse_ok(&j, "scene3d_json");
                let j = m.scene3d_json(1000.0, 700.0, a, b, b, 0.0, true);
                parse_ok(&j, "scene3d_json2");
                let c = m.scene3d_click(a, b, 1000.0, 700.0, a, b, a);
                parse_ok(&c, "click");
                let c = m.scene3d_click(10.0, 10.0, a, b, 0.5, 0.5, 1.0);
                parse_ok(&c, "click2");
            }
        }
        // starea camerei rămâne în limite finite
        let cj = m.cam3_json();
        parse_ok(&cj, "cam3_json");
        parse_ok(&m.cam3_reset(), "reset");
        parse_ok(&m.cam3_preset(true), "top");
        parse_ok(&m.cam3_preset(false), "bottom");
        let _ = m.scene_click(u32::MAX);
        let _ = m.scene_click(0);
    }
}

#[test]
fn huge_orbit_drag_keeps_camera_above_table() {
    let mut m = Match::new(polytabletop_games::playable()[0].id, 0, 1.0).expect("joc");
    let _ = m.scene_json(760.0, false, "T");
    for dy in [-1.0e9f32, -3000.0, -500.0] {
        m.cam3_reset();
        let j = m.cam3_orbit(0.0, dy);
        let p: f32 = j
            .split("\"pitch\":")
            .nth(1)
            .and_then(|r| r.split([',', '}']).next())
            .and_then(|v| v.parse().ok())
            .expect("pitch");
        assert!(p > 0.0, "dy={dy}: pitch {p}");
    }
}
