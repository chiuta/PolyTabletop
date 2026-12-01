//! Animații și preferințe pentru scena 2D (backend egui): tranziții netede între scene
//! consecutive (piese / cărți / zaruri potrivite după chei stabile derivate din conținut),
//! fade pentru obiecte noi, rostogolire de zar, puls pe ultima mutare, feedback la apăsare.
//! Preferințele (animații, grafic/text) sunt persistate în `gui.conf`.

use crate::settings;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};
use polytabletop_scene::{Prim, Scene, Shape, State};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};

const DUR: f64 = 0.30;
const PULSE: f64 = 1.6;

// 0 = necitit, 1 = pornit, 2 = oprit
static ANIM: AtomicU8 = AtomicU8::new(0);
static GFX: AtomicU8 = AtomicU8::new(0);

fn flag(cell: &AtomicU8, key: &str, default: bool) -> bool {
    match cell.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let v = settings::load_flag(key).unwrap_or(default);
            cell.store(if v { 1 } else { 2 }, Ordering::Relaxed);
            v
        }
    }
}

/// Animațiile sunt pornite (și sistemul nu cere „reduced motion”).
pub fn anim_on() -> bool {
    flag(&ANIM, "anim", true) && !reduced_motion()
}
pub fn graphics_on() -> bool {
    flag(&GFX, "graphics", true)
}
/// `PTT_REDUCE_MOTION=1` sau `REDUCE_MOTION=1` (nu există o interogare portabilă a SO în egui).
pub fn reduced_motion() -> bool {
    crate::access::get().reduce_motion
        || ["PTT_REDUCE_MOTION", "REDUCE_MOTION"].iter().any(|k| {
            std::env::var(k)
                .map(|v| v == "1" || v == "true")
                .unwrap_or(false)
        })
}
pub fn set_anim(on: bool) {
    ANIM.store(if on { 1 } else { 2 }, Ordering::Relaxed);
    settings::save_flag("anim", on);
}
pub fn set_graphics(on: bool) {
    GFX.store(if on { 1 } else { 2 }, Ordering::Relaxed);
    settings::save_flag("graphics", on);
}

/// Casetele de bifat „Animații” și „Grafic” (pentru bara de setări).
pub fn toggles(ui: &mut egui::Ui) {
    let mut a = flag(&ANIM, "anim", true);
    if ui
        .checkbox(&mut a, crate::gui_i18n::tr("anim_on"))
        .changed()
    {
        set_anim(a);
    }
    let mut g = graphics_on();
    if ui
        .checkbox(&mut g, crate::gui_i18n::tr("graphics_on"))
        .changed()
    {
        set_graphics(g);
    }
}

/// Chei stabile pentru primitive: același obiect în scene consecutive primește aceeași cheie
/// (semnătura conținutului + numărul de ordine al duplicatelor). Zarurile se potrivesc după
/// ordine (valoarea poate să se schimbe); liniile/panourile/textele nu au cheie.
pub fn keys(s: &Scene) -> Vec<Option<String>> {
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut nth = |sig: String| -> String {
        let n = seen.entry(sig.clone()).or_insert(0);
        *n += 1;
        format!("{sig}#{n}")
    };
    s.items
        .iter()
        .map(|p| match p {
            Prim::Token {
                shape,
                color,
                glyph,
                ..
            } => Some(nth(format!("t:{}:{:?}:{glyph}", shape.code(), color))),
            Prim::Card { face, .. } => Some(nth(format!("c:{face:?}"))),
            Prim::Die { tint, .. } => Some(nth(format!("d:{tint:?}"))),
            Prim::Domino { a, b, .. } => Some(nth(format!("m:{}-{}", a.min(b), a.max(b)))),
            _ => None,
        })
        .collect()
}

fn pos_of(p: &Prim) -> Option<(f32, f32)> {
    match p {
        Prim::Token { x, y, .. }
        | Prim::Card { x, y, .. }
        | Prim::Die { x, y, .. }
        | Prim::Domino { x, y, .. } => Some((*x, *y)),
        _ => None,
    }
}

fn shift(p: &mut Prim, dx: f32, dy: f32) {
    match p {
        Prim::Token { x, y, .. }
        | Prim::Card { x, y, .. }
        | Prim::Die { x, y, .. }
        | Prim::Domino { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        _ => {}
    }
}

fn ease(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (1.0 - (1.0 - t).powi(3)) as f32
}

fn hash_scene(s: &Scene) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{:?}", s.items).hash(&mut h);
    ((s.w * 10.0) as i64).hash(&mut h);
    h.finish()
}

#[derive(Clone, Default)]
struct Mem {
    sig: u64,
    prev: HashMap<String, (f32, f32)>,
    cur: HashMap<String, (f32, f32)>,
    prev_die: HashMap<String, u8>,
    cur_die: HashMap<String, u8>,
    /// lățimea scenei: dacă se schimbă (redimensionare / încadrare), coordonatele nu mai sunt comparabile
    w: f32,
    t0: f64,
    has_prev: bool,
}

/// Scena animată: poziții interpolate, opacități per primitivă și progresul (0..1).
pub struct Frame {
    pub scene: Scene,
    pub alphas: Vec<f32>,
    #[allow(dead_code)]
    pub progress: f64,
    pub since: f64,
}

