//! Teste de aranjament fără fereastră: rulează aplicația egui pe o masă de mărimi de fereastră (de la un telefon
//! 360×640 până la un ultralat 3840×1600, cu DPI 1×–3×), în toate cele 27 de limbi, și verifică:
//!
//! * nicio țintă apăsabilă nu iese din fereastră pe orizontală și nu e tăiată de panoul ei;
//! * nicio țintă apăsabilă nu e sub mărimea minimă (44 pt pe tabletă / telefon / cu degetul, 26 pt cu mouse);
//! * două ținte apăsabile nu se suprapun (în afară de evantaiele de cărți egale din aceeași mână);
//! * niciun text nu e tăiat pe orizontală de panoul care îl conține;
//! * bara de file de pe telefon rămâne în fereastră; zona tablei nu e strivită.

use super::*;
use eframe::egui::{Pos2, Rect, Vec2};
use gui_i18n::Lang;
use std::sync::Mutex;

/// Testele ating stări globale (atingere, zoom 2D, plat/bogat): rulează pe rând.
static SERIAL: Mutex<()> = Mutex::new(());

/// (lățime px, înălțime px, pixels_per_point)
const SIZES: &[(f32, f32, f32)] = &[
    (360.0, 640.0, 1.0),   // telefon portret
    (412.0, 915.0, 2.0),   // telefon mare, HiDPI
    (640.0, 360.0, 1.0),   // telefon peisaj
    (768.0, 1024.0, 1.0),  // tabletă portret
    (1024.0, 768.0, 1.0),  // tabletă peisaj
    (1280.0, 800.0, 1.0),  // laptop
    (1920.0, 1080.0, 1.0), // desktop
    (2560.0, 1440.0, 1.5), // desktop HiDPI
    (3840.0, 1600.0, 1.0), // ultralat
    (3840.0, 2160.0, 2.0), // 4K HiDPI
];

struct Rig {
    ctx: egui::Context,
    app: App,
    t: f64,
}

#[derive(Debug)]
struct Frame {
    screen: Rect,
    metrics: layout::Metrics,
    widgets: Vec<egui::WidgetRect>,
    /// ținte reale (butoane, casete, liste, câmpuri de text, piese interactive), fără bare de derulare și etichete
    controls: Vec<egui::WidgetRect>,
    /// descrierea fiecărei ținte (rol + text), pentru mesaje de eroare
    names: std::collections::HashMap<egui::Id, String>,
    texts: Vec<(Rect, Rect)>, // (text bounds, clip)
    /// (text, limite) pentru mesaje de eroare
    strings: Vec<(String, Rect)>,
}

impl Rig {
    fn new(id: &str) -> Rig {
        let mut app = App::new();
        let i = app.games.iter().position(|g| g.id == id).expect(id);
        app.sel = i;
        app.restart();
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        Rig { ctx, app, t: 0.0 }
    }

