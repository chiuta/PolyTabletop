//! Accesibilitate: preferințe (persistate în `gui.conf`), temă cu contrast înalt, palete pentru daltonism cu
//! modele pe piese, dyslexie / spațiere, inel de focalizare mare, mișcare redusă, mod de temă automat.
//!
//! Starea este globală (ca `scene_fx`): codul de desen o citește cu [`get`]; panoul din `access_ui.rs` o
//! modifică cu [`update`]. În teste nu se citește / scrie `gui.conf`.

use crate::settings;
use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
pub use polytabletop_scene::access::CbPalette;
use std::sync::Mutex;

/// Tema culorilor: după sistem, întunecat sau luminos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Auto,
    Dark,
    Light,
}

impl Mode {
    pub fn code(self) -> &'static str {
        match self {
            Mode::Auto => "auto",
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }
    pub fn parse(s: &str) -> Option<Mode> {
        [Mode::Auto, Mode::Dark, Mode::Light]
            .into_iter()
            .find(|m| m.code() == s.trim())
    }
}

/// Pașii spațierii liniilor (factor peste cea normală).
pub const SPACING: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Access {
    pub mode: Mode,
    pub contrast: bool,
    pub palette: CbPalette,
    /// modele (hașuri / puncte) pe piese, ca să nu depindă de culoare
    pub patterns: bool,
    pub reduce_motion: bool,
    /// inel de focalizare și cursor de tastatură mari
    pub big_focus: bool,
    /// font mai lat (DejaVu Sans) + spațiere
    pub dyslexia: bool,
    /// indice în [`SPACING`]
    pub spacing: u8,
    /// selectare apoi țintă: selecția rămâne până la alegerea țintei (nu se anulează la mutarea mouse-ului / a timpului)
    pub sticky: bool,
    /// încadrare automată (zoom) la toate vederile
    pub autofit: bool,
}

impl Default for Access {
    fn default() -> Self {
        Access {
            mode: Mode::Dark,
            contrast: false,
            palette: CbPalette::Default,
            patterns: false,
            reduce_motion: false,
            big_focus: false,
            dyslexia: false,
            spacing: 0,
            sticky: true,
            autofit: true,
        }
    }
}

impl Access {
    pub fn line_spacing(&self) -> f32 {
        SPACING[(self.spacing as usize).min(SPACING.len() - 1)]
    }

    /// Preferințele din textul `gui.conf` (chei lipsă / invalide = implicit).
    pub fn from_conf(text: &str) -> Access {
        let d = Access::default();
        let get = |k: &str| settings::get_key_from(text, k);
        let flag = |k: &str, def: bool| match get(k).as_deref() {
            Some("1") | Some("true") => true,
            Some("0") | Some("false") => false,
            _ => def,
        };
        Access {
            mode: get("a11y_mode")
                .and_then(|v| Mode::parse(&v))
                .unwrap_or(d.mode),
            contrast: flag("a11y_contrast", d.contrast),
            palette: get("a11y_palette")
                .and_then(|v| CbPalette::parse(&v))
                .unwrap_or(d.palette),
            patterns: flag("a11y_patterns", d.patterns),
            reduce_motion: flag("a11y_motion", d.reduce_motion),
            big_focus: flag("a11y_focus", d.big_focus),
            dyslexia: flag("a11y_dys", d.dyslexia),
            spacing: get("a11y_spacing")
                .and_then(|v| v.parse::<u8>().ok())
                .filter(|v| (*v as usize) < SPACING.len())
                .unwrap_or(d.spacing),
            sticky: flag("a11y_sticky", d.sticky),
            autofit: flag("autofit", d.autofit),
        }
    }

    /// Scrie în `gui.conf` doar cheile care diferă de `old`.
    fn save_diff(&self, old: &Access) {
        let b = |v: bool| if v { "1" } else { "0" };
        if self.mode != old.mode {
            settings::save_str("a11y_mode", self.mode.code());
        }
        if self.contrast != old.contrast {
            settings::save_str("a11y_contrast", b(self.contrast));
        }
        if self.palette != old.palette {
            settings::save_str("a11y_palette", self.palette.code());
        }
        if self.patterns != old.patterns {
            settings::save_str("a11y_patterns", b(self.patterns));
        }
        if self.reduce_motion != old.reduce_motion {
            settings::save_str("a11y_motion", b(self.reduce_motion));
        }
        if self.big_focus != old.big_focus {
            settings::save_str("a11y_focus", b(self.big_focus));
        }
        if self.dyslexia != old.dyslexia {
            settings::save_str("a11y_dys", b(self.dyslexia));
        }
        if self.spacing != old.spacing {
            settings::save_str("a11y_spacing", &self.spacing.to_string());
        }
        if self.sticky != old.sticky {
            settings::save_str("a11y_sticky", b(self.sticky));
        }
        if self.autofit != old.autofit {
            settings::save_str("autofit", b(self.autofit));
        }
    }
}

static CUR: Mutex<Option<Access>> = Mutex::new(None);

/// Preferințele curente (la prima citire se încarcă din `gui.conf`; în teste, implicitele).
pub fn get() -> Access {
    let mut g = CUR.lock().unwrap_or_else(|e| e.into_inner());
    *g.get_or_insert_with(|| {
        if cfg!(test) {
            Access::default()
        } else {
            settings::conf_path()
                .and_then(|p| settings::read_capped(&p))
                .map(|t| Access::from_conf(&t))
                .unwrap_or_default()
        }
    })
}

