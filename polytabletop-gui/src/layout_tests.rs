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
    /// factorul de zoom al interfeței (text 200 % = 2.0)
    zoom: f32,
    /// evenimente de tastatură pentru primul trecut al următorului cadru
    events: Vec<egui::Event>,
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
        Rig {
            ctx,
            app,
            t: 0.0,
            zoom: 1.0,
            events: Vec::new(),
        }
    }

    /// Apasă și eliberează o tastă în următorul cadru.
    fn key(&mut self, key: egui::Key) {
        self.events.push(egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
    }

    fn frame(&mut self, w: f32, h: f32, ppp: f32) -> Frame {
        let mut out = None;
        self.ctx.set_zoom_factor(self.zoom);
        // 3 trecute: prima măsoară textele, următoarele așază panourile
        for pass in 0..3 {
            self.t += 0.1;
            let z = self.zoom;
            let mut raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(w / (ppp * z), h / (ppp * z)),
                )),
                time: Some(self.t),
                ..Default::default()
            };
            if pass == 0 {
                raw.events = std::mem::take(&mut self.events);
            }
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
        "poker",
        "zarpoker",
        "scrabble",
        "ludo",
        "ludo",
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

// ───────────────────────── accesibilitate, încadrare automată, partajare ─────────────────────────

/// Restaurează preferințele implicite la ieșire (și la panică).
struct AccessGuard;

impl AccessGuard {
    fn set(f: impl FnOnce(&mut access::Access)) -> AccessGuard {
        let mut a = access::Access::default();
        f(&mut a);
        access::set_for_test(a);
        AccessGuard
    }
}

impl Drop for AccessGuard {
    fn drop(&mut self) {
        access::set_for_test(access::Access::default());
    }
}

/// Textul la 200 % și contrastul înalt: nicio țintă nu iese din fereastră, nu e tăiată și nu e prea mică.
#[test]
fn text_200_and_high_contrast_fit_every_size() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    let _a = AccessGuard::set(|a| {
        a.contrast = true;
        a.dyslexia = true;
        a.big_focus = true;
    });
    let mut bad = Vec::new();
    for lang in [Lang::En, Lang::De, Lang::Hu, Lang::Yi, Lang::Hy, Lang::Fr] {
        gui_i18n::set_lang(lang);
        for id in ["chess", "blackjack", "ludo"] {
            let mut rig = Rig::new(id);
            rig.zoom = 2.0;
            for &(w, h, ppp) in SIZES {
                // sub ~170 pt logici (după 200 %) nu există ecrane reale: 44 pt + margini nu mai încap
                if w / ppp / rig.zoom < 170.0 {
                    continue;
                }
                for dark in [true, false] {
                    rig.app.dark = dark;
                    let f = rig.frame(w, h, ppp);
                    bad.extend(check(
                        &f,
                        &format!("{} {id} {w}x{h}@{ppp} 200% HC", lang.code()),
                    ));
                }
            }
        }
    }
    report(bad);
}

/// Panourile de accesibilitate și de partajare: butonul de 44 pt e la îndemână și toate țintele panoului sunt ≥ 44 pt
/// și rămân în fereastră, în orice mărime și limbă.
#[test]
fn accessibility_and_share_panels_are_reachable_and_big() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    let mut bad = Vec::new();
    for lang in [Lang::En, Lang::De, Lang::Yi, Lang::Hy, Lang::Hu] {
        gui_i18n::set_lang(lang);
        for zoom in [1.0, 2.0] {
            let mut rig = Rig::new("chess");
            rig.zoom = zoom;
            for &(w, h, ppp) in SIZES {
                if w / ppp / zoom < 170.0 {
                    continue; // ecrane ireale la 200 %
                }
                // butonul „Accesibilitate” din rândul titlului
                rig.app.ui2.a11y_open = false;
                rig.app.ui2.share_open = false;
                let f = rig.frame(w, h, ppp);
                // cele două pictograme (partajare, accesibilitate) au exact 44 × 44 pt
                let icons = f
                    .controls
                    .iter()
                    .filter(|c| {
                        (c.rect.width() - 44.0).abs() < 0.6 && (c.rect.height() - 44.0).abs() < 0.6
                    })
                    .count();
                if icons < 2 {
                    bad.push(format!(
                        "{} {w}x{h} z{zoom}: {icons} butoane de 44 pt în rândul titlului",
                        lang.code()
                    ));
                }
                // panourile deschise
                for (a11y, share, help) in [
                    (true, false, false),
                    (false, true, false),
                    (false, false, true),
                ] {
                    rig.app.ui2.a11y_open = a11y;
                    rig.app.ui2.share_open = share;
                    rig.app.ui2.help_open = help;
                    let f = rig.frame(w, h, ppp);
                    let what = format!(
                        "{} {w}x{h}@{ppp} z{zoom} a11y={a11y} share={share} help={help}",
                        lang.code()
                    );
                    bad.extend(check(&f, &what));
                    let mut seen = 0;
                    let close = gui_i18n::tr("close");
                    let win = f
                        .controls
                        .iter()
                        .find(|c| c.rect.height() > 40.0 && f.label_of(c).ends_with(close))
                        .map(|c| c.layer_id);
                    if win.is_none() {
                        bad.push(format!("{what}: fără buton de închidere"));
                    }
                    for c in f.controls.iter().filter(|c| Some(c.layer_id) == win) {
                        seen += 1;
                        if c.rect.height() < 43.4 {
                            bad.push(format!(
                                "{what}: țintă din panou sub 44 pt: {} {:?}",
                                f.label_of(c),
                                c.rect
                            ));
                        }
                        if !f.screen.expand(0.6).contains_rect(c.rect)
                            && c.interact_rect.is_positive()
                        {
                            // derularea verticală a panoului poate ascunde ținte, dar nu pe orizontală
                            if c.rect.min.x < -0.6 || c.rect.max.x > f.screen.max.x + 0.6 {
                                bad.push(format!("{what}: țintă în afara ferestrei {:?}", c.rect));
                            }
                        }
                    }
                    if seen < 3 && !help {
                        bad.push(format!("{what}: panoul nu are ținte ({seen})"));
                    }
                }
            }
        }
    }
    report(bad);
}

