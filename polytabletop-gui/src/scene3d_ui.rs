//! Backend egui pentru randarea 3D a scenei (`polytabletop_scene::d3`): desenează operațiile
//! [`Op3`] cu `Painter`, controlează camera (orbită liberă, zoom, pan, reset animat) și
//! transformă clicul în zonă clicabilă (`pick`), ca la scena 2D din `scene_ui`.
//!
//! Mouse: stânga = orbită, dreapta / mijloc / Shift+stânga = pan, rotița și ciupirea = zoom,
//! dublu-click pe spațiu liber = reset animat. Tastatură (cu mouse-ul pe vedere): săgeți = orbită,
//! `+`/`-` = zoom, `0` = reset, `T` = vedere de sus. Redesenare continuă doar cât timp
//! camera se animă sau cursorul e peste vedere.

use crate::gui_i18n::tr;
use crate::{scene_fx, settings};
use eframe::egui::{
    self, epaint::TextShape, Color32, FontId, Id, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke,
    Vec2,
};
use polytabletop_scene as sc;
use polytabletop_scene::d3::{self, mesh::v3, Camera, Frame3, Op3};
use polytabletop_scene::Scene;
use std::sync::atomic::{AtomicU8, Ordering};

const RESET_SECS: f64 = 0.45;
/// Interval minim între redesenări cât timp cursorul e peste vedere (plafon ~25 fps).
const HOVER_REPAINT: f32 = 0.04;
/// Plafon de siguranță pentru poligoane triangulate (peste: evantai).
const EAR_MAX: usize = 300;

static VIEW3D: AtomicU8 = AtomicU8::new(0);

/// Vederea 3D este activă (persistată în `gui.conf`, cheia `view3d`; implicit oprită).
pub fn view3d_on() -> bool {
    match VIEW3D.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let v = settings::load_flag("view3d").unwrap_or(false);
            VIEW3D.store(if v { 1 } else { 2 }, Ordering::Relaxed);
            v
        }
    }
}

pub fn set_view3d(on: bool) {
    VIEW3D.store(if on { 1 } else { 2 }, Ordering::Relaxed);
    settings::save_flag("view3d", on);
}

fn c32(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

fn ok_pt(p: &[f32; 2]) -> bool {
    p[0].is_finite() && p[1].is_finite() && p[0].abs() < 1.0e5 && p[1].abs() < 1.0e5
}

fn cross(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn area2(p: &[Pos2]) -> f32 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum()
}

/// Poligon convex (toate virajele de același sens).
pub fn is_convex(p: &[Pos2]) -> bool {
    let n = p.len();
    if n < 3 {
        return false;
    }
    let (mut pos, mut neg) = (false, false);
    for i in 0..n {
        let c = cross(p[i], p[(i + 1) % n], p[(i + 2) % n]);
        if c > 1e-3 {
            pos = true;
        } else if c < -1e-3 {
            neg = true;
        }
    }
    !(pos && neg)
}

fn in_tri(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
    d1 >= -1e-4 && d2 >= -1e-4 && d3 >= -1e-4
}

/// Triangulare prin „tăierea urechilor” (poligoane concave simple); indici în `p`.
/// Dacă poligonul e degenerat sau prea mare, revine la un evantai.
pub fn triangulate(p: &[Pos2]) -> Vec<u32> {
    let n = p.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    if area2(p) < 0.0 {
        idx.reverse();
    }
    if n <= EAR_MAX {
        let mut guard = 0;
        while idx.len() > 3 && guard < n * 2 {
            guard += 1;
            let l = idx.len();
            let mut cut = None;
            for i in 0..l {
                let (a, b, c) = (idx[(i + l - 1) % l], idx[i], idx[(i + 1) % l]);
                if cross(p[a], p[b], p[c]) <= 1e-4 {
                    continue;
                }
                let blocked = idx
                    .iter()
                    .any(|&j| j != a && j != b && j != c && in_tri(p[j], p[a], p[b], p[c]));
                if !blocked {
                    cut = Some((i, [a, b, c]));
                    break;
                }
            }
            match cut {
                Some((i, t)) => {
                    out.extend(t.iter().map(|&v| v as u32));
                    idx.remove(i);
                }
                None => break,
            }
        }
    }
    if idx.len() >= 3 {
        for k in 1..idx.len() - 1 {
            out.extend([idx[0] as u32, idx[k] as u32, idx[k + 1] as u32]);
        }
    }
    out
}

fn fill_poly(p: &Painter, pts: Vec<Pos2>, fill: Color32) {
    if fill.a() == 0 || pts.len() < 3 {
        return;
    }
    if is_convex(&pts) {
        let mut v = pts;
        if area2(&v) < 0.0 {
            v.reverse();
        }
        p.add(Shape::convex_polygon(v, fill, Stroke::NONE));
    } else {
        let mut m = Mesh::default();
        for q in &pts {
            m.colored_vertex(*q, fill);
        }
        m.indices = triangulate(&pts);
        p.add(Shape::mesh(m));
    }
}

fn outline(p: &Painter, pts: Vec<Pos2>, st: &Option<([u8; 4], f32)>) {
    if let Some((c, w)) = st {
        if c[3] > 0 && *w > 0.0 && pts.len() >= 2 {
            p.add(Shape::closed_line(pts, Stroke::new(*w, c32(*c))));
        }
    }
}

fn ellipse_pts(o: Pos2, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32) -> Vec<Pos2> {
    let big = rx.abs().max(ry.abs());
    let n = ((big.sqrt() * 3.0) as usize).clamp(12, 56);
    let (sr, cr) = rot.sin_cos();
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            let (u, v) = (a.cos() * rx, a.sin() * ry);
            Pos2::new(o.x + cx + u * cr - v * sr, o.y + cy + u * sr + v * cr)
        })
        .collect()
}

