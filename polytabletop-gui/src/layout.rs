//! Aranjament adaptiv: clasa ferestrei (telefon / tabletă / desktop), dimensiuni minime pentru atingere,
//! stilul egui pentru degete și mărimile panourilor. Funcții pure unde se poate (testabile fără fereastră).
//!
//! Unitatea este punctul egui (`pixels_per_point` × factorul de zoom ales de utilizator sunt deja incluse),
//! deci aceeași clasificare funcționează pe ecrane HiDPI și cu textul mărit.

use eframe::egui::{self, Vec2};
use std::sync::atomic::{AtomicBool, Ordering};

/// Clasa de aranjament după mărimea ferestrei.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    /// telefon / fereastră îngustă sau joasă: o singură zonă pe ecran, bară de file jos
    Compact,
    /// tabletă / fereastră mijlocie: lista de jocuri alături, jurnalul jos
    Medium,
    /// desktop / ultralat: panouri ancorate pe ambele părți, scurtături de tastatură
    Full,
}

/// Mărimi derivate din fereastră.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub class: Class,
    /// raport ≥ 2 și lățime mare (ultralat): panouri laterale mai late, tabla rămâne încadrată
    #[allow(dead_code)] // folosit la dimensionarea panourilor și în teste
    pub wide: bool,
    /// degetul a fost văzut (sau clasa implică atingere): ținte de 44 px
    pub touch: bool,
    /// latura minimă a unei ținte apăsabile (puncte)
    pub min_hit: f32,
    pub side_default: f32,
    pub side_min: f32,
    pub side_max: f32,
}

/// Ținta minimă de atingere recomandată (puncte).
pub const TOUCH_MIN: f32 = 44.0;
/// Ținta minimă cu mouse (puncte).
pub const MOUSE_MIN: f32 = 26.0;

/// Clasa pentru o fereastră de `w × h` puncte.
pub fn classify(w: f32, h: f32) -> Class {
    if w < 600.0 || h < 460.0 {
        Class::Compact
    } else if w < 1100.0 {
        Class::Medium
    } else {
        Class::Full
    }
}

pub fn metrics(size: Vec2, touch_seen: bool) -> Metrics {
    let (w, h) = (size.x.max(1.0), size.y.max(1.0));
    let class = classify(w, h);
    let wide = class == Class::Full && w / h >= 2.0 && w >= 1800.0;
    let touch = touch_seen || class != Class::Full;
    let side_default = match class {
        Class::Compact => w,
        Class::Medium => (w * 0.30).clamp(200.0, 280.0),
        Class::Full if wide => 340.0,
        Class::Full => (w * 0.20).clamp(230.0, 300.0),
    };
    let side_max = match class {
        Class::Compact => w,
        Class::Medium => (w * 0.42).max(180.0),
        Class::Full => (w * 0.33).clamp(260.0, if wide { 520.0 } else { 420.0 }),
    };
    Metrics {
        class,
        wide,
        touch,
        min_hit: if touch { TOUCH_MIN } else { MOUSE_MIN },
        side_default,
        side_min: 170.0_f32.min(side_max),
        side_max,
    }
}

static TOUCH_SEEN: AtomicBool = AtomicBool::new(false);

/// A fost văzut vreun eveniment tactil (rămâne adevărat pe toată sesiunea).
pub fn touch_seen() -> bool {
    TOUCH_SEEN.load(Ordering::Relaxed)
}

pub fn set_touch_seen(on: bool) {
    TOUCH_SEEN.store(on, Ordering::Relaxed);
}

static TOUCH_UI: AtomicBool = AtomicBool::new(false);

/// Interfața curentă are ținte de atingere (telefon / tabletă / deget văzut): cărțile și zarurile cresc.
pub fn touch_ui() -> bool {
    TOUCH_UI.load(Ordering::Relaxed)
}

/// Actualizează `touch_seen` din evenimentele cadrului.
pub fn note_input(ctx: &egui::Context) {
    if ctx.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, egui::Event::Touch { .. }))
    }) {
        set_touch_seen(true);
    }
}

/// Toleranță de atingere (puncte) în jurul unei ținte mici din tablă / scenă.
pub fn hit_slop(touch: bool) -> f32 {
    if touch {
        14.0
    } else {
        0.0
    }
}