/// „Auto”: pentru toate jocurile și patru mărimi, vederea principală umple cel puțin 72 % din dimensiunea
/// limitativă a spațiului ei și nu îl depășește.
#[test]
fn auto_fit_fills_the_viewport_for_every_game() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    gui_i18n::set_lang(Lang::En);
    let _a = AccessGuard::set(|_| {});
    let n = playable().len();
    assert!(n >= 1000, "{n} jocuri");
    let mut bad = Vec::new();
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    for &(w, h, ppp) in &[
        (360.0, 640.0, 1.0),
        (768.0, 1024.0, 1.0),
        (1280.0, 800.0, 1.0),
        (1920.0, 1080.0, 1.0),
    ] {
        let mut rig = Rig::new("chess");
        for i in 0..n {
            rig.app.sel = i;
            rig.app.restart();
            let id = rig.app.games[i].id;
            let _ = autofit::take_report();
            rig.frame(w, h, ppp);
            match autofit::take_report() {
                None => bad.push(format!("{id} {w}x{h}: fără raport de încadrare")),
                Some(r) => {
                    *kinds.entry(r.kind).or_default() += 1;
                    if r.fill() < 0.72 {
                        bad.push(format!(
                            "{id} {w}x{h}: {} umple {:.0} % ({:?} din {:?})",
                            r.kind,
                            r.fill() * 100.0,
                            r.content,
                            r.area
                        ));
                    }
                    if r.content.x > r.area.x * 1.02 + 1.0 || r.content.y > r.area.y * 1.02 + 1.0 {
                        bad.push(format!(
                            "{id} {w}x{h}: {} depășește spațiul ({:?} din {:?})",
                            r.kind, r.content, r.area
                        ));
                    }
                }
            }
        }
    }
    eprintln!("vederi: {kinds:?}");
    assert!(kinds.len() >= 2, "{kinds:?}");
    report(bad);
}

/// Redimensionarea și schimbarea DPI-ului reîncadrează; zoom-ul manual oprește „Auto”, resetarea îl repornește.
#[test]
fn auto_fit_follows_resize_and_manual_zoom_turns_it_off() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    gui_i18n::set_lang(Lang::En);
    let _a = AccessGuard::set(|_| {});
    for id in ["chess", "blackjack", "ludo", "poker"] {
        let mut rig = Rig::new(id);
        let mut areas = Vec::new();
        for &(w, h, ppp) in &[
            (1280.0, 800.0, 1.0),
            (900.0, 1000.0, 1.0),
            (1280.0, 800.0, 2.0),
            (1600.0, 700.0, 1.0),
        ] {
            let _ = autofit::take_report();
            rig.frame(w, h, ppp);
            let r = autofit::take_report().expect(id);
            assert!(r.fill() >= 0.72, "{id} {w}x{h}@{ppp}: {:?}", r);
            areas.push(r.area);
        }
        assert!(
            areas
                .windows(2)
                .any(|p| (p[0] - p[1]).abs().max_elem() > 5.0),
            "{id}: spațiul nu s-a schimbat {areas:?}"
        );
    }
    assert!(autofit::on());
    autofit::manual_zoom();
    assert!(!autofit::on(), "zoom manual => Auto oprit");
    access::update(|a| a.autofit = true);
    assert!(autofit::on());
}