fn shadow_layers(p: &Painter, pts: &[Pos2], alpha: u8, blur: f32) {
    if pts.len() < 3 || alpha == 0 {
        return;
    }
    let n = pts.len() as f32;
    let ctr = Pos2::new(
        pts.iter().map(|q| q.x).sum::<f32>() / n,
        pts.iter().map(|q| q.y).sum::<f32>() / n,
    );
    let layers = if blur > 1.0 { 4 } else { 1 };
    for i in 0..layers {
        let grow = blur.max(0.0) * (1.0 - i as f32 / layers as f32);
        let v: Vec<Pos2> = pts
            .iter()
            .map(|q| {
                let d = *q - ctr;
                let l = d.length();
                if l < 1e-3 {
                    *q
                } else {
                    *q + d * (grow / l)
                }
            })
            .collect();
        let a = (alpha as f32 / layers as f32).ceil() as u8;
        fill_poly(p, v, Color32::from_black_alpha(a));
    }
}

fn draw_text(p: &Painter, o: Pos2, op: &Op3) {
    let Op3::Text {
        x,
        y,
        s,
        size,
        color,
        bold,
        align,
        rot,
        skew,
    } = op
    else {
        return;
    };
    let a = skew[1];
    if s.is_empty()
        || ![*x, *y, *size, *rot, skew[0], a]
            .iter()
            .all(|v| v.is_finite())
        || a.abs() < 0.12
        || color[3] == 0
    {
        return;
    }
    // cantul de text vizibil: dimensiunea scade odată cu înclinarea (aprox. a scării în x)
    let eff = *size * (0.55 + 0.45 * a.abs().min(1.0));
    if !(3.5..=300.0).contains(&eff) {
        return;
    }
    let font = if *bold {
        FontId::new(eff, crate::theme::button_family())
    } else {
        FontId::proportional(eff)
    };
    let galley = p.layout_no_wrap(s.clone(), font, c32(*color));
    let sz = galley.size();
    let ox = match align {
        0 => 0.0,
        2 => -sz.x,
        _ => -sz.x / 2.0,
    };
    let oy = -sz.y / 2.0;
    let (lx, ly) = (ox + skew[0] * oy, oy);
    let (sr, cr) = rot.sin_cos();
    let pos = Pos2::new(o.x + x + lx * cr - ly * sr, o.y + y + lx * sr + ly * cr);
    p.add(Shape::Text(
        TextShape::new(pos, galley, c32(*color)).with_angle(*rot),
    ));
}

