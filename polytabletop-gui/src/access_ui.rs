//! Interfața accesibilității și a partajării: butoanele rapide (pictograma „acces universal” și „Partajează”),
//! panoul de accesibilitate, panoul de partajare, ajutorul de scurtături și captura PNG a tablei.
//! Toate ferestrele au ținte de cel puțin 44 pt și rămân în ecran la orice mărime.

use crate::access::{self, CbPalette, Mode};
use crate::autofit;
use crate::gui_i18n::{self, game_title, tr, trf};
use crate::share;
use crate::{layout, session, settings, App};
use eframe::egui::{self, Rect, Sense, Stroke, StrokeKind, Vec2, WidgetInfo};
use polytabletop_core::link::Kind;
use std::sync::{Arc, Mutex};

/// Latura minimă a țintelor din panouri (puncte), indiferent de clasa ferestrei.
pub const HIT: f32 = 44.0;

/// Starea ferestrelor și a exportului.
#[derive(Default)]
pub struct UiState {
    pub a11y_open: bool,
    pub share_open: bool,
    pub help_open: bool,
    pub txt_path: String,
    pub png_path: String,
    pub import: String,
    /// mesajul ultimei acțiuni de partajare
    pub status: String,
    pub png: Option<PngReq>,
}

/// Ce legătură s-a putut produce.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    /// poziția întreagă, într-o legătură de cel mult 2000 de caractere (mutări simple sau comprimate)
    Full,
    /// poziția întreagă, dar legătura depășește 2000 de caractere: se oferă și ca text / fișier
    LongLink,
    /// prea multe mutări chiar comprimate: doar sămânța
    Long,
    /// informație privată în modul „la masă”: doar pagina jocului
    Hidden,
    /// jocul nu poate fi refăcut dintr-o legătură: doar pagina jocului
    NonRep,
}

/// Captura PNG a tablei: se închide fereastra, se așteaptă un cadru curat, se cere captura, se decupează.
pub struct PngReq {
    pub path: String,
    pub rect: Rect,
    pub frames: u16,
    pub asked: bool,
    pub slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
}

fn icon_button(
    ui: &mut egui::Ui,
    id_salt: &str,
    draw: impl FnOnce(&egui::Painter, Rect, egui::Color32),
) -> egui::Response {
    let s = HIT.max(ui.spacing().interact_size.y);
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(s), Sense::click());
    let _ = id_salt;
    let vis = *ui.style().interact(&resp);
    let p = ui.painter();
    p.rect(
        rect,
        8.0,
        vis.weak_bg_fill,
        vis.bg_stroke,
        StrokeKind::Inside,
    );
    draw(p, rect, vis.fg_stroke.color);
    if resp.has_focus() {
        p.rect_stroke(
            rect.expand(2.0),
            10.0,
            ui.visuals().selection.stroke,
            StrokeKind::Middle,
        );
    }
    resp
}

/// Pictograma „acces universal”: cerc, cap, brațe, picioare.
fn universal_access(p: &egui::Painter, r: Rect, col: egui::Color32) {
    let c = r.center();
    let u = r.width().min(r.height()) / 2.0;
    let st = Stroke::new((u * 0.11).max(1.6), col);
    p.circle_stroke(c, u * 0.72, st);
    p.circle_filled(c + Vec2::new(0.0, -u * 0.40), u * 0.12, col);
    p.line_segment(
        [
            c + Vec2::new(-u * 0.40, -u * 0.17),
            c + Vec2::new(u * 0.40, -u * 0.17),
        ],
        st,
    );
    p.line_segment(
        [c + Vec2::new(0.0, -u * 0.17), c + Vec2::new(0.0, u * 0.10)],
        st,
    );
    p.line_segment(
        [
            c + Vec2::new(0.0, u * 0.10),
            c + Vec2::new(-u * 0.26, u * 0.50),
        ],
        st,
    );
    p.line_segment(
        [
            c + Vec2::new(0.0, u * 0.10),
            c + Vec2::new(u * 0.26, u * 0.50),
        ],
        st,
    );
}

/// Pictograma „partajare”: trei puncte legate.
fn share_icon(p: &egui::Painter, r: Rect, col: egui::Color32) {
    let c = r.center();
    let u = r.width().min(r.height()) / 2.0;
    let (a, b, d) = (
        c + Vec2::new(-u * 0.38, 0.0),
        c + Vec2::new(u * 0.38, -u * 0.40),
        c + Vec2::new(u * 0.38, u * 0.40),
    );
    let st = Stroke::new((u * 0.10).max(1.5), col);
    p.line_segment([a, b], st);
    p.line_segment([a, d], st);
    for q in [a, b, d] {
        p.circle_filled(q, u * 0.17, col);
    }
}