/// Modifică preferințele și salvează ce s-a schimbat (nu în teste).
pub fn update(f: impl FnOnce(&mut Access)) {
    let old = get();
    let mut new = old;
    f(&mut new);
    if new != old {
        *CUR.lock().unwrap_or_else(|e| e.into_inner()) = Some(new);
        if !cfg!(test) {
            new.save_diff(&old);
        }
    }
}

/// Înlocuiește tot (teste).
#[cfg(test)]
pub fn set_for_test(a: Access) {
    *CUR.lock().unwrap_or_else(|e| e.into_inner()) = Some(a);
}

/// Mărimea cursorului / a inelului de focalizare (puncte).
pub fn ring_width() -> f32 {
    if get().big_focus {
        5.0
    } else {
        2.5
    }
}

/// Modelul de pe o piesă (0 = fără), din culoarea ei: aceeași culoare → același model.
/// Culorile deschise rămân fără model (piesa „albă”), cele închise primesc hașuri înclinate; restul, după un cod.
pub fn pattern_for(rgb: [u8; 3]) -> u8 {
    let lum = rgb[0] as f32 * 0.3 + rgb[1] as f32 * 0.59 + rgb[2] as f32 * 0.11;
    if lum > 200.0 {
        0
    } else if lum < 60.0 {
        1
    } else {
        // 2 = linii orizontale, 3 = verticale, 4 = puncte, 5 = plus
        2 + (((rgb[0] as u32) * 7 + (rgb[1] as u32) * 13 + (rgb[2] as u32) * 29) % 4) as u8
    }
}

/// Modelul `kind` (vezi [`pattern_for`]) în discul `(c, r)`, cu cerneala cea mai vizibilă față de `fill`.
pub fn draw_pattern(p: &Painter, c: Pos2, r: f32, fill: Color32) {
    let kind = pattern_for([fill.r(), fill.g(), fill.b()]);
    if kind == 0 || r < 3.0 {
        return;
    }
    let lum = fill.r() as f32 * 0.3 + fill.g() as f32 * 0.59 + fill.b() as f32 * 0.11;
    let ink = if lum > 110.0 {
        Color32::from_black_alpha(190)
    } else {
        Color32::from_white_alpha(200)
    };
    let w = (r * 0.12).max(1.2);
    let st = Stroke::new(w, ink);
    let step = (r * 0.42).max(3.0);
    // linii paralele cu direcția `d`, decupate la cerc
    let hatch = |d: Vec2| {
        let n = Vec2::new(-d.y, d.x);
        let mut o = -r + step * 0.5;
        while o < r {
            let half = (r * r - o * o).max(0.0).sqrt();
            let m = c + n * o;
            p.line_segment([m - d * half, m + d * half], st);
            o += step;
        }
    };
    match kind {
        1 => hatch(Vec2::new(0.707, -0.707)),
        2 => hatch(Vec2::new(1.0, 0.0)),
        3 => hatch(Vec2::new(0.0, 1.0)),
        4 => {
            let mut y = -r + step * 0.6;
            while y < r {
                let mut x = -r + step * 0.6;
                while x < r {
                    if x * x + y * y <= r * r * 0.8 {
                        p.circle_filled(c + Vec2::new(x, y), w * 0.9, ink);
                    }
                    x += step;
                }
                y += step;
            }
        }
        _ => {
            hatch(Vec2::new(1.0, 0.0));
            hatch(Vec2::new(0.0, 1.0));
        }
    }
}

/// Inelul cursorului de tastatură: contur dublu (închis + deschis) ca să se vadă pe orice fundal.
pub fn cursor_ring(p: &Painter, r: Rect, rounding: f32, color: Color32) {
    let w = ring_width();
    p.rect_stroke(
        r.expand(w * 0.5),
        rounding + w,
        Stroke::new(w + 2.5, Color32::from_black_alpha(220)),
        StrokeKind::Middle,
    );
    p.rect_stroke(
        r.expand(w * 0.5),
        rounding + w,
        Stroke::new(w, color),
        StrokeKind::Middle,
    );
    p.rect_stroke(
        r.expand(w * 1.2),
        rounding + w,
        Stroke::new(1.5, Color32::WHITE),
        StrokeKind::Middle,
    );
}

/// Paleta egui a ferestrei în contrast înalt (valorile pentru [`crate::theme::palette`]).
pub fn contrast_on() -> bool {
    get().contrast
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conf_round_trip_and_garbage() {
        let a = Access::from_conf(
            "a11y_mode=light\na11y_contrast=1\na11y_palette=rg\na11y_spacing=3\nautofit=0\n",
        );
        assert_eq!(a.mode, Mode::Light);
        assert!(a.contrast && !a.autofit);
        assert_eq!(a.palette, CbPalette::RedGreen);
        assert_eq!(a.line_spacing(), 2.0);
        let g = Access::from_conf("a11y_mode=x\na11y_spacing=99\na11y_palette=\n\u{0}");
        assert_eq!(g, Access::default());
    }

    #[test]
    fn patterns_are_stable_and_distinguish_players() {
        assert_eq!(pattern_for([250, 245, 230]), 0);
        assert_eq!(pattern_for([20, 20, 20]), 1);
        assert_eq!(pattern_for([200, 40, 40]), pattern_for([200, 40, 40]));
        assert!(pattern_for([0, 114, 178]) >= 1);
    }
}