/// Desenează un cadru 3D în `origin` (colțul stânga-sus al vederii). Nu panichează la date
/// nevalide (coordonate nefinite, poligoane degenerate): operațiile respective se omit.
pub fn draw_frame(p: &Painter, origin: Pos2, f: &Frame3) {
    let rect = Rect::from_min_size(origin, Vec2::new(f.w.max(1.0), f.h.max(1.0)));
    let mut bg = Mesh::default();
    bg.colored_vertex(rect.left_top(), c32(f.bg[0]));
    bg.colored_vertex(rect.right_top(), c32(f.bg[0]));
    bg.colored_vertex(rect.right_bottom(), c32(f.bg[1]));
    bg.colored_vertex(rect.left_bottom(), c32(f.bg[1]));
    bg.indices = vec![0, 1, 2, 0, 2, 3];
    p.add(Shape::mesh(bg));
    let to = |q: &[f32; 2]| Pos2::new(origin.x + q[0], origin.y + q[1]);
    for op in &f.ops {
        match op {
            Op3::Poly { pts, fill, stroke } => {
                if pts.len() < 3 || !pts.iter().all(ok_pt) {
                    continue;
                }
                let v: Vec<Pos2> = pts.iter().map(to).collect();
                fill_poly(p, v.clone(), c32(*fill));
                outline(p, v, stroke);
            }
            Op3::Ellipse {
                cx,
                cy,
                rx,
                ry,
                rot,
                fill,
                stroke,
            } => {
                if ![*cx, *cy, *rx, *ry, *rot].iter().all(|v| v.is_finite())
                    || cx.abs() > 1e5
                    || cy.abs() > 1e5
                    || *rx <= 0.0
                    || *ry <= 0.0
                    || *rx > 1e5
                    || *ry > 1e5
                {
                    continue;
                }
                let v = ellipse_pts(origin, *cx, *cy, *rx, *ry, *rot);
                fill_poly(p, v.clone(), c32(*fill));
                outline(p, v, stroke);
            }
            Op3::Text { .. } => draw_text(p, origin, op),
            Op3::Shadow { pts, alpha, blur } => {
                if pts.len() < 3 || !pts.iter().all(ok_pt) || !blur.is_finite() {
                    continue;
                }
                let v: Vec<Pos2> = pts.iter().map(to).collect();
                shadow_layers(p, &v, *alpha, *blur);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Anim {
    from: Camera,
    to: Camera,
    t0: f64,
}

#[derive(Clone, Copy)]
struct St {
    cam: Camera,
    anim: Option<Anim>,
    /// utilizatorul a orbitat / dat zoom / mutat vederea: cât timp e `false`, camera e cea de pornire încadrată
    /// (`d3::home_camera`), recalculată la start de joc și la redimensionare
    user: bool,
    /// camera a primit o valoare de pornire (altfel se așază pe cea încadrată chiar dacă „Auto” e oprit)
    init: bool,
    /// cerere din bara de vedere: 1 = resetare, 2 = vedere de sus (aplicată în `show`, unde se cunoaște scena)
    want: u8,
}

fn state_id(key: &str) -> Id {
    Id::unique(("scene3d", key))
}

fn load(ctx: &egui::Context, key: &str) -> St {
    ctx.data_mut(|d| d.get_temp::<St>(state_id(key)))
        .unwrap_or(St {
            cam: Camera::default(),
            anim: None,
            user: false,
            init: false,
            want: 0,
        })
}

fn store(ctx: &egui::Context, key: &str, s: St) {
    ctx.data_mut(|d| d.insert_temp(state_id(key), s));
}

/// Pornește (sau aplică imediat, fără animații) trecerea camerei spre `to`.
fn go(ctx: &egui::Context, st: &mut St, to: Camera) {
    if scene_fx::anim_on() {
        st.anim = Some(Anim {
            from: st.cam,
            to,
            t0: ctx.input(|i| i.time),
        });
    } else {
        st.cam = to;
        st.anim = None;
    }
}

/// Bara de vedere: comutator 2D/3D și, în 3D, „Resetează vederea” / „Vedere de sus”.
/// `key` identifică starea camerei (de ex. id-ul jocului).
pub fn toolbar(ui: &mut egui::Ui, key: &str) {
    ui.horizontal_wrapped(|ui| {
        let on = view3d_on();
        if ui.selectable_label(!on, tr("view_2d")).clicked() && on {
            set_view3d(false);
        }
        if ui.selectable_label(on, tr("view_3d")).clicked() && !on {
            set_view3d(true);
        }
        if view3d_on() {
            let ctx = ui.ctx().clone();
            if ui.button(tr("reset_view")).clicked() {
                let mut st = load(&ctx, key);
                st.want = 1;
                store(&ctx, key, st);
            }
            if ui.button(tr("top_view")).clicked() {
                let mut st = load(&ctx, key);
                st.want = 2;
                store(&ctx, key, st);
            }
        }
        crate::autofit::bar(ui);
    });
}

/// Cere resetarea camerei (vedere încadrată) pentru jocul `key`, la cadrul următor.
pub fn request_reset(ctx: &egui::Context, key: &str) {
    let mut st = load(ctx, key);
    st.want = 1;
    store(ctx, key, st);
}

/// Conturul zonei clicabile `i`, proiectat pe masă, ca evidențiere la hover.
fn hover_outline(sc: &Scene, cam: &Camera, vp: (f32, f32), i: usize) -> Option<Vec<[f32; 2]>> {
    let h = sc.hits.get(i)?;
    let pr = cam.proj((sc.w.max(1.0), sc.h.max(1.0)), vp);
    let pts: Vec<(f32, f32)> = match h.shape {
        sc::Shape::Rect(x, y, w, hh) => vec![(x, y), (x + w, y), (x + w, y + hh), (x, y + hh)],
        sc::Shape::Circle(x, y, r) => (0..24)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / 24.0;
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect(),
    };
    pts.iter()
        .map(|(x, y)| pr.project(v3(*x, *y, 0.0)).map(|q| [q[0], q[1]]))
        .collect()
}

/// Vedere 3D interactivă: alocă spațiul, aplică intrarea, desenează și întoarce indicele zonei
/// clicabile apăsate (ca `scene_ui::show`). `key` = identitatea stării camerei.
pub fn show(
    ui: &mut egui::Ui,
    scene: &Scene,
    key: &str,
    dark: bool,
    fit: Option<Vec2>,
    cursor: Option<usize>,
) -> Option<usize> {
    let ctx = ui.ctx().clone();
    // „Auto”: fereastra de vedere ocupă tot spațiul și camera încadrează masa în ea
    let (w, h) = match fit {
        Some(b) => (b.x.max(200.0), b.y.max(160.0)),
        None => (scene.w.clamp(200.0, 1600.0), scene.h.clamp(300.0, 760.0)),
    };
    let (resp, painter) = ui.allocate_painter(Vec2::new(w, h), Sense::click_and_drag());
    let vp = (resp.rect.width(), resp.rect.height());
    let mut st = load(&ctx, key);
    let now = ctx.input(|i| i.time);
    let table = (scene.w.max(1.0), scene.h.max(1.0));
    let mut touched = false;
    let home = d3::home_camera(scene, vp);
    match st.want {
        1 => {
            st.user = false;
            go(&ctx, &mut st, home);
            touched = true;
        }
        2 => {
            st.user = true;
            go(&ctx, &mut st, d3::top_camera(scene, vp));
            touched = true;
        }
        _ => {}
    }
    st.want = 0;

    // animația camerei
    if let Some(a) = st.anim {
        let t = ((now - a.t0) / RESET_SECS).clamp(0.0, 1.0) as f32;
        let e = 1.0 - (1.0 - t).powi(3);
        st.cam = a.from.lerp(&a.to, e);
        if t >= 1.0 {
            st.cam = a.to;
            st.anim = None;
        }
    }

    // fără intervenția utilizatorului camera rămâne cea încadrată (la redimensionare / joc nou se recalculează)
    if st.anim.is_none() && (!st.init || (!st.user && crate::autofit::on())) {
        st.cam = home;
        st.init = true;
    }
    let hovered = resp.hovered() || resp.dragged();
    let shift = ctx.input(|i| i.modifiers.shift);
    // două degete: deplasare (ciupirea = zoom, vezi mai jos); un deget: orbită
    let multi = ctx.input(|i| i.multi_touch());
    if let Some(mt) = multi {
        if resp.rect.contains(mt.start_pos) || resp.dragged() || resp.hovered() {
            let d = mt.translation_delta;
            if d != Vec2::ZERO {
                st.anim = None;
                st.user = true;
                touched = true;
                st.cam.pan_px(d.x, d.y, table, vp);
            }
        }
    }
    if resp.dragged() && multi.is_none() {
        let d = resp.drag_delta();
        if d != Vec2::ZERO {
            st.anim = None;
            st.user = true;
            touched = true;
            let pan = shift
                || resp.dragged_by(egui::PointerButton::Secondary)
                || resp.dragged_by(egui::PointerButton::Middle);
            if pan {
                st.cam.pan_px(d.x, d.y, table, vp);
            } else {
                st.cam.orbit(d.x, d.y);
            }
        }
    }
    if hovered {
        let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
        let pinch = ctx.input(|i| i.zoom_delta());
        if scroll != 0.0 {
            st.anim = None;
            st.user = true;
            touched = true;
            crate::autofit::manual_zoom();
            st.cam.zoom((-scroll * 0.0015).exp());
            ctx.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
        }
        if (pinch - 1.0).abs() > 1e-4 && pinch.is_finite() && pinch > 0.0 {
            st.anim = None;
            st.user = true;
            touched = true;
            crate::autofit::manual_zoom();
            st.cam.zoom(1.0 / pinch);
        }
        if !ctx.egui_wants_keyboard_input() {
            use egui::Key;
            let (l, r, u, dn, plus, minus, zero, top) = ctx.input(|i| {
                (
                    i.key_pressed(Key::ArrowLeft),
                    i.key_pressed(Key::ArrowRight),
                    i.key_pressed(Key::ArrowUp),
                    i.key_pressed(Key::ArrowDown),
                    i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals),
                    i.key_pressed(Key::Minus),
                    i.key_pressed(Key::Num0),
                    i.key_pressed(Key::T),
                )
            });
            let step = 12.0;
            if l || r || u || dn {
                st.anim = None;
                st.user = true;
                touched = true;
                st.cam.orbit(
                    if l { -step } else { 0.0 } + if r { step } else { 0.0 },
                    if u { -step } else { 0.0 } + if dn { step } else { 0.0 },
                );
            }
            if plus || minus {
                st.anim = None;
                st.user = true;
                touched = true;
                crate::autofit::manual_zoom();
                st.cam.zoom(if plus { 0.88 } else { 1.0 / 0.88 });
            }
            if zero {
                st.user = false;
                go(&ctx, &mut st, home);
                touched = true;
            }
            if top {
                st.user = true;
                go(&ctx, &mut st, d3::top_camera(scene, vp));
                touched = true;
            }
        }
    }
    st.cam = st.cam.sanitized();

    let local = |p: Pos2| (p.x - resp.rect.min.x, p.y - resp.rect.min.y);
    let mut clicked = None;
    if resp.double_clicked() {
        let on_item = resp.interact_pointer_pos().and_then(|p| {
            let (x, y) = local(p);
            d3::pick(scene, &st.cam, vp, x, y)
        });
        if on_item.is_none() {
            st.user = false;
            go(&ctx, &mut st, home);
            touched = true;
        }
    }
    if resp.clicked() && !shift {
        if let Some(p) = resp.interact_pointer_pos() {
            let (x, y) = local(p);
            clicked = d3::pick(scene, &st.cam, vp, x, y);
        }
    }

    let time = if scene_fx::anim_on() { now as f32 } else { 0.0 };
    let frame = d3::render3(scene, &st.cam, vp, time, dark);
    draw_frame(&painter, resp.rect.min, &frame);

    let hover_ix = if resp.dragged() {
        None
    } else {
        resp.hover_pos().and_then(|p| {
            let (x, y) = local(p);
            d3::pick(scene, &st.cam, vp, x, y)
        })
    };
    if let Some(i) = hover_ix {
        if let Some(o) = hover_outline(scene, &st.cam, vp, i) {
            let v: Vec<Pos2> = o
                .iter()
                .map(|q| Pos2::new(resp.rect.min.x + q[0], resp.rect.min.y + q[1]))
                .collect();
            fill_poly(&painter, v.clone(), Color32::from_white_alpha(34));
            let m = c32([scene.marks[0].0, scene.marks[0].1, scene.marks[0].2, 255]);
            painter.add(Shape::closed_line(v, Stroke::new(2.0, m)));
        }
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    } else if resp.dragged() {
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::Grab);
    }

    if let Some(o) = cursor.and_then(|i| hover_outline(scene, &st.cam, vp, i)) {
        let v: Vec<Pos2> = o
            .iter()
            .map(|q| Pos2::new(resp.rect.min.x + q[0], resp.rect.min.y + q[1]))
            .collect();
        let m = c32([scene.marks[2].0, scene.marks[2].1, scene.marks[2].2, 255]);
        painter.add(Shape::closed_line(
            v.clone(),
            Stroke::new(
                crate::access::ring_width() + 2.5,
                Color32::from_black_alpha(220),
            ),
        ));
        painter.add(Shape::closed_line(
            v,
            Stroke::new(crate::access::ring_width(), m),
        ));
    }
    let animating = st.anim.is_some();
    store(&ctx, key, st);
    if animating || touched {
        ctx.request_repaint();
    } else if resp.hovered() {
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(HOVER_REPAINT));
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use polytabletop_core::Player;

    fn scene_of(id: &str, cat: &str, dark: bool) -> Scene {
        let g = polytabletop_games::playable()
            .into_iter()
            .find(|p| p.id == id)
            .map(|p| (p.make)())
            .unwrap();
        let legal = g.legal_moves();
        let render = g.render();
        let mut inp = sc::Input::new(id, &render, &legal);
        inp.category = cat;
        inp.title = "Titlu";
        inp.mover_one = g.to_move() == Player::One;
        inp.dark = dark;
        inp.width = 760.0;
        sc::build(&inp)
    }

    /// Rulează un cadru egui fără fereastră.
    fn run(ctx: &egui::Context, raw: egui::RawInput, f: impl FnOnce(&mut egui::Ui)) {
        let mut f = Some(f);
        let mut out = ctx.run_ui(raw, |ui| {
            if let Some(f) = f.take() {
                egui::CentralPanel::default().show(ui, f);
            }
        });
        // tessellează (exercită forma finală a formelor) și golește deltele de texturi
        let n = ctx.tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point);
        drop(n);
        out.textures_delta.clear();
    }

    #[test]
    fn triangulation_concave_covers_area() {
        // formă de L (concavă)
        let l = [
            Pos2::new(0.0, 0.0),
            Pos2::new(20.0, 0.0),
            Pos2::new(20.0, 10.0),
            Pos2::new(10.0, 10.0),
            Pos2::new(10.0, 30.0),
            Pos2::new(0.0, 30.0),
        ];
        assert!(!is_convex(&l));
        let t = triangulate(&l);
        assert_eq!(t.len(), 12);
        let a: f32 = t
            .chunks(3)
            .map(|c| cross(l[c[0] as usize], l[c[1] as usize], l[c[2] as usize]).abs() / 2.0)
            .sum();
        assert!((a - 400.0).abs() < 0.01, "{a}");
        // invers (antiorar) dă aceeași arie
        let mut r = l;
        r.reverse();
        let a2: f32 = triangulate(&r)
            .chunks(3)
            .map(|c| cross(r[c[0] as usize], r[c[1] as usize], r[c[2] as usize]).abs() / 2.0)
            .sum();
        assert!((a2 - 400.0).abs() < 0.01);
        // degenerat: nu panichează
        assert!(triangulate(&[Pos2::ZERO, Pos2::ZERO]).is_empty());
        let _ = triangulate(&[Pos2::ZERO; 5]);
        let sq = [
            Pos2::new(0.0, 0.0),
            Pos2::new(5.0, 0.0),
            Pos2::new(5.0, 5.0),
            Pos2::new(0.0, 5.0),
        ];
        assert!(is_convex(&sq));
    }

    #[test]
    fn painter_handles_all_ops_and_garbage() {
        let ctx = egui::Context::default();
        let f = Frame3 {
            w: 400.0,
            h: 300.0,
            bg: [[10, 20, 30, 255], [40, 50, 60, 255]],
            ops: vec![
                Op3::Poly {
                    pts: vec![[0., 0.], [50., 0.], [50., 50.], [25., 20.], [0., 50.]],
                    fill: [200, 0, 0, 255],
                    stroke: Some(([0, 0, 0, 255], 2.0)),
                },
                Op3::Poly {
                    pts: vec![[f32::NAN, 0.], [1., 1.], [2., 5.]],
                    fill: [1, 2, 3, 255],
                    stroke: None,
                },
                Op3::Poly {
                    pts: vec![[1., 1.]],
                    fill: [1, 2, 3, 255],
                    stroke: None,
                },
                Op3::Ellipse {
                    cx: 100.,
                    cy: 100.,
                    rx: 30.,
                    ry: 10.,
                    rot: 0.7,
                    fill: [0, 200, 0, 200],
                    stroke: Some(([0, 0, 0, 255], 1.0)),
                },
                Op3::Ellipse {
                    cx: 1e9,
                    cy: 0.,
                    rx: -1.,
                    ry: f32::INFINITY,
                    rot: f32::NAN,
                    fill: [0; 4],
                    stroke: None,
                },
                Op3::Shadow {
                    pts: vec![[10., 10.], [80., 10.], [80., 40.], [10., 40.]],
                    alpha: 90,
                    blur: 6.0,
                },
                Op3::Text {
                    x: 200.,
                    y: 150.,
                    s: "Salut".into(),
                    size: 18.,
                    color: [255, 255, 255, 255],
                    bold: true,
                    align: 1,
                    rot: 0.3,
                    skew: [0.2, 0.8],
                },
                Op3::Text {
                    x: 200.,
                    y: 150.,
                    s: "edge-on".into(),
                    size: 18.,
                    color: [255; 4],
                    bold: false,
                    align: 2,
                    rot: 0.0,
                    skew: [0.0, 0.01],
                },
                Op3::Text {
                    x: f32::NAN,
                    y: 0.,
                    s: "x".into(),
                    size: 18.,
                    color: [255; 4],
                    bold: false,
                    align: 0,
                    rot: 0.0,
                    skew: [0.0, 1.0],
                },
            ],
        };
        run(&ctx, Default::default(), |ui| {
            let (r, p) = ui.allocate_painter(Vec2::new(400.0, 300.0), Sense::hover());
            draw_frame(&p, r.rect.min, &f);
        });
    }

    #[test]
    fn show_runs_for_several_games_and_cameras() {
        let ctx = egui::Context::default();
        let all: Vec<_> = polytabletop_games::playable()
            .iter()
            .map(|p| (p.id, p.category))
            .collect();
        let step = (all.len() / 8).max(1);
        for &(gid, gcat) in all.iter().step_by(step) {
            for dark in [false, true] {
                let s = scene_of(gid, gcat, dark);
                for cam in [
                    Camera::default(),
                    Camera::top_down(),
                    Camera::bottom_up(),
                    Camera {
                        yaw: 3.0,
                        pitch: 0.05,
                        dist: 0.07,
                        ..Camera::default()
                    },
                ] {
                    let f = d3::render3(&s, &cam, (640.0, 480.0), 1.0, dark);
                    assert!(!f.ops.is_empty());
                    run(&ctx, Default::default(), |ui| {
                        let (r, p) = ui.allocate_painter(Vec2::new(640.0, 480.0), Sense::hover());
                        draw_frame(&p, r.rect.min, &f);
                    });
                }
                // interfața completă, cu mouse simulat (mutare, apăsare, tragere, eliberare, rotiță)
                let mut c = None;
                for step in 0..8 {
                    let mut raw = egui::RawInput::default();
                    let pos = Pos2::new(120.0 + step as f32 * 9.0, 200.0);
                    raw.events.push(egui::Event::PointerMoved(pos));
                    match step {
                        2 => raw.events.push(egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: Default::default(),
                        }),
                        5 => raw.events.push(egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed: false,
                            modifiers: Default::default(),
                        }),
                        6 => raw.events.push(egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            source: egui::MouseWheelSource::Unknown,
                            delta: Vec2::new(0.0, 40.0),
                            phase: egui::TouchPhase::Move,
                            modifiers: Default::default(),
                        }),
                        7 => raw.events.push(egui::Event::Key {
                            key: egui::Key::T,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers: Default::default(),
                        }),
                        _ => {}
                    }
                    run(&ctx, raw, |ui| {
                        toolbar(ui, "test");
                        c = show(ui, &s, "test", dark, None, None);
                    });
                }
                if let Some(i) = c {
                    assert!(i < s.hits.len());
                }
            }
        }
    }

    #[test]
    fn camera_state_roundtrip_and_reset() {
        let ctx = egui::Context::default();
        let mut st = load(&ctx, "k");
        st.cam.orbit(100.0, -50.0);
        store(&ctx, "k", st);
        assert_ne!(load(&ctx, "k").cam, Camera::default());
        let mut st = load(&ctx, "k");
        st.cam = Camera::default();
        store(&ctx, "k", st);
        assert_eq!(load(&ctx, "k").cam, Camera::default());
    }
}