/// Fără „Auto” scena păstrează comportamentul de dinainte (zoom manual, lățime limitată).
#[test]
fn manual_zoom_mode_still_lays_out() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    gui_i18n::set_lang(Lang::De);
    let _a = AccessGuard::set(|a| a.autofit = false);
    let mut bad = Vec::new();
    for id in ["chess", "blackjack", "ludo"] {
        let mut rig = Rig::new(id);
        for &(w, h, ppp) in SIZES {
            let f = rig.frame(w, h, ppp);
            bad.extend(check(&f, &format!("manual {id} {w}x{h}")));
        }
    }
    report(bad);
}

/// Jocul de la tastatură: săgeți + Enter aleg o piesă și destinația ei.
#[test]
fn keyboard_only_play_makes_a_move() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    layout::set_touch_seen(false);
    gui_i18n::set_lang(Lang::En);
    let _a = AccessGuard::set(|_| {});
    for id in ["chess", "go", "connect4", "blackjack", "ludo"] {
        if !playable().iter().any(|p| p.id == id) {
            continue;
        }
        let mut rig = Rig::new(id);
        rig.app.human = Some(polytabletop_core::Player::One);
        rig.app.restart();
        rig.frame(1280.0, 800.0, 1.0);
        // jocurile cu zaruri pot începe fără nicio mutare de ales (zar aruncat la întâmplare): se reia
        for _ in 0..30 {
            if !rig.app.game.legal_moves().is_empty() {
                break;
            }
            rig.app.restart();
            rig.frame(1280.0, 800.0, 1.0);
        }
        let mut guard = 0;
        // până se joacă o mutare: o săgeată mută cursorul, Enter selectează
        while rig.app.moves.is_empty() && guard < 8 {
            rig.key(egui::Key::ArrowRight);
            rig.frame(1280.0, 800.0, 1.0);
            assert!(
                rig.app.kb.is_some() || rig.app.kb_move.is_some(),
                "{id}: săgeata nu a pus cursorul (it {guard} legale {} pick {:?} mutare: {:?}, om: {:?}, rezultat: {:?}, tab {:?}, wants_kb {})",
                rig.app.game.legal_moves().len(),
                rig.app.pick,
                rig.app.game.to_move(),
                rig.app.human,
                rig.app.game.outcome(),
                rig.app.tab,
                rig.ctx.egui_wants_keyboard_input()
            );
            rig.key(egui::Key::Enter);
            rig.frame(1280.0, 800.0, 1.0);
            if rig.app.moves.is_empty() && !rig.app.pick.is_empty() {
                // piesa e aleasă: destinația cu săgeată în sus / dreapta
                for k in [
                    egui::Key::ArrowUp,
                    egui::Key::ArrowRight,
                    egui::Key::ArrowDown,
                    egui::Key::ArrowLeft,
                ] {
                    rig.key(k);
                    rig.frame(1280.0, 800.0, 1.0);
                    rig.key(egui::Key::Enter);
                    rig.frame(1280.0, 800.0, 1.0);
                    if !rig.app.moves.is_empty() {
                        break;
                    }
                }
            }
            guard += 1;
        }
        assert!(
            !rig.app.moves.is_empty(),
            "{id}: nicio mutare de la tastatură"
        );
    }
}

/// „Selecția rămâne”: un clic fără sens nu anulează piesa aleasă; Esc / al doilea clic pe ea o anulează.
#[test]
fn sticky_selection_survives_a_stray_click() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    gui_i18n::set_lang(Lang::En);
    let mut rig = Rig::new("chess");
    rig.app.human = Some(polytabletop_core::Player::One);
    rig.app.restart();
    let legal = rig.app.game.legal_moves();
    let _a = AccessGuard::set(|a| a.sticky = true);
    rig.app.on_click(&legal, "e2");
    assert_eq!(rig.app.pick, vec!["e2".to_string()]);
    rig.app.on_click(&legal, "a8"); // fără sens
    assert_eq!(rig.app.pick, vec!["e2".to_string()], "selecția s-a păstrat");
    rig.app.on_click(&legal, "e2"); // din nou aceeași piesă: anulare
    assert!(rig.app.pick.is_empty());
    let _b = AccessGuard::set(|a| a.sticky = false);
    rig.app.on_click(&legal, "e2");
    rig.app.on_click(&legal, "a8");
    assert!(rig.app.pick.is_empty(), "fără „rămâne”: se anulează");
}

