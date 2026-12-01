//! Încadrare automată („Auto”): toate vederile (scena 2D, tabla, mâinile / cărțile, 3D, textul) se potrivesc
//! zonei disponibile și se reîncadrează la redimensionare, schimbare de DPI, joc nou și schimbare de aranjament.
//! Zoom-ul manual oprește „Auto”; butonul de resetare îl repornește. Preferința se păstrează în `gui.conf`.

use crate::access;
use crate::gui_i18n::tr;
use eframe::egui::{self, Vec2};
use std::sync::Mutex;

/// „Auto” este pornit.
pub fn on() -> bool {
    access::get().autofit
}

fn refit_id() -> egui::Id {
    egui::Id::NULL.with("ptt_autofit_refit")
}

/// Cere reîncadrarea tuturor vederilor la cadrul următor.
pub fn request_refit(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(refit_id(), true));
    ctx.request_repaint();
}

/// Consumă cererea de reîncadrare (o citește `App::center`).
pub fn take_refit(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.remove_temp::<bool>(refit_id()))
        .unwrap_or(false)
}

/// Utilizatorul a făcut zoom manual: „Auto” se oprește (până îl repornește).
pub fn manual_zoom() {
    if on() {
        access::update(|a| a.autofit = false);
    }
}

/// Comutatorul „Auto” + butonul de resetare, pe un rând (după bara de vedere 2D / 3D).
pub fn bar(ui: &mut egui::Ui) {
    let mut a = on();
    let ctx = ui.ctx().clone();
    if ui.checkbox(&mut a, tr("af_auto")).changed() {
        access::update(|s| s.autofit = a);
        if a {
            request_refit(&ctx);
        }
    }
    if ui.button(tr("af_reset")).clicked() {
        access::update(|s| s.autofit = true);
        request_refit(&ctx);
    }
}

/// Rezervă (puncte) pentru comenzile de sub tablă: rânduri de stare + câmpul de mutare + „Anulează”.
pub fn board_reserve(min_hit: f32, footer_lines: usize) -> f32 {
    3.0 * (min_hit + 8.0) + footer_lines as f32 * 20.0 + 16.0
}

/// Latura tablei încadrate: cât lasă lățimea și înălțimea disponibilă (după rezerva comenzilor).
pub fn fit_side(avail_w: f32, view_h_left: f32, reserve: f32) -> f32 {
    let w = avail_w.max(1.0);
    (view_h_left - reserve).clamp(240.0_f32.min(w), w).min(w)
}

/// Mărimea fontului monospațiat pentru textul vederii „text” astfel încât tot textul să încapă.
/// `width16` = lățimea celui mai lat rând la mărimea 16.
pub fn fit_font(width16: f32, lines: usize, avail: Vec2) -> f32 {
    let by_w = 16.0 * avail.x.max(1.0) / width16.max(1.0);
    let by_h = avail.y.max(1.0) / (lines.max(1) as f32 * 1.3);
    by_w.min(by_h).clamp(8.0, 40.0)
}

/// Semnătura situației care cere reîncadrare când se schimbă (mărime, DPI, joc, aranjament, mod de vedere).
pub fn signature(avail: Vec2, ppp: f32, game: usize, epoch: u32, mode: u8, class: u8) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    ((avail.x / 2.0).round() as i64).hash(&mut h);
    ((avail.y / 2.0).round() as i64).hash(&mut h);
    ((ppp * 100.0).round() as i64).hash(&mut h);
    (game, epoch, mode, class).hash(&mut h);
    h.finish()
}

/// Raport despre ultima vedere desenată (pentru teste): ce a ocupat și din ce spațiu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    pub kind: &'static str,
    pub content: Vec2,
    pub area: Vec2,
}

#[cfg(test)]
impl Report {
    /// Cât din dimensiunea limitativă umple conținutul (0..1+).
    pub fn fill(&self) -> f32 {
        (self.content.x / self.area.x.max(1.0)).max(self.content.y / self.area.y.max(1.0))
    }
}

static LAST: Mutex<Option<Report>> = Mutex::new(None);

pub fn report(kind: &'static str, content: Vec2, area: Vec2) {
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(Report {
        kind,
        content,
        area,
    });
}

#[cfg(test)]
pub fn take_report() -> Option<Report> {
    LAST.lock().unwrap_or_else(|e| e.into_inner()).take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_and_font_fit() {
        assert_eq!(fit_side(500.0, 700.0, 150.0), 500.0);
        assert_eq!(fit_side(900.0, 700.0, 150.0), 550.0);
        assert_eq!(fit_side(300.0, 200.0, 150.0), 240.0);
        let f = fit_font(400.0, 10, Vec2::new(800.0, 600.0));
        assert!((f - 32.0).abs() < 0.01, "{f}");
        assert_eq!(fit_font(4000.0, 3, Vec2::new(200.0, 600.0)), 8.0);
    }

    #[test]
    fn signature_changes_with_everything_that_matters() {
        let a = signature(Vec2::new(800.0, 600.0), 1.0, 3, 0, 0, 1);
        assert_eq!(a, signature(Vec2::new(800.4, 600.0), 1.0, 3, 0, 0, 1));
        for b in [
            signature(Vec2::new(820.0, 600.0), 1.0, 3, 0, 0, 1),
            signature(Vec2::new(800.0, 600.0), 2.0, 3, 0, 0, 1),
            signature(Vec2::new(800.0, 600.0), 1.0, 4, 0, 0, 1),
            signature(Vec2::new(800.0, 600.0), 1.0, 3, 1, 0, 1),
            signature(Vec2::new(800.0, 600.0), 1.0, 3, 0, 1, 1),
            signature(Vec2::new(800.0, 600.0), 1.0, 3, 0, 0, 2),
        ] {
            assert_ne!(a, b);
        }
    }
}