impl App {
    /// Butoanele din rândul titlului: partajare și accesibilitate (44 pt, accesibile de la tastatură).
    pub(crate) fn quick_buttons(&mut self, ui: &mut egui::Ui) {
        let r = icon_button(ui, "share", share_icon);
        r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, tr("share")));
        if r.on_hover_text(tr("share")).clicked() {
            self.ui2.share_open = !self.ui2.share_open;
        }
        let r = icon_button(ui, "a11y", universal_access);
        r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, tr("a11y")));
        if r.on_hover_text(tr("a11y")).clicked() {
            self.ui2.a11y_open = !self.ui2.a11y_open;
        }
    }

    fn panel_window(&self, ctx: &egui::Context, title: &str) -> egui::Window<'static> {
        let screen = ctx.content_rect();
        let w = (screen.width() - 16.0).clamp(160.0, 460.0);
        egui::Window::new(title.to_string())
            .collapsible(false)
            .title_bar(false)
            .resizable(false)
            .default_width(w)
            .max_width(w)
            .constrain_to(screen.shrink(4.0))
    }

    fn panel_scroll(
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        title: &str,
        open: &mut bool,
        add: impl FnOnce(&mut egui::Ui),
    ) {
        let max_h = (ctx.content_rect().height() - 90.0 - HIT).max(120.0);
        ui.spacing_mut().interact_size.y = HIT;
        ui.spacing_mut().interact_size.x = HIT;
        ui.style_mut().interaction.selectable_labels = false;
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let b = egui::Button::new(tr("close")).min_size(Vec2::new(HIT, HIT));
                if ui.add(b).clicked() {
                    *open = false;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(title).heading()).selectable(false),
                    );
                });
            });
        });
        egui::ScrollArea::vertical()
            .max_height(max_h)
            .auto_shrink([false, true])
            .show(ui, add);
    }

    /// Panoul de accesibilitate.
    pub(crate) fn a11y_window(&mut self, ctx: &egui::Context) {
        if !self.ui2.a11y_open {
            return;
        }
        let mut open = true;
        let mut help = false;
        let mut reset_view = false;
        self.panel_window(ctx, tr("a11y")).show(ctx, |ui| {
            Self::panel_scroll(ui, ctx, tr("a11y"), &mut open, |ui| {
                let mut a = access::get();
                let before = a;
                // mărimea textului (factorul interfeței; 200 % = pasul 2.0)
                ui.label(tr("text_size"));
                ui.horizontal_wrapped(|ui| {
                    let z = ctx.zoom_factor();
                    let big = Vec2::splat(HIT);
                    if ui.add(egui::Button::new("A−").min_size(big)).clicked() {
                        ctx.set_zoom_factor(layout::next_ui_zoom(z, false));
                    }
                    ui.label(format!("{:.0}%", z * 100.0));
                    if ui.add(egui::Button::new("A+").min_size(big)).clicked() {
                        ctx.set_zoom_factor(layout::next_ui_zoom(z, true));
                    }
                    for s in [1.0_f32, 2.0] {
                        let b = egui::Button::new(format!("{:.0}%", s * 100.0))
                            .selected((z - s).abs() < 0.01)
                            .min_size(big);
                        if ui.add(b).clicked() {
                            ctx.set_zoom_factor(s);
                        }
                    }
                });
                ui.separator();
                // tema
                ui.label(tr("theme"));
                ui.horizontal_wrapped(|ui| {
                    for (m, t) in [
                        (Mode::Auto, tr("a11y_auto_theme")),
                        (Mode::Light, tr("light")),
                        (Mode::Dark, tr("dark")),
                    ] {
                        if ui
                            .add(
                                egui::Button::new(t)
                                    .selected(a.mode == m)
                                    .min_size(Vec2::new(HIT, HIT)),
                            )
                            .clicked()
                        {
                            a.mode = m;
                        }
                    }
                });
                ui.checkbox(&mut a.contrast, tr("a11y_contrast"));
                ui.separator();
                // paleta pentru daltonism + modele
                ui.label(tr("a11y_palette"));
                for (p, t) in [
                    (CbPalette::Default, tr("pal_default")),
                    (CbPalette::RedGreen, tr("pal_rg")),
                    (CbPalette::BlueYellow, tr("pal_by")),
                    (CbPalette::Mono, tr("pal_mono")),
                ] {
                    ui.radio_value(&mut a.palette, p, t);
                }
                ui.checkbox(&mut a.patterns, tr("a11y_patterns"));
                ui.separator();
                ui.checkbox(&mut a.reduce_motion, tr("a11y_motion"));
                ui.checkbox(&mut a.big_focus, tr("a11y_focus"));
                ui.checkbox(&mut a.dyslexia, tr("a11y_dys"));
                ui.label(tr("a11y_spacing"));
                ui.horizontal_wrapped(|ui| {
                    for (i, k) in access::SPACING.iter().enumerate() {
                        let b = egui::Button::new(format!("{:.0}%", k * 100.0))
                            .selected(a.spacing as usize == i)
                            .min_size(Vec2::new(HIT, HIT));
                        if ui.add(b).clicked() {
                            a.spacing = i as u8;
                        }
                    }
                });
                ui.checkbox(&mut a.sticky, tr("a11y_sticky"));
                if ui.checkbox(&mut a.autofit, tr("af_auto")).changed() && a.autofit {
                    reset_view = true;
                }
                ui.separator();
                if ui
                    .add(egui::Button::new(tr("kb_title")).min_size(Vec2::new(HIT, HIT)))
                    .clicked()
                {
                    help = true;
                }
                if ui
                    .add(egui::Button::new(tr("a11y_reset")).min_size(Vec2::new(HIT, HIT)))
                    .clicked()
                {
                    a = access::Access::default();
                    ctx.set_zoom_factor(1.0);
                }
                if a != before {
                    access::update(|s| *s = a);
                    // modul de temă ales explicit se aplică imediat
                    match a.mode {
                        Mode::Dark => self.dark = true,
                        Mode::Light => self.dark = false,
                        Mode::Auto => {}
                    }
                }
            });
        });
        if reset_view {
            autofit::request_refit(ctx);
        }
        if help {
            self.ui2.help_open = true;
        }
        if !open {
            self.ui2.a11y_open = false;
        }
    }

    /// Ajutorul de scurtături de tastatură.
    pub(crate) fn help_window(&mut self, ctx: &egui::Context) {
        if !self.ui2.help_open {
            return;
        }
        let mut open = true;
        self.panel_window(ctx, tr("kb_title")).show(ctx, |ui| {
            Self::panel_scroll(ui, ctx, tr("kb_title"), &mut open, |ui| {
                let rows: [(&str, &str); 14] = [
                    ("← ↑ → ↓", tr("kb_arrows")),
                    (", .", tr("kb_prev_next")),
                    ("Enter / Space", tr("kb_select")),
                    ("Esc", tr("kb_cancel")),
                    ("Ctrl+N", tr("new_game")),
                    ("Ctrl+Z", tr("undo")),
                    ("Ctrl+S / Ctrl+O", tr("journal")),
                    ("Ctrl+H", tr("hint")),
                    ("Ctrl+T", tr("theme")),
                    ("Ctrl+B / Ctrl+J", tr("kb_panels")),
                    ("Ctrl+L", tr("share")),
                    ("Ctrl+Shift+A", tr("a11y")),
                    ("Ctrl + / Ctrl −", tr("text_size")),
                    ("F1 · F11", tr("kb_help_full")),
                ];
                for (k, d) in rows {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(k).monospace().strong());
                        ui.label(d);
                    });
                }
            });
        });
        if !open {
            self.ui2.help_open = false;
        }
    }

    /// Legătura către poziția curentă și felul ei.
    pub(crate) fn position_link_kind(&self) -> (String, Note) {
        let p = &self.games[self.sel];
        let lang = gui_i18n::lang().code();
        let Some(seed) = self.seed else {
            return (share::game_link(p.id), Note::NonRep);
        };
        // informație privată + doi jucători la același ecran: legătura ar purta împărțirea ambelor mâini
        if self.human.is_none() && session::hotseat_hides(p) {
            return (share::game_link(p.id), Note::Hidden);
        }
        match share::replay_seeded(p, seed, &self.moves) {
            Ok((mut g, _, _)) => {
                session::apply_viewer(g.as_mut(), self.human);
                if g.render() != self.game.render() {
                    return (share::game_link(p.id), Note::NonRep);
                }
                match share::position_link(p.id, lang, seed, self.human, &self.moves) {
                    Some((l, Kind::Plain | Kind::Compressed)) => (l, Note::Full),
                    Some((l, Kind::Long)) => (l, Note::LongLink),
                    Some((l, Kind::SeedOnly)) => (l, Note::Long),
                    None => (share::game_link(p.id), Note::NonRep),
                }
            }
            Err(_) => (share::game_link(p.id), Note::NonRep),
        }
    }

    /// Copiază legătura către poziție (și arată ce s-a copiat).
    pub(crate) fn copy_position_link(&mut self, ctx: &egui::Context) {
        let (link, note) = self.position_link_kind();
        ctx.copy_text(link.clone());
        self.ui2.status = match note {
            Note::Full => trf("share_copied", &[&link]),
            Note::LongLink => trf("share_longlink", &[&link.chars().count().to_string()]),
            Note::Long => tr("share_long").to_string(),
            Note::NonRep => tr("share_nonrep").to_string(),
            Note::Hidden => tr("share_hidden").to_string(),
        };
    }

    fn private_blocked(&mut self) -> bool {
        if self.handover.is_some() {
            self.ui2.status = tr("share_blocked").to_string();
            return true;
        }
        false
    }

    fn write_out(&mut self, path: &str, data: &[u8]) {
        self.ui2.status = match settings::write_atomic(std::path::Path::new(path), data) {
            Ok(()) => trf("share_saved", &[path]),
            Err(e) => trf("err_write", &[path, &e.to_string()]),
        };
    }

    /// Textul de partajat (starea așa cum o vede jucătorul + mutările + legătura).
    pub(crate) fn export_text_now(&self) -> String {
        let p = &self.games[self.sel];
        let to_move = match self.game.outcome() {
            Some(polytabletop_core::Outcome::Win(w)) => trf("wins", &[session::who(w)]),
            Some(polytabletop_core::Outcome::Draw) => tr("draw").to_string(),
            None => trf("to_move", &[session::who(self.game.to_move())]),
        };
        let (link, note) = self.position_link_kind();
        let link = if matches!(note, Note::NonRep | Note::Hidden) {
            String::new()
        } else {
            link
        };
        share::export_text(
            game_title(p.id, p.title),
            &to_move,
            &self.moves,
            &self.game.render(),
            &link,
        )
    }

    /// Încarcă o poziție dintr-o legătură: aceeași sămânță + aceleași mutări.
    pub(crate) fn open_shared(&mut self, s: &share::Shared) -> Result<(), String> {
        let idx = self
            .games
            .iter()
            .position(|g| g.id == s.id)
            .ok_or_else(|| trf("unknown_game", &[&s.id]))?;
        // informație privată + „la masă”: legătura ar purta împărțirea ambelor mâini (nu se produce și nu se citește)
        if s.human.is_none() && session::hotseat_hides(&self.games[idx]) {
            return Err(tr("share_bad_link").to_string());
        }
        let (game, check, plays) = share::replay_seeded(&self.games[idx], s.seed, &s.moves)?;
        // legăturile vechi ale GUI poartă o sumă a stării randate; cele canonice au fost verificate la citire
        if !s.canonical && s.check != 0 && check != s.check {
            return Err(tr("share_mismatch").to_string());
        }
        self.sel = idx;
        self.seed = Some(s.seed);
        self.human = s.human;
        self.game = game;
        self.log = plays
            .into_iter()
            .map(|(p, t)| format!("{}: {t}", session::who(p)))
            .collect();
        self.moves = s.moves.clone();
        self.history.clear();
        self.msg.clear();
        self.input.clear();
        self.clear_selection();
        self.path = self.default_path();
        self.epoch = self.epoch.wrapping_add(1);
        self.apply_viewer();
        self.ai_turn();
        self.maybe_handover();
        Ok(())
    }

    /// Panoul „Partajează”.
    pub(crate) fn share_window(&mut self, ctx: &egui::Context) {
        if !self.ui2.share_open {
            return;
        }
        let id = self.games[self.sel].id;
        if self.ui2.txt_path.is_empty() {
            self.ui2.txt_path = format!("polytabletop-{id}.txt");
        }
        if self.ui2.png_path.is_empty() {
            self.ui2.png_path = format!("polytabletop-{id}.png");
        }
        let mut open = true;
        self.panel_window(ctx, tr("share")).show(ctx, |ui| {
            Self::panel_scroll(ui, ctx, tr("share"), &mut open, |ui| {
                let big = |t: &str| egui::Button::new(t.to_string()).min_size(Vec2::new(HIT, HIT));
                ui.label(tr("share_note"));
                if ui.add(big(tr("share_copy_pos"))).clicked() {
                    self.copy_position_link(ctx);
                }
                if ui.add(big(tr("share_copy_game"))).clicked() {
                    let l = share::game_link(id);
                    ctx.copy_text(l.clone());
                    self.ui2.status = trf("share_copied", &[&l]);
                }
                if ui.add(big(tr("share_browser"))).clicked() {
                    self.ui2.status = match share::open_url(&share::game_link(id)) {
                        Ok(()) => String::new(),
                        Err(e) => e,
                    };
                }
                if ui.add(big(tr("share_mail"))).clicked() {
                    let p = &self.games[self.sel];
                    let (mut link, _) = self.position_link_kind();
                    // corpul unui e-mail se taie la 1500 de caractere: o legătură tăiată n-ar mai fi validă
                    if link.len() > 1400 {
                        link = share::game_link(id);
                    }
                    let url = share::mailto(
                        game_title(p.id, p.title),
                        &format!("{}\n{link}", game_title(p.id, p.title)),
                    );
                    self.ui2.status = match share::open_url(&url) {
                        Ok(()) => String::new(),
                        Err(e) => e,
                    };
                }
                ui.separator();
                ui.label(tr("share_file"));
                ui.add(
                    egui::TextEdit::singleline(&mut self.ui2.txt_path)
                        .desired_width(f32::INFINITY)
                        .min_size(Vec2::new(0.0, HIT))
                        .align(egui::Align2::LEFT_CENTER),
                );
                if ui.add(big(tr("share_txt"))).clicked() && !self.private_blocked() {
                    let text = self.export_text_now();
                    let path = self.ui2.txt_path.clone();
                    self.write_out(&path, text.as_bytes());
                }
                ui.add(
                    egui::TextEdit::singleline(&mut self.ui2.png_path)
                        .desired_width(f32::INFINITY)
                        .min_size(Vec2::new(0.0, HIT))
                        .align(egui::Align2::LEFT_CENTER),
                );
                if ui.add(big(tr("share_png"))).clicked() && !self.private_blocked() {
                    self.ui2.png = Some(PngReq {
                        path: self.ui2.png_path.clone(),
                        rect: self.main_rect,
                        frames: 0,
                        asked: false,
                        slot: Arc::new(Mutex::new(None)),
                    });
                    self.ui2.status = tr("share_png_wait").to_string();
                    ctx.request_repaint();
                }
                ui.separator();
                ui.label(tr("share_open"));
                // legătură sau întregul text exportat (conține legătura): câmp pe mai multe rânduri
                ui.add(
                    egui::TextEdit::multiline(&mut self.ui2.import)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .min_size(Vec2::new(0.0, HIT)),
                );
                if ui.add(big(tr("share_open_btn"))).clicked() {
                    let r = share::parse_link(&self.ui2.import)
                        .map_err(|e| e.message())
                        .and_then(|s| self.open_shared(&s).map(|()| s.moves.len()));
                    self.ui2.status = match r {
                        Ok(n) => trf("share_loaded", &[&n.to_string()]),
                        Err(e) => e,
                    };
                }
                if !self.ui2.status.is_empty() {
                    ui.separator();
                    ui.add(
                        egui::Label::new(self.ui2.status.clone())
                            .wrap()
                            .selectable(false),
                    );
                }
            });
        });
        if !open {
            self.ui2.share_open = false;
        }
    }

    /// Captura PNG: fereastra se ascunde, se cere captura reală a ferestrei, se decupează tabla și se scrie.
    pub(crate) fn png_step(&mut self, ctx: &egui::Context) {
        let Some(req) = self.ui2.png.as_mut() else {
            return;
        };
        // cât durează captura, panoul de partajare nu apare în imagine
        self.ui2.share_open = false;
        req.frames = req.frames.saturating_add(1);
        if !req.asked && req.frames >= 3 {
            req.asked = true;
            let slot = req.slot.clone();
            ctx.request_screenshot(move |img| {
                *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(img);
            });
        }
        ctx.request_repaint();
        let img = req.slot.lock().unwrap_or_else(|e| e.into_inner()).take();
        if req.frames > 600 && img.is_none() {
            self.ui2.png = None;
            self.ui2.share_open = true;
            self.ui2.status = tr("share_png_fail").to_string();
            return;
        }
        if let Some(img) = img {
            let (path, rect) = (req.path.clone(), req.rect);
            self.ui2.png = None;
            match share::crop_png(&img, rect, ctx.pixels_per_point()) {
                Some(png) => self.write_out(&path, &png),
                None => self.ui2.status = tr("share_png_fail").to_string(),
            }
            self.ui2.share_open = true;
        }
    }

    /// Scurtături pentru ferestre (F1, Ctrl+L, Ctrl+Shift+A).
    pub(crate) fn access_shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.ui2.help_open = !self.ui2.help_open;
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::A)) {
            self.ui2.a11y_open = !self.ui2.a11y_open;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::L)) {
            self.copy_position_link(ctx);
        }
    }
}