/// Legătura de poziție reface exact aceeași poziție, pentru toate jocurile (după câteva mutări).
#[test]
fn share_link_restores_the_identical_position_for_every_game() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    gui_i18n::set_lang(Lang::En);
    let n = playable().len();
    let mut rig = Rig::new("chess");
    let mut bad = Vec::new();
    let (mut full, mut other, mut hidden) = (0, 0, 0);
    for i in 0..n {
        rig.app.sel = i;
        rig.app.human = None; // ambii jucători: mutările le facem noi
        rig.app.restart();
        let id = rig.app.games[i].id;
        for _ in 0..6 {
            let legal = rig.app.game.legal_moves();
            let Some(m) = legal.first().cloned() else {
                break;
            };
            if rig.app.game.outcome().is_some() {
                break;
            }
            let before = rig.app.moves.len();
            rig.app.try_move(&m);
            if rig.app.moves.len() == before {
                break;
            }
            rig.app.handover = None;
        }
        let (link, note) = rig.app.position_link_kind();
        // informație privată + doi jucători la același ecran: doar legătura jocului (SHARE_LINKS.md, secțiunea 7)
        if session::hotseat_hides(&rig.app.games[i]) {
            if note != access_ui::Note::Hidden || link != share::game_link(id) {
                bad.push(format!(
                    "{id}: informație privată în „la masă”, legătura: {link}"
                ));
            }
            hidden += 1;
            continue;
        }
        if note != access_ui::Note::Full {
            other += 1;
            bad.push(format!(
                "{id}: fără legătură de poziție ({note:?}), {} mutări",
                rig.app.moves.len()
            ));
            continue;
        }
        full += 1;
        let shared = match share::parse_link(&link) {
            Ok(s) => s,
            Err(_) => {
                bad.push(format!("{id}: legătura nu se citește: {link}"));
                continue;
            }
        };
        let mut other_app = App::new();
        match other_app.open_shared(&shared) {
            Ok(()) => {
                let same = other_app.games[other_app.sel].id == id
                    && other_app.moves == rig.app.moves
                    && other_app.game.render() == rig.app.game.render()
                    && other_app.game.to_move() == rig.app.game.to_move();
                if !same {
                    bad.push(format!("{id}: poziția refăcută diferă"));
                }
            }
            Err(e) => bad.push(format!("{id}: {e}")),
        }
    }
    eprintln!("legături complete: {full}, altfel: {other}, informație privată: {hidden}");
    assert!(
        full * 100 >= (n - hidden) * 90,
        "prea puține jocuri reproductibile: {full}/{}",
        n - hidden
    );
    report(bad);
}

/// Legăturile făcute de playerul web (vectorii de aur din `tools/share/vectors.json`, citiți și de testele Rust / JavaScript ale codecului)
/// se deschid în aplicație: aceeași poziție, din toate formele (fragment, pagina jocului, comprimat de browser sau de Rust).
#[test]
fn web_links_open_in_the_app() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    gui_i18n::set_lang(Lang::En);
    let text = include_str!("../../tools/share/vectors.json");
    let field = |line: &str, key: &str| -> Option<String> {
        let k = format!("\"{key}\":\"");
        let i = line.find(&k)? + k.len();
        Some(line[i..i + line[i..].find('"')?].to_string())
    };
    let (mut opened, mut refused) = (0, 0);
    for line in text.lines().filter(|l| l.contains("\"engine\":true")) {
        let name = field(line, "name").unwrap();
        let plain = share::parse_link(&field(line, "plain").unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for key in ["game_page", "compressed_rust", "compressed_js"] {
            let other = share::parse_link(&field(line, key).unwrap())
                .unwrap_or_else(|e| panic!("{name} {key}: {e:?}"));
            assert_eq!(other, plain, "{name} {key}");
        }
        let mut app = App::new();
        let idx = app
            .games
            .iter()
            .position(|g| g.id == plain.id)
            .unwrap_or_else(|| panic!("{name}: no game {}", plain.id));
        if plain.human.is_none() && session::hotseat_hides(&app.games[idx]) {
            assert!(
                app.open_shared(&plain).is_err(),
                "{name}: private hands in hot-seat are refused"
            );
            refused += 1;
            continue;
        }
        app.open_shared(&plain)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            (app.moves.clone(), app.seed, app.human),
            (plain.moves.clone(), Some(plain.seed), plain.human),
            "{name}"
        );
        // the app writes the same position back: its own link restores the same moves
        let (l, note) = app.position_link_kind();
        if note == access_ui::Note::Full {
            assert_eq!(share::parse_link(&l).unwrap().moves, plain.moves, "{name}");
        }
        opened += 1;
    }
    assert!(opened >= 8, "{opened} opened, {refused} refused");
    // a link altered after it was made is refused with its own message
    let l = share::position_link(
        "nim",
        "ro",
        5,
        Some(polytabletop_core::Player::One),
        &["d6".to_string()],
    )
    .unwrap()
    .0;
    assert_eq!(
        share::parse_link(&l.replacen("d6", "d5", 1)),
        Err(share::BadLink::Tampered)
    );
    assert_eq!(
        share::BadLink::Tampered.message(),
        gui_i18n::tr("share_tampered")
    );
}