    fn frame(&mut self, w: f32, h: f32, ppp: f32) -> Frame {
        let mut out = None;
        // 3 trecute: prima măsoară textele, următoarele așază panourile
        for _ in 0..3 {
            self.t += 0.1;
            let mut raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w / ppp, h / ppp))),
                time: Some(self.t),
                ..Default::default()
            };
            raw.viewports.insert(
                egui::ViewportId::ROOT,
                egui::ViewportInfo {
                    native_pixels_per_point: Some(ppp),
                    ..Default::default()
                },
            );
            let app = &mut self.app;
            let mut o = self.ctx.run_ui(raw, |ui| app.ui_impl(ui));
            o.textures_delta.clear();
            out = Some(o);
        }
        let out = out.unwrap();
        let screen = self.ctx.content_rect();
        let widgets = self.ctx.viewport(|v| {
            v.prev_pass
                .widgets
                .layers()
                .flat_map(|(_, w)| w.iter().copied())
                .collect::<Vec<_>>()
        });
        let strings: Vec<(String, Rect)> = out
            .shapes
            .iter()
            .filter_map(|cs| match &cs.shape {
                egui::epaint::Shape::Text(t) => {
                    Some((t.galley.text().to_string(), t.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect();
        // etichete selectabile (doar cu mouse): fără informație de widget, înălțime de text
        let is_label = |w: &egui::WidgetRect| w.rect.height() <= 24.5;
        let controls = self.ctx.viewport(|v| {
            use egui::Role as R;
            v.prev_pass
                .widgets
                .layers()
                .flat_map(|(_, w)| w.iter().copied())
                .filter(|w| w.sense.senses_click() && w.enabled && w.rect.is_positive())
                .filter(|w| w.layer_id.order != egui::Order::Tooltip)
                .filter(|w| match v.prev_pass.widgets.info(w.id).map(|i| i.role) {
                    Some(r) => !matches!(
                        r,
                        R::Label | R::Heading | R::ScrollBar | R::GenericContainer | R::Unknown
                    ),
                    // `ui.interact` direct (cărți, zaruri, tablă): ținte reale doar dacă nu sunt subțiri (bare de derulare)
                    None => w.rect.size().min_elem() >= 16.0 && !is_label(w),
                })
                .collect::<Vec<_>>()
        });
        let names = self.ctx.viewport(|v| {
            controls
                .iter()
                .map(|w| {
                    let n = v.prev_pass.widgets.info(w.id).map_or("?".to_string(), |i| {
                        format!("{:?} {:?}", i.role, i.label.as_deref().unwrap_or(""))
                    });
                    (w.id, n)
                })
                .collect()
        });
        let texts = out
            .shapes
            .iter()
            .filter_map(|cs| match &cs.shape {
                egui::epaint::Shape::Text(t) => Some((t.visual_bounding_rect(), cs.clip_rect)),
                _ => None,
            })
            .collect();
        Frame {
            strings,
            screen,
            metrics: layout::metrics(screen.size(), layout::touch_seen()),
            widgets,
            controls,
            names,
            texts,
        }
    }
}

impl Frame {
    /// Textul desenat în interiorul țintei (pentru diagnostic).
    fn label_of(&self, w: &egui::WidgetRect) -> String {
        let inside: Vec<&str> = self
            .strings
            .iter()
            .filter(|(_, r)| w.rect.expand(1.0).contains(r.center()))
            .map(|(t, _)| t.as_str())
            .collect();
        format!(
            "{}|{}",
            self.names.get(&w.id).map_or("", |s| s.as_str()),
            inside.join(" / ")
        )
    }
}

fn check(f: &Frame, what: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let s = f.screen.expand(0.6);
    let clicks: Vec<&egui::WidgetRect> = f.controls.iter().collect();
    for w in &clicks {
        // orizontal: în fereastră și netăiat de panou
        if w.rect.min.x < s.min.x || w.rect.max.x > s.max.x {
            bad.push(format!(
                "{what}: ținta {:?} iese din fereastră pe orizontală (ecran {:?})",
                w.rect, f.screen
            ));
        }
        if w.interact_rect.width() + 1.0 < w.rect.width() {
            bad.push(format!(
                "{what}: ținta {:?} e tăiată orizontal la {:?}",
                w.rect, w.interact_rect
            ));
        }
        // mărimea minimă (lățimea minimă nu se cere pentru casete foarte late, doar înălțimea)
        let min = f.metrics.min_hit - 0.6;
        // lățimea minimă doar pentru degete (textul scurt de pe mouse poate fi îngust)
        let min_w = if f.metrics.touch {
            0.7 * f.metrics.min_hit
        } else {
            0.0
        };
        if w.rect.height() < min || w.rect.width() < min_w {
            bad.push(format!(
                "{what}: țintă prea mică [{}] @{:.0},{:.0} {:.0}×{:.0} (minim {:.0})",
                f.label_of(w),
                w.rect.min.x,
                w.rect.min.y,
                w.rect.width(),
                w.rect.height(),
                f.metrics.min_hit
            ));
        }
    }
    // suprapuneri
    for (i, a) in clicks.iter().enumerate() {
        for b in &clicks[i + 1..] {
            if a.layer_id != b.layer_id {
                continue;
            }
            // doar părțile vizibile (partea derulată în afară e tăiată și nu apasă nimic)
            let o = a.interact_rect.intersect(b.interact_rect);
            if o.is_positive() && o.width() > 1.5 && o.height() > 1.5 {
                let same_fan = a.parent_id == b.parent_id
                    && (a.rect.size() - b.rect.size()).abs().max_elem() < 0.5;
                if !same_fan {
                    bad.push(format!(
                        "{what}: ținte suprapuse {:?} și {:?}",
                        a.rect, b.rect
                    ));
                }
            }
        }
    }
    // texte tăiate pe orizontală de panoul lor (pictura scenei are propriul clip; textul ei se verifică prin lățimea scenei)
    for (t, clip) in &f.texts {
        if !t.is_positive() {
            continue;
        }
        // câmpurile de text (o linie) derulează textul în interiorul lor: tăierea e normală
        if f.controls
            .iter()
            .any(|c| c.rect.expand(2.0).contains_rect(*clip))
        {
            continue;
        }
        let c = clip.expand(1.0);
        if t.min.x < c.min.x - 0.5 || t.max.x > c.max.x + 0.5 {
            // textul parțial în afara ecranului sau al clipului
            let inside_screen = t.min.x >= -0.5 && t.max.x <= s.max.x;
            bad.push(format!(
                "{what}: text tăiat {:?} de clip {:?} (în ecran: {inside_screen})",
                t, clip
            ));
        }
    }
    bad
}

fn report(bad: Vec<String>) {
    if !bad.is_empty() {
        let n = bad.len();
        let mut u = bad;
        u.sort();
        u.dedup();
        panic!(
            "{n} probleme de aranjament ({} distincte):\n{}",
            u.len(),
            u.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}

#[test]
fn layouts_fit_all_sizes_and_languages() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    let mut bad = Vec::new();
    for lang in Lang::ALL {
        gui_i18n::set_lang(lang);
        let mut rig = Rig::new("chess");
        for &(w, h, ppp) in SIZES {
            let f = rig.frame(w, h, ppp);
            bad.extend(check(&f, &format!("{} {w}x{h}@{ppp}", lang.code())));
        }
    }
    report(bad);
}

#[test]
fn every_tab_and_panel_state_fits() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    let mut bad = Vec::new();
    for lang in [Lang::En, Lang::De, Lang::Yi, Lang::Hy, Lang::Hu, Lang::Rmy] {
        gui_i18n::set_lang(lang);
        let mut rig = Rig::new("go");
        for &(w, h, ppp) in &[
            (360.0, 640.0, 1.0),
            (768.0, 1024.0, 1.0),
            (1280.0, 800.0, 1.0),
        ] {
            for tab in [Tab::Board, Tab::Games, Tab::Moves, Tab::Settings] {
                rig.app.tab = tab;
                for (g, l) in [
                    (None, None),
                    (Some(false), Some(true)),
                    (Some(true), Some(false)),
                ] {
                    rig.app.show_games = g;
                    rig.app.show_log = l;
                    let f = rig.frame(w, h, ppp);
                    bad.extend(check(
                        &f,
                        &format!("{} {w}x{h} {tab:?} {g:?}/{l:?}", lang.code()),
                    ));
                }
            }
        }
    }
    report(bad);
}

#[test]
fn touch_makes_desktop_targets_big() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    gui_i18n::set_lang(Lang::En);
    let mut rig = Rig::new("chess");
    layout::set_touch_seen(false);
    let mouse = rig.frame(1920.0, 1080.0, 1.0);
    assert!(mouse.metrics.min_hit < layout::TOUCH_MIN);
    layout::set_touch_seen(true);
    let touch = rig.frame(1920.0, 1080.0, 1.0);
    layout::set_touch_seen(false);
    assert!(touch.metrics.min_hit >= layout::TOUCH_MIN);
    report(check(&touch, "touch 1920x1080"));
}

#[test]
fn phone_tab_bar_and_board_area_stay_usable() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    for lang in Lang::ALL {
        gui_i18n::set_lang(lang);
        let mut rig = Rig::new("chess");
        let f = rig.frame(360.0, 640.0, 1.0);
        assert_eq!(f.metrics.class, layout::Class::Compact);
        // cele 4 file sunt vizibile și deasupra marginii de jos
        let lowest = f
            .widgets
            .iter()
            .filter(|w| w.sense.senses_click() && w.interact_rect.max.y > 540.0)
            .collect::<Vec<_>>();
        assert!(!lowest.is_empty(), "{}: nicio filă jos", lang.code());
        for w in &lowest {
            assert!(
                w.interact_rect.max.y <= 640.5,
                "{}: {:?}",
                lang.code(),
                w.rect
            );
        }
        let tabs = lowest
            .iter()
            .filter(|w| {
                w.interact_rect == w.rect && w.rect.height() >= 43.4 && w.rect.max.y > 560.0
            })
            .count();
        assert!(tabs >= 4, "{}: {tabs} file întregi", lang.code());
        // tabla ocupă lățimea
        let board = f
            .widgets
            .iter()
            .filter(|w| w.sense.senses_click() && w.rect.width() > 300.0)
            .map(|w| w.rect.width())
            .fold(0.0, f32::max);
        assert!(board >= 300.0, "{}: tabla {board}", lang.code());
    }
}

/// Câte un joc din fiecare familie de randare (tablă, cărți, zaruri, domino, scenă generică) la mărimile
/// cheie: aceleași verificări ca mai sus.
#[test]
fn every_rendering_family_fits() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    gui_i18n::set_lang(Lang::De);
    let ids: Vec<&str> = [
        "chess",
        "go",
        "backgammon",
        "blackjack",
        "poker",
        "durak",
        "domino",
        "yahtzee",
        "zarpoker",
        "scrabble",
        "monopoly",
        "catan",
        "mtg",
        "hex",
        "ludo",
        "tarot",
        "bridge",
    ]
    .into_iter()
    .filter(|id| playable().iter().any(|p| p.id == *id))
    .collect();
    assert!(ids.len() >= 8, "{ids:?}");
    let mut bad = Vec::new();
    for id in ids {
        let mut rig = Rig::new(id);
        for &(w, h, ppp) in &[
            (360.0, 640.0, 1.0),
            (768.0, 1024.0, 1.0),
            (1280.0, 800.0, 1.0),
            (3840.0, 1600.0, 1.0),
        ] {
            for dark in [true, false] {
                rig.app.dark = dark;
                let f = rig.frame(w, h, ppp);
                bad.extend(check(&f, &format!("{id} {w}x{h}")));
            }
        }
    }
    report(bad);
}