/// Actualizează memoria de animație pentru `id` și întoarce cadrul de desenat acum.
pub fn frame(ctx: &egui::Context, id: egui::Id, s: &Scene) -> Frame {
    let now = ctx.input(|i| i.time);
    let on = anim_on();
    let mut m: Mem = ctx.data_mut(|d| d.get_temp::<Mem>(id)).unwrap_or_default();
    let sig = hash_scene(s);
    let ks = keys(s);
    if sig != m.sig {
        let mut cur = HashMap::new();
        let mut cur_die = HashMap::new();
        for (k, p) in ks.iter().zip(&s.items) {
            if let (Some(k), Some(pos)) = (k, pos_of(p)) {
                cur.insert(k.clone(), pos);
                if let Prim::Die { value, .. } = p {
                    cur_die.insert(k.clone(), *value);
                }
            }
        }
        m.has_prev = m.sig != 0 && (m.w - s.w).abs() < 0.5;
        m.w = s.w;
        m.prev = std::mem::replace(&mut m.cur, cur);
        m.prev_die = std::mem::replace(&mut m.cur_die, cur_die);
        m.sig = sig;
        m.t0 = now;
    }
    let since = now - m.t0;
    let progress = if on && m.has_prev {
        (since / DUR).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let mut sc = s.clone();
    let mut alphas = vec![1.0f32; sc.items.len()];
    if on && m.has_prev && since < PULSE.max(DUR) {
        let e = ease(progress);
        for (i, (k, p)) in ks.iter().zip(sc.items.iter_mut()).enumerate() {
            let Some(k) = k else { continue };
            match (m.prev.get(k), pos_of(p)) {
                (Some(&(px, py)), Some((cx, cy))) => {
                    shift(p, (px - cx) * (1.0 - e), (py - cy) * (1.0 - e));
                    // săritură mică la mijlocul drumului (piesa „se ridică”)
                    if (px - cx).abs() + (py - cy).abs() > 1.0 {
                        shift(p, 0.0, -(std::f32::consts::PI * e).sin() * 4.0);
                    }
                }
                (None, Some(_)) => alphas[i] = e,
                _ => {}
            }
            if let Prim::Die { value, size, .. } = p {
                let changed = m.prev_die.get(k).map(|v| v != value).unwrap_or(true);
                if changed && progress < 1.0 {
                    let tick = (now * 24.0) as u32;
                    *value = (tick.wrapping_mul(2654435761) >> 7) as u8 % 6 + 1;
                    let w = (now * 40.0).sin() as f32 * *size * 0.08 * (1.0 - e);
                    shift(p, w, 0.0);
                }
            }
        }
    }
    ctx.data_mut(|d| d.insert_temp(id, m));
    if on && (progress < 1.0 || since < PULSE) {
        ctx.request_repaint();
    }
    Frame {
        scene: sc,
        alphas,
        progress,
        since,
    }
}

fn bbox(p: &Prim) -> Option<Rect> {
    Some(match p {
        Prim::Token { x, y, r, .. } => {
            Rect::from_center_size(Pos2::new(*x, *y), Vec2::splat(*r * 2.0))
        }
        Prim::Card { x, y, w, h, .. } | Prim::Domino { x, y, w, h, .. } => {
            Rect::from_min_size(Pos2::new(*x, *y), Vec2::new(*w, *h))
        }
        Prim::Die { x, y, size, .. } => Rect::from_min_size(Pos2::new(*x, *y), Vec2::splat(*size)),
        _ => return None,
    })
}

fn state_of(p: &Prim) -> State {
    match p {
        Prim::Token { state, .. }
        | Prim::Card { state, .. }
        | Prim::Die { state, .. }
        | Prim::Domino { state, .. } => *state,
        _ => State::Normal,
    }
}

/// Puls pe obiectele marcate „ultima mutare” + feedback la apăsare peste zona clicabilă.
pub fn overlay(p: &egui::Painter, origin: Pos2, f: &Frame, pressed: Option<usize>) {
    if anim_on() && f.since < PULSE {
        let t = (f.since / PULSE) as f32;
        for it in &f.scene.items {
            if state_of(it) != State::Last {
                continue;
            }
            if let Some(b) = bbox(it) {
                let a = ((1.0 - t) * 150.0) as u8;
                let r = b.translate(origin.to_vec2()).expand(2.0 + t * 9.0);
                let col = f.scene.marks[2];
                p.rect_stroke(
                    r,
                    8.0 + t * 6.0,
                    Stroke::new(2.4, Color32::from_rgba_unmultiplied(col.0, col.1, col.2, a)),
                    StrokeKind::Middle,
                );
            }
        }
    }
    if let Some(h) = pressed.and_then(|i| f.scene.hits.get(i)) {
        let o = origin.to_vec2();
        match h.shape {
            Shape::Rect(x, y, w, hh) => {
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, hh)).translate(o),
                    8.0,
                    Color32::from_black_alpha(46),
                );
            }
            Shape::Circle(x, y, r) => {
                p.circle_filled(Pos2::new(x, y) + o, r, Color32::from_black_alpha(46));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use polytabletop_scene::{Color, Paint, Theme, TokenShape};

    fn tok(x: f32) -> Prim {
        Prim::Token {
            x,
            y: 5.0,
            r: 8.0,
            shape: TokenShape::Disc,
            color: Color::hex(0xff0000),
            glyph: String::new(),
            state: State::Normal,
        }
    }

    #[test]
    fn chei_stabile_si_duplicate() {
        let th = Theme::light();
        let mut a = Scene::new(100.0, 100.0, &th);
        a.push(tok(10.0));
        a.push(tok(30.0));
        a.rect(0.0, 0.0, 1.0, 1.0, 0.0, Paint::None);
        let mut b = a.clone();
        b.items[0] = tok(50.0);
        let (ka, kb) = (keys(&a), keys(&b));
        assert_eq!(ka, kb);
        assert_ne!(ka[0], ka[1]);
        assert!(ka[2].is_none());
    }

    #[test]
    fn easing_in_limite() {
        assert_eq!(ease(0.0), 0.0);
        assert!((ease(1.0) - 1.0).abs() < 1e-6);
        assert!(ease(0.5) > 0.5);
    }
}