/// Aplică mărimile minime și spațierea pentru degete. Idempotent (se apelează în fiecare cadru).
pub fn apply_style(ctx: &egui::Context, m: &Metrics) {
    let hit = m.min_hit;
    TOUCH_UI.store(m.touch, Ordering::Relaxed);
    let want_x = if m.touch { hit } else { 40.0 };
    let ls = crate::access::get().line_spacing();
    let item_y = if m.touch { 8.0 } else { 4.0 } * ls;
    let pad_y = if m.touch { 8.0 } else { 3.0 } * (1.0 + (ls - 1.0) * 0.5);
    let cur = ctx.global_style();
    if cur.spacing.interact_size == Vec2::new(want_x, hit)
        && (cur.spacing.item_spacing.y - item_y).abs() < 0.01
        && (cur.spacing.button_padding.y - pad_y).abs() < 0.01
        && cur.wrap_mode == Some(egui::TextWrapMode::Wrap)
        && (cur.spacing.icon_width - if m.touch { 26.0 } else { 14.0 }).abs() < 0.01
        && cur.interaction.selectable_labels == !m.touch
    {
        return;
    }
    drop(cur);
    ctx.global_style_mut(|s| {
        s.spacing.interact_size = Vec2::new(want_x, hit);
        s.spacing.icon_width = if m.touch { 26.0 } else { 14.0 };
        s.spacing.icon_width_inner = if m.touch { 14.0 } else { 8.0 };
        s.spacing.icon_spacing = if m.touch { 10.0 } else { 6.0 };
        s.spacing.item_spacing = Vec2::new(8.0, item_y);
        s.spacing.button_padding = Vec2::new(if m.touch { 12.0 } else { 8.0 }, pad_y);
        s.spacing.combo_height = 320.0;
        s.spacing.scroll.bar_width = if m.touch { 14.0 } else { 10.0 };
        // texte lungi (germană, finlandeză) se rup pe rânduri în loc să iasă din panou
        s.wrap_mode = Some(egui::TextWrapMode::Wrap);
        // pe ecran tactil textul selectabil fură tragerile și blochează derularea cu degetul
        s.interaction.selectable_labels = !m.touch;
        s.interaction.interact_radius = if m.touch { 10.0 } else { 5.0 };
        s.interaction.tooltip_delay = if m.touch { 0.6 } else { 0.25 };
    });
}

/// Latura pătratului tablei pentru spațiul disponibil: pe ecran îngust ocupă lățimea,
/// pe ecran lat lasă loc controalelor de sub tablă.
pub fn board_side(avail: Vec2, view_h: f32, class: Class) -> f32 {
    let w = avail.x.max(1.0);
    let by_height = match class {
        Class::Compact => view_h * 0.72,
        _ => view_h - 210.0,
    };
    by_height.clamp(240.0_f32.min(w), w.max(1.0)).min(w)
}

/// Lățimea de bază a scenei 2D (înainte de zoom).
pub fn scene_width(avail_w: f32, zoom: f32) -> f32 {
    ((avail_w - 24.0).clamp(280.0, 1100.0) * zoom.clamp(MIN_ZOOM, MAX_ZOOM)).max(200.0)
}

pub const MIN_ZOOM: f32 = 1.0;
pub const MAX_ZOOM: f32 = 3.0;

/// Pas de zoom pentru factorul interfeței (butoanele A− / A+ și Ctrl +/−).
pub fn next_ui_zoom(cur: f32, up: bool) -> f32 {
    const STEPS: [f32; 11] = [0.7, 0.8, 0.9, 1.0, 1.1, 1.25, 1.4, 1.6, 1.8, 2.0, 2.5];
    if up {
        STEPS
            .iter()
            .copied()
            .find(|s| *s > cur + 1e-3)
            .unwrap_or(2.5)
    } else {
        STEPS
            .iter()
            .rev()
            .copied()
            .find(|s| *s < cur - 1e-3)
            .unwrap_or(0.7)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_by_size() {
        assert_eq!(classify(360.0, 640.0), Class::Compact);
        assert_eq!(classify(640.0, 360.0), Class::Compact, "telefon pe lat");
        assert_eq!(classify(768.0, 1024.0), Class::Medium);
        assert_eq!(classify(1024.0, 768.0), Class::Medium);
        assert_eq!(classify(1280.0, 800.0), Class::Full);
        assert_eq!(classify(3840.0, 1600.0), Class::Full);
    }

    #[test]
    fn ultrawide_and_touch() {
        assert!(metrics(Vec2::new(3840.0, 1600.0), false).wide);
        assert!(!metrics(Vec2::new(1920.0, 1080.0), false).wide);
        assert!(metrics(Vec2::new(360.0, 640.0), false).min_hit >= TOUCH_MIN);
        assert!(metrics(Vec2::new(1920.0, 1080.0), true).min_hit >= TOUCH_MIN);
        assert!(metrics(Vec2::new(1920.0, 1080.0), false).min_hit < TOUCH_MIN);
    }

    #[test]
    fn side_panels_never_swallow_the_board() {
        for (w, h) in [
            (600.0, 800.0),
            (820.0, 1180.0),
            (1099.0, 700.0),
            (1100.0, 700.0),
            (3840.0, 1600.0),
        ] {
            let m = metrics(Vec2::new(w, h), false);
            assert!(m.side_min <= m.side_default && m.side_default <= m.side_max.max(m.side_min));
            assert!(2.0 * m.side_max < w, "{w}x{h}");
        }
    }

    #[test]
    fn board_side_fits() {
        for class in [Class::Compact, Class::Medium, Class::Full] {
            for (aw, vh) in [(344.0, 520.0), (700.0, 900.0), (2000.0, 1200.0)] {
                let s = board_side(Vec2::new(aw, vh), vh, class);
                assert!(s <= aw + 0.01 && s >= 240.0_f32.min(aw) - 0.01, "{s}");
            }
        }
    }

    #[test]
    fn ui_zoom_steps_are_monotone() {
        assert_eq!(next_ui_zoom(1.0, true), 1.1);
        assert_eq!(next_ui_zoom(1.0, false), 0.9);
        assert_eq!(next_ui_zoom(2.5, true), 2.5);
        assert_eq!(next_ui_zoom(0.7, false), 0.7);
    }
}