#[test]
fn flat_2d_view_is_selected_without_3d() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    gui_i18n::set_lang(Lang::En);
    let mut rig = Rig::new("blackjack");
    rig.frame(1280.0, 800.0, 1.0);
    assert!(cards_flat::is_flat(), "2D trebuie să fie plat");
}

#[test]
#[ignore]
fn dump_layout() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    gui_i18n::set_lang(Lang::En);
    let mut rig = Rig::new("go");
    let f = rig.frame(768.0, 1024.0, 1.0);
    let mut v: Vec<_> = f.controls.iter().collect();
    v.sort_by(|a, b| a.rect.min.y.total_cmp(&b.rect.min.y));
    for w in v {
        eprintln!("{:?} {:?}", w.rect, f.label_of(w));
    }
    for (t, r) in &f.strings {
        eprintln!("T {:?} {:?}", r, &t[..t.len().min(40)]);
    }
}

/// `small_button` are înălțime sub ținta minimă de atingere; în aplicație se folosesc butoane normale.
#[test]
fn no_small_buttons_in_the_app_sources() {
    for f in [
        "main.rs",
        "cards_ui.rs",
        "scene_ui.rs",
        "scene3d_ui.rs",
        "scene_fx.rs",
    ] {
        let t = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join(f),
        )
        .unwrap();
        let code = t.split("#[cfg(test)]").next().unwrap();
        assert!(
            !code.contains(".small_button("),
            "{f}: folosește un buton normal (țintă ≥ 44 pt)"
        );
    }
}
