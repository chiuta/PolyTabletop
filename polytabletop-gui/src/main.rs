//! PolyTabletop GUI: o fereastră egui peste aceleași jocuri `GameObj` ca în CLI.
//!
//! * meniu pe categorii cu căutare;
//! * tablă grafică (Painter) pentru 16 jocuri abstracte, mutări prin click;
//! * „la masă”: respectă `set_viewer` + ecran de predare între mutări (mâini ascunse);
//! * mutări speciale/forțate ca butoane mari;
//! * salvare/încărcare jurnal (replay unde jocul e determinist);
//! * temă clară/întunecată;
//! * 8 limbi (`--lang CODE`, `POLYTABLETOP_LANG`, `LANG`; selector în bara de sus);
//! * `--selftest`: verificări headless.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod access;
mod access_ui;
mod autofit;
mod board;
mod capture;
mod cards;
mod cards_flat;
mod cards_ui;
mod compose;
mod draw;
mod gui_i18n;
mod journal;
mod kbd;
mod layout;
#[cfg(test)]
mod layout_tests;
mod markers;
mod menu;
mod scene3d_ui;
mod scene_fx;
mod scene_ui;
mod selftest;
mod session;
mod settings;
mod share;
mod theme;
mod update_ui;

use board::{kind_of, last_cells, layout, Board};
use compose::Click;
use draw::Theme;
use eframe::egui;
use gui_i18n::{category_title, game_rules, game_title, tr, trf, Lang, APP_NAME};
use journal::Journal;
use polytabletop_core::ai::Level;
use polytabletop_core::{rng::Rng, GameObj, Outcome, Player};
use polytabletop_games::{playable, Playable};
use session::{who, History};

/// Fila vizibilă pe ecran îngust (telefon): o singură zonă la un moment dat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Board,
    Games,
    Moves,
    Settings,
}

/// Zoom + deplasare a tablei desenate (ciupire / două degete / Ctrl+rotiță).
#[derive(Clone, Copy, Debug)]
struct BoardView {
    zoom: f32,
    pan: egui::Vec2,
}

impl Default for BoardView {
    fn default() -> Self {
        BoardView {
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
        }
    }
}

/// Urmărește mărimea ferestrei ca să o salvăm (după ce s-a oprit din redimensionat).
#[derive(Default)]
struct WinTrack {
    last: Option<(f32, f32)>,
    since: f64,
    saved: Option<(f32, f32)>,
}

pub(crate) struct App {
    games: Vec<Playable>,
    sel: usize,
    game: Box<dyn GameObj>,
    human: Option<Player>, // None = ambele (hot-seat)
    input: String,
    log: Vec<String>,
    moves: Vec<String>,
    rng: Rng,
    msg: String,
    info: String,
    query: String,
    dark: bool,
    pick: Vec<String>,
    choices: Vec<String>,
    path: String,
    /// „la masă” cu informație ascunsă: ecranul de predare către acest jucător
    handover: Option<Player>,
    /// stări dinaintea mutărilor omului, pentru „Anulează mutarea”
    history: History,
    title: String,
    /// nivelul AI (doar în sesiune)
    level: polytabletop_core::ai::Level,
    tab: Tab,
    /// `None` = implicit după clasa ferestrei
    show_games: Option<bool>,
    show_log: Option<bool>,
    /// înălțimea zonei centrale vizibile și vârful ei (pentru dimensionarea tablei în zona derulabilă)
    view_h: f32,
    top_y: f32,
    board_view: BoardView,
    win: WinTrack,
    zoom_saved: f32,
    zoom_reset: bool,
    /// sămânța partidei curente (pentru legătura de poziție)
    seed: Option<u64>,
    /// crește la fiecare partidă nouă / poziție încărcată (declanșează reîncadrarea)
    epoch: u32,
    ui2: access_ui::UiState,
    /// zona principală desenată (tabla / scena), pentru captura PNG
    main_rect: egui::Rect,
    fit_sig: u64,
    /// cursorul de tastatură: indice de celulă / zonă clicabilă
    kb: Option<usize>,
    /// cursorul de tastatură pe lista mutărilor legale (cărți, zaruri, text)
    kb_move: Option<usize>,
    /// butonul „Caută versiune nouă” și răspunsul lui
    update_check: update_ui::UpdateCheck,
}

impl App {
    fn new() -> Self {
        let games = playable();
        let seed = share::new_seed();
        let game = share::make_seeded(&games[0], seed);
        let mut a = App {
            games,
            sel: 0,
            game,
            human: Some(Player::One),
            input: String::new(),
            log: Vec::new(),
            moves: Vec::new(),
            rng: Rng::from_clock(),
            msg: String::new(),
            info: String::new(),
            query: String::new(),
            dark: true,
            pick: Vec::new(),
            choices: Vec::new(),
            path: String::new(),
            handover: None,
            history: History::default(),
            title: String::new(),
            level: polytabletop_core::ai::level(),
            tab: Tab::Board,
            show_games: None,
            show_log: None,
            view_h: 600.0,
            top_y: 0.0,
            board_view: BoardView::default(),
            win: WinTrack::default(),
            zoom_saved: 1.0,
            zoom_reset: false,
            seed: Some(seed),
            epoch: 0,
            ui2: Default::default(),
            main_rect: egui::Rect::NOTHING,
            fit_sig: 0,
            kb: None,
            kb_move: None,
            update_check: Default::default(),
        };
        a.apply_viewer();
        a.path = a.default_path();
        a
    }

    fn default_path(&self) -> String {
        format!("polytabletop-jurnal-{}.txt", self.games[self.sel].id)
    }

    fn apply_viewer(&mut self) {
        session::apply_viewer(self.game.as_mut(), self.human);
    }

    /// După o mutare: dacă urmează celălalt om la același ecran și jocul are
    /// mâini ascunse, arată ecranul de predare în loc de tablă.
    fn maybe_handover(&mut self) {
        self.handover = if self.game.outcome().is_none()
            && session::needs_handover(&self.games[self.sel], self.human)
        {
            Some(self.game.to_move())
        } else {
            None
        };
    }

    fn clear_selection(&mut self) {
        self.pick.clear();
        self.choices.clear();
    }

    fn restart(&mut self) {
        self.board_view = BoardView::default();
        self.zoom_reset = true;
        let seed = share::new_seed();
        self.seed = Some(seed);
        self.epoch = self.epoch.wrapping_add(1);
        self.kb = None;
        self.kb_move = None;
        self.game = share::make_seeded(&self.games[self.sel], seed);
        self.apply_viewer();
        self.handover = None;
        self.history.clear();
        self.log.clear();
        self.moves.clear();
        self.msg.clear();
        self.info.clear();
        self.input.clear();
        self.clear_selection();
        self.path = self.default_path();
        self.ai_turn();
    }

    fn ai_turn(&mut self) {
        while self.game.outcome().is_none() {
            let me = self.game.to_move();
            if self.human.is_none() || self.human == Some(me) {
                break;
            }
            match self.game.ai_move(self.rng.next_u64()) {
                Some(m) => {
                    if let Ok(t) = self.game.play(&m) {
                        self.log
                            .push(format!("{} ({}): {t}", who(me), tr("cpu_tag")));
                        self.moves.push(t);
                    } else {
                        break;
                    }
                }
                None => break,
            }
        }
    }

    fn try_move(&mut self, text: &str) {
        let me = self.game.to_move();
        let before = self.game.clone_box();
        match self.game.play(text) {
            Ok(m) => {
                self.history
                    .push(before.as_ref(), self.log.len(), self.moves.len());
                self.msg.clear();
                self.log.push(format!("{}: {m}", who(me)));
                self.moves.push(m);
                self.input.clear();
                self.kb = None;
                self.kb_move = None;
                self.clear_selection();
                self.ai_turn();
                self.maybe_handover();
            }
            Err(e) => self.msg = e,
        }
    }

    /// Revine la starea de dinaintea ultimei mutări a omului (inclusiv răspunsul calculatorului).
    fn undo(&mut self) {
        let Some(s) = self.history.pop() else { return };
        self.game = s.game;
        self.log.truncate(s.log);
        self.moves.truncate(s.moves);
        self.msg.clear();
        self.input.clear();
        self.clear_selection();
        self.info = tr("undone").into();
        self.ai_turn();
        self.maybe_handover();
    }

    fn my_turn(&self) -> bool {
        self.game.outcome().is_none()
            && (self.human.is_none() || self.human == Some(self.game.to_move()))
    }

    fn kind(&self) -> Option<board::Kind> {
        kind_of(self.games[self.sel].id)
    }

    fn on_click(&mut self, legal: &[String], name: &str) {
        match compose::click_k(self.kind(), legal, &self.pick, name) {
            Click::Play(m) => self.try_move(&m),
            Click::Choose(c) => {
                self.pick.push(name.to_string());
                self.choices = c;
            }
            Click::Pending { sel, .. } => {
                self.pick = sel;
                self.choices.clear();
            }
            Click::Reset => self.reset_or_keep(name),
        }
    }

    /// Un clic fără sens: anulează selecția, sau o păstrează dacă „selecția rămâne” e pornită
    /// (apăsarea din nou pe ultima piesă aleasă o anulează oricum).
    fn reset_or_keep(&mut self, name: &str) {
        if access::get().sticky
            && !self.pick.is_empty()
            && self.pick.last().map(String::as_str) != Some(name)
        {
            return;
        }
        self.clear_selection();
    }

    fn save(&mut self) {
        let p = &self.games[self.sel];
        let j = session::make_journal(p, self.human, &self.moves, &self.log, self.game.as_ref());
        let replay = j.replay;
        match settings::write_atomic(std::path::Path::new(&self.path), j.to_text().as_bytes()) {
            Ok(()) => {
                self.info = trf(
                    "saved",
                    &[
                        &self.path,
                        &self.moves.len().to_string(),
                        if replay { "" } else { tr("saved_text_only") },
                    ],
                )
            }
            Err(e) => self.msg = trf("err_write", &[&self.path, &e.to_string()]),
        }
    }

    fn load(&mut self) {
        let text = match journal::read_capped(std::path::Path::new(&self.path)) {
            Ok(t) => t,
            Err(e) => {
                self.msg = trf("err_read", &[&self.path, &e]);
                return;
            }
        };
        let r =
            Journal::parse(&text).and_then(|j| session::replay(&self.games, &j).map(|r| (j, r)));
        match r {
            Ok((j, r)) => {
                self.sel = r.idx;
                self.game = r.game;
                self.seed = Some(share::new_seed());
                self.epoch = self.epoch.wrapping_add(1);
                self.human = r.human;
                self.log = r.log;
                self.moves = j.moves;
                self.history.clear();
                self.msg.clear();
                self.input.clear();
                self.clear_selection();
                self.info = trf("loaded", &[&self.moves.len().to_string()]);
                self.apply_viewer();
                self.ai_turn();
                self.maybe_handover();
            }
            Err(e) => self.msg = e,
        }
    }

    /// Selectorul de limbă și nivelul AI (nume native); se rup pe rânduri când nu încap.
    fn lang_level(&mut self, ui: &mut egui::Ui) {
        let w = (ui.available_width() - 12.0).clamp(90.0, 170.0);
        ui.label(tr("language"));
        let cur = gui_i18n::lang();
        egui::ComboBox::from_id_salt("lang")
            .width(w)
            .selected_text(cur.native_display())
            .show_ui(ui, |ui| {
                for l in Lang::ALL {
                    if ui.selectable_label(l == cur, l.native_display()).clicked() {
                        gui_i18n::set_lang(l);
                        settings::save_lang(l);
                    }
                }
            });
        ui.label(tr("ai_level"));
        let name = |l: Level| match l {
            Level::Easy => tr("level_easy"),
            Level::Normal => tr("level_normal"),
            Level::Hard => tr("level_hard"),
            Level::Expert => tr("level_expert"),
        };
        egui::ComboBox::from_id_salt("level")
            .width(w)
            .selected_text(name(self.level))
            .show_ui(ui, |ui| {
                for l in [Level::Easy, Level::Normal, Level::Hard, Level::Expert] {
                    if ui.selectable_label(l == self.level, name(l)).clicked() {
                        self.level = l;
                        polytabletop_core::ai::set_level(l);
                    }
                }
            });
    }

    /// Bara de sus (tabletă / desktop): comutatoare de panouri + limbă + nivel.
    fn menu_bar(&mut self, ui: &mut egui::Ui, m: &layout::Metrics) {
        ui.horizontal_wrapped(|ui| {
            let g = self.games_shown(m);
            if ui.selectable_label(g, tr("games")).clicked() {
                self.show_games = Some(!g);
            }
            let l = self.log_shown(m);
            if ui.selectable_label(l, tr("moves")).clicked() {
                self.show_log = Some(!l);
            }
            ui.separator();
            self.lang_level(ui);
        });
    }

    fn games_shown(&self, _m: &layout::Metrics) -> bool {
        self.show_games.unwrap_or(true)
    }

    fn log_shown(&self, m: &layout::Metrics) -> bool {
        self.show_log.unwrap_or(m.class == layout::Class::Full)
    }

    /// Lista de jocuri pe categorii, cu căutare. Întoarce jocul ales.
    fn games_list(&mut self, ui: &mut egui::Ui, max_h: f32) -> Option<usize> {
        ui.heading(tr("games"));
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text(tr("search_hint"))
                .desired_width(f32::INFINITY),
        );
        let items: Vec<(&str, &str, &str)> = self
            .games
            .iter()
            .map(|g| (g.id, game_title(g.id, g.title), g.category))
            .collect();
        let groups = menu::groups(&items, &self.query);
        let searching = !self.query.trim().is_empty();
        let mut pick = None;
        if groups.is_empty() {
            ui.label(tr("no_games"));
        }
        // lista are înălțime proprie: comenzile de dedesubt rămân la îndemână
        egui::ScrollArea::vertical()
            .id_salt("games-list")
            .max_height(max_h.max(160.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (cat, idx) in &groups {
                    let has_sel = idx.contains(&self.sel);
                    egui::CollapsingHeader::new(format!("{} ({})", category_title(cat), idx.len()))
                        .id_salt(format!("cat-{cat}"))
                        .default_open(has_sel)
                        .open(if searching { Some(true) } else { None })
                        .show(ui, |ui| {
                            for &i in idx {
                                if ui
                                    .selectable_label(
                                        self.sel == i,
                                        game_title(self.games[i].id, self.games[i].title),
                                    )
                                    .clicked()
                                {
                                    pick = Some(i);
                                }
                            }
                        });
                }
            });
        pick
    }

    /// „Joacă ca” + joc nou.
    fn play_as(&mut self, ui: &mut egui::Ui) {
        ui.label(tr("play_as"));
        let mut changed = false;
        changed |= ui
            .radio_value(&mut self.human, Some(Player::One), who(Player::One))
            .changed();
        changed |= ui
            .radio_value(&mut self.human, Some(Player::Two), who(Player::Two))
            .changed();
        changed |= ui
            .radio_value(&mut self.human, None, tr("both_hotseat"))
            .changed();
        if changed || ui.button(tr("new_game")).clicked() {
            self.restart();
        }
    }

    /// Temă, animații, grafic, mărimea textului.
    fn look_settings(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("theme"));
            let mode = access::get().mode;
            for (m, t) in [
                (access::Mode::Auto, tr("a11y_auto_theme")),
                (access::Mode::Light, tr("light")),
                (access::Mode::Dark, tr("dark")),
            ] {
                if ui.radio(mode == m, t).clicked() {
                    access::update(|a| a.mode = m);
                    match m {
                        access::Mode::Dark => self.dark = true,
                        access::Mode::Light => self.dark = false,
                        access::Mode::Auto => {}
                    }
                }
            }
        });
        if ui.button(tr("a11y")).clicked() {
            self.ui2.a11y_open = true;
        }
        scene_fx::toggles(ui);
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("text_size"));
            let z = ui.ctx().zoom_factor();
            let big = egui::vec2(ui.spacing().interact_size.y, ui.spacing().interact_size.y);
            if ui.add(egui::Button::new("A−").min_size(big)).clicked() {
                ui.ctx().set_zoom_factor(layout::next_ui_zoom(z, false));
            }
            ui.label(format!("{:.0}%", z * 100.0));
            if ui.add(egui::Button::new("A+").min_size(big)).clicked() {
                ui.ctx().set_zoom_factor(layout::next_ui_zoom(z, true));
            }
        });
        self.update_check.ui(ui);
    }

    /// Panoul din stânga (tabletă / desktop).
    fn left_panel(&mut self, ui: &mut egui::Ui, m: &layout::Metrics, panel_h: f32) {
        let pick = self.games_list(ui, (panel_h * 0.5).clamp(160.0, 560.0));
        if let Some(i) = pick {
            self.sel = i;
            self.restart();
        }
        ui.separator();
        self.play_as(ui);
        ui.separator();
        self.look_settings(ui);
        if m.class == layout::Class::Full {
            ui.separator();
            ui.small("Ctrl+N · Z · S · O · H · B · J · T · L · F1 · F11");
        }
    }

    /// Mutările și jurnalul (panou drept / jos / fila „Mutări”).
    fn right_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("moves"));
        let h = (ui.available_height() - 130.0).max(80.0);
        egui::ScrollArea::vertical()
            .id_salt("movelog")
            .stick_to_bottom(true)
            .max_height(h)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for l in &self.log {
                    ui.label(l);
                }
            });
        ui.separator();
        self.journal_controls(ui);
    }

    fn journal_controls(&mut self, ui: &mut egui::Ui) {
        ui.label(tr("journal"));
        ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(f32::INFINITY));
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("save")).clicked() {
                self.save();
            }
            if ui.button(tr("load")).clicked() {
                self.load();
            }
        });
        if !self.info.is_empty() {
            ui.small(&self.info);
        }
    }

    /// Butoane mari; întoarce mutarea aleasă.
    fn big_buttons(ui: &mut egui::Ui, moves: &[String], hint: &str) -> Option<String> {
        let mut chosen = None;
        if !hint.is_empty() {
            ui.label(hint);
        }
        ui.horizontal_wrapped(|ui| {
            for m in moves {
                let b = egui::Button::new(egui::RichText::new(m).size(20.0).strong())
                    .min_size(egui::vec2(120.0_f32.min(ui.available_width()), 46.0));
                if ui.add(b).clicked() {
                    chosen = Some(m.clone());
                }
            }
        });
        chosen
    }

    /// Sugestie: calculată pe o copie văzută din partea celui la mutare și
    /// refuzată când ar putea scurge informație privată.
    fn hint(&mut self) {
        let p = &self.games[self.sel];
        if let Err(e) = session::hint_allowed(p, self.human, self.handover.is_some()) {
            self.msg = e;
            return;
        }
        let g = session::hint_state(self.game.as_ref(), self.human);
        if let Some(m) = g.ai_move(self.rng.next_u64()) {
            self.input = m;
        }
    }

    fn handover_screen(&mut self, ui: &mut egui::Ui, p: Player) {
        ui.add_space(40.0);
        ui.heading(trf("handover_title", &[who(p)]));
        ui.label(tr("handover_body"));
        ui.add_space(20.0);
        let b = egui::Button::new(egui::RichText::new(trf("handover_btn", &[who(p)])).size(22.0))
            .min_size(egui::vec2(ui.available_width().min(320.0), 60.0));
        if ui.add(b).clicked() {
            self.handover = None;
        }
    }

    /// Ciupire (zoom) + două degete (deplasare) + tragere când e mărită, pentru tabla desenată.
    fn board_gestures(ui: &egui::Ui, resp: &egui::Response, mut v: BoardView) -> BoardView {
        let ctx = ui.ctx();
        if resp.hovered() || resp.dragged() || resp.contains_pointer() {
            let z = ctx.input(|i| i.zoom_delta());
            if z.is_finite() && z > 0.0 && (z - 1.0).abs() > 1e-4 {
                autofit::manual_zoom();
                let nz = (v.zoom * z).clamp(layout::MIN_ZOOM, layout::MAX_ZOOM);
                let f = nz / v.zoom;
                if let Some(p) = ctx.input(|i| i.pointer.hover_pos()) {
                    let base = resp.rect.center();
                    v.pan += (p - (base + v.pan)) * (1.0 - f);
                }
                v.zoom = nz;
            }
            if let Some(mt) = ctx.input(|i| i.multi_touch()) {
                if v.zoom > 1.0 {
                    v.pan += mt.translation_delta;
                }
            }
        }
        if resp.dragged() && v.zoom > 1.01 && ctx.input(|i| i.multi_touch()).is_none() {
            v.pan += resp.drag_delta();
        }
        if v.zoom <= 1.0 + 1e-3 {
            v = BoardView::default();
        }
        v
    }

    /// Aplică un clic pe zona `i` a scenei; întoarce mutarea completă, dacă s-a ajuns la una.
    fn scene_click(&mut self, sc: &polytabletop_scene::Scene, i: usize) -> Option<String> {
        use polytabletop_scene::compose::Click as SC;
        match sc.click(&self.pick, i) {
            SC::Play(m) => Some(m),
            SC::Choose(c) => {
                self.pick.push(sc.hits[i].tok.clone());
                self.choices = c;
                None
            }
            SC::Pending { sel, .. } => {
                self.pick = sel;
                self.choices.clear();
                None
            }
            SC::Reset => {
                let tok = sc.hits[i].tok.clone();
                self.reset_or_keep(&tok);
                None
            }
        }
    }

    /// Tastatura peste lista mutărilor legale (când nu există zone de apăsat): întoarce mutarea aleasă cu Enter.
    fn legal_keys(&mut self, act: Option<kbd::Act>, legal: &[String]) -> Option<String> {
        match act? {
            kbd::Act::Dir(dx, dy) => {
                self.kb_move = kbd::cycle(legal.len(), self.kb_move, dx > 0 || dy > 0)
            }
            kbd::Act::Next => self.kb_move = kbd::cycle(legal.len(), self.kb_move, true),
            kbd::Act::Prev => self.kb_move = kbd::cycle(legal.len(), self.kb_move, false),
            kbd::Act::Select => return self.kb_move.and_then(|k| legal.get(k)).cloned(),
        }
        None
    }

    /// Cursorul de tastatură peste zonele clicabile ale scenei: întoarce mutarea jucată prin Enter, dacă e cazul.
    fn scene_keys(
        &mut self,
        sc: &polytabletop_scene::Scene,
        act: Option<kbd::Act>,
    ) -> Option<String> {
        use polytabletop_scene::compose::Click as SC;
        let act = act?;
        let tix: Vec<usize> = (0..sc.hits.len())
            .filter(|&i| !matches!(sc.click(&self.pick, i), SC::Reset))
            .collect();
        let center = |i: usize| match sc.hits[i].shape {
            polytabletop_scene::Shape::Rect(x, y, w, h) => egui::pos2(x + w / 2.0, y + h / 2.0),
            polytabletop_scene::Shape::Circle(x, y, _) => egui::pos2(x, y),
        };
        let pts: Vec<egui::Pos2> = tix.iter().map(|&i| center(i)).collect();
        let from = self.kb.filter(|k| *k < sc.hits.len()).map(center);
        let curpos = self.kb.and_then(|k| tix.iter().position(|&i| i == k));
        match act {
            kbd::Act::Dir(dx, dy) => self.kb = kbd::step(&pts, from, dx, dy).map(|p| tix[p]),
            kbd::Act::Prev | kbd::Act::Next => {
                self.kb = kbd::cycle(tix.len(), curpos, act == kbd::Act::Next).map(|p| tix[p])
            }
            kbd::Act::Select => {
                if let Some(k) = self.kb.filter(|k| tix.contains(k)) {
                    return self.scene_click(sc, k);
                }
            }
        }
        None
    }

    fn center(&mut self, ui: &mut egui::Ui) {
        self.top_y = ui.cursor().top();
        let ctx = ui.ctx().clone();
        let mut refit = autofit::take_refit(&ctx);
        if std::mem::take(&mut self.zoom_reset) {
            scene_ui::set_zoom(&ctx, 1.0);
        }
        let (id, title, rules) = {
            let p = &self.games[self.sel];
            (p.id, game_title(p.id, p.title), game_rules(p.id, p.rules))
        };
        // „Auto”: reîncadrare la redimensionare, schimbare de DPI, joc nou și schimbare de aranjament / vedere
        {
            let mode = u8::from(scene_fx::graphics_on())
                | (u8::from(scene3d_ui::view3d_on()) << 1)
                | (u8::from(self.handover.is_some()) << 2);
            let class = layout::classify(ctx.content_rect().width(), self.view_h) as u8;
            let sig = autofit::signature(
                egui::vec2(ui.available_width(), self.view_h),
                ctx.pixels_per_point(),
                self.sel,
                self.epoch,
                mode,
                class,
            );
            if sig != self.fit_sig {
                self.fit_sig = sig;
                refit |= autofit::on();
            }
            if refit {
                scene_ui::set_zoom(&ctx, 1.0);
                self.board_view = BoardView::default();
                scene3d_ui::request_reset(&ctx, id);
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading(title);
            self.quick_buttons(ui);
        });
        ui.label(rules);
        ui.separator();
        if let Some(p) = self.handover {
            self.handover_screen(ui, p);
            return;
        }
        if self.human.is_none() && session::hotseat_leaks(&self.games[self.sel]) {
            ui.colored_label(egui::Color32::YELLOW, tr("warn_leak"));
        }
        let render = self.game.render();
        let over = self.game.outcome();
        let legal = if over.is_none() {
            self.game.legal_moves()
        } else {
            vec![]
        };
        let mover = self.game.to_move();
        if scene_fx::graphics_on() {
            scene3d_ui::toolbar(ui, id);
        } else {
            ui.horizontal_wrapped(autofit::bar);
        }
        // vederea 3D folosește scena generică pentru toate jocurile
        let want3d = scene_fx::graphics_on() && scene3d_ui::view3d_on();
        let dark = self.dark;
        let parsed: Option<Board> = kind_of(id)
            .filter(|_| !want3d)
            .and_then(|k| board::parse(k, &render))
            .map(|b| b.with_mover(mover == polytabletop_core::Player::One));
        let my_turn = self.my_turn();
        let kind = parsed.as_ref().map(|b| b.kind);
        let acc = access::get();
        // tastele de joc (săgeți / , . / Enter); în 3D săgețile rotesc camera
        let act = if my_turn && over.is_none() {
            kbd::read(&ctx, !want3d)
        } else {
            None
        };
        let fit = autofit::on();

        let mut chosen: Option<String> = None;
        let mut cards_handle = false;
        let mut scene_handle = false;
        let mut undo = false;
        let mut kb_status = String::new();
        if let Some(b) = &parsed {
            let th = Theme { dark: self.dark };
            let class = layout::classify(ctx.content_rect().width(), self.view_h);
            let avail = ui.available_size();
            let rem = (self.view_h - (ui.cursor().top() - self.top_y)).max(0.0);
            let side = if fit {
                let m = layout::metrics(ctx.content_rect().size(), layout::touch_seen());
                autofit::fit_side(
                    avail.x,
                    rem,
                    autofit::board_reserve(m.min_hit, session::footer_for(b.kind, &render).len()),
                )
            } else {
                layout::board_side(avail, rem, class)
            };
            let bv = self.board_view;
            let sense = if bv.zoom > 1.01 {
                egui::Sense::click_and_drag()
            } else {
                egui::Sense::click()
            };
            let (resp, painter) = ui.allocate_painter(egui::vec2(avail.x, side), sense);
            self.main_rect = resp.rect;
            let mut bv = Self::board_gestures(ui, &resp, bv);
            let base = resp.rect.shrink(22.0);
            let view = egui::Rect::from_center_size(base.center() + bv.pan, base.size() * bv.zoom);
            bv.pan = bv.pan.clamp(
                -(base.size() * (bv.zoom - 1.0) * 0.5 + egui::Vec2::splat(20.0)),
                base.size() * (bv.zoom - 1.0) * 0.5 + egui::Vec2::splat(20.0),
            );
            self.board_view = bv;
            let l = layout(b, view);
            let slop = layout::hit_slop(layout::touch_seen());
            let next = if my_turn {
                compose::next_squares_k(Some(b.kind), &legal, &self.pick)
            } else {
                Default::default()
            };
            // cât ocupă tabla desenată (pentru raportul de încadrare)
            autofit::report("board", board::extent(b, &l), egui::vec2(avail.x, side));
            // tastatura: cursorul sare între celulele care pot fi apăsate acum
            let (mut tix, mut pts) = (Vec::new(), Vec::new());
            for (i, c) in b.cells.iter().enumerate() {
                if b.clickable(i) && next.contains(&c.name) {
                    tix.push(i);
                    pts.push(l.center(c));
                }
            }
            if tix.is_empty() {
                // nicio celulă de apăsat (ex. „aruncă zarul”, „pas”): se aleg mutările legale din listă
                if let Some(m) = self.legal_keys(act, &legal) {
                    chosen = Some(m);
                }
                if let Some(m) = self.kb_move.and_then(|k| legal.get(k)) {
                    kb_status = m.clone();
                }
            } else if let Some(a) = act {
                let from = self
                    .kb
                    .filter(|k| *k < b.cells.len())
                    .map(|k| l.center(&b.cells[k]));
                let curpos = self.kb.and_then(|k| tix.iter().position(|&i| i == k));
                match a {
                    kbd::Act::Dir(dx, dy) => {
                        self.kb = kbd::step(&pts, from, dx, dy).map(|p| tix[p])
                    }
                    kbd::Act::Prev | kbd::Act::Next => {
                        self.kb = kbd::cycle(tix.len(), curpos, a == kbd::Act::Next).map(|p| tix[p])
                    }
                    kbd::Act::Select => {
                        if let Some(k) = self.kb.filter(|k| tix.contains(k)) {
                            let name = b.cells[k].name.clone();
                            self.on_click(&legal, &name);
                        }
                    }
                }
            }
            let kb_cell = self.kb.filter(|k| *k < b.cells.len());
            if let Some(k) = kb_cell {
                let c = &b.cells[k];
                let state = if self.pick.contains(&c.name) {
                    tr("ak_selected")
                } else if next.contains(&c.name) {
                    tr("ak_target")
                } else {
                    ""
                };
                let piece = if c.ch.is_alphanumeric() {
                    c.ch.to_string()
                } else {
                    String::new()
                };
                kb_status = [c.name.as_str(), piece.as_str(), state]
                    .into_iter()
                    .filter(|t| !t.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ");
            }
            resp.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    true,
                    format!("{}\n{}", trf("ak_board", &[&kb_status]), render),
                )
            });
            // destinațiile piesei de sub mouse (când nu e nimic selectat)
            let mut hover: std::collections::BTreeSet<String> = Default::default();
            if my_turn && self.pick.is_empty() {
                if let Some(i) = resp
                    .hover_pos()
                    .and_then(|p| board::hit_near(b, &l, p, slop))
                    .filter(|&i| b.clickable(i))
                {
                    hover = compose::next_squares_k(
                        Some(b.kind),
                        &legal,
                        std::slice::from_ref(&b.cells[i].name),
                    );
                    hover.extend(b.hover_names(i));
                }
            }
            let last = match (self.moves.last(), session::last_mover(&self.log)) {
                (Some(m), Some(was)) => last_cells(b, m, was, mover),
                _ => vec![],
            };
            draw::draw(&painter, b, &l, &th, &self.pick, &next, &hover, &last);
            if let Some(k) = kb_cell.filter(|_| my_turn) {
                let col = if self.dark {
                    egui::Color32::from_rgb(255, 225, 77)
                } else {
                    egui::Color32::from_rgb(0, 58, 140)
                };
                access::cursor_ring(&painter, board::cell_rect(b, &l, &b.cells[k]), 4.0, col);
            }
            if resp.clicked() && my_turn {
                if let Some(p) = resp.interact_pointer_pos() {
                    if let Some(i) = board::hit_near(b, &l, p, slop).filter(|&i| b.clickable(i)) {
                        let name = b.cells[i].name.clone();
                        self.kb = None;
                        self.on_click(&legal, &name);
                    }
                }
            }
            if self.board_view.zoom > 1.01
                && ui
                    .button(format!("{:.0}% ↺", self.board_view.zoom * 100.0))
                    .clicked()
            {
                self.board_view = BoardView::default();
            }
            for line in session::footer_for(b.kind, &render) {
                ui.label(egui::RichText::new(line).monospace());
            }
        } else {
            // cărți / zaruri / domino desenate (doar când jetoanele sunt recunoscute sigur)
            let view = if want3d {
                None
            } else {
                cards_ui::analyze(id, &render, &legal)
            };
            let drawn = view.is_some();
            let handles = view.as_ref().is_some_and(|v| v.handles_actions());
            let rem = (self.view_h - (ui.cursor().top() - self.top_y)).max(0.0);
            let reserve = if handles {
                130.0
            } else if drawn {
                200.0
            } else {
                150.0
            };
            // spațiul vederii: lățimea disponibilă și înălțimea rămasă fără comenzile de dedesubt și fără textul stării
            let compact_now =
                layout::classify(ctx.content_rect().width(), self.view_h) == layout::Class::Compact;
            // textul stării de sub vedere se derulează; nu are voie să mănânce vederea
            let text_h = (render.lines().count() as f32 * 17.0 + 12.0).min(rem * 0.2);
            let area_h = if compact_now {
                // telefon: tot ecranul se derulează, vederea poate lua aproape toată înălțimea
                (rem * 0.85).max(200.0)
            } else {
                (rem - reserve - text_h).max(140.0)
            };
            let area = egui::vec2((ui.available_width() - 8.0).max(120.0), area_h);
            // scena 2D generică (polytabletop-scene) înlocuiește fallback-ul de text
            let scene = if drawn || !scene_fx::graphics_on() {
                None
            } else {
                let sel = &self.games[self.sel];
                let shown: Vec<String> = if my_turn { legal.clone() } else { vec![] };
                let make = |w: f32| -> polytabletop_scene::Scene {
                    let mut inp = polytabletop_scene::Input::new(id, &render, &shown);
                    inp.category = sel.category;
                    inp.title = game_title(sel.id, sel.title);
                    inp.mover_one = mover == polytabletop_core::Player::One;
                    inp.last_move = self.moves.last().map(|m| m.as_str());
                    inp.pick = &self.pick;
                    inp.dark = self.dark;
                    inp.palette = acc.palette;
                    inp.contrast = acc.contrast;
                    inp.width = w;
                    let mut sc = polytabletop_scene::build(&inp);
                    // 2D = planșa plată de sus (fără umbre / gradiente); 3D randează modelele cu perspectivă
                    if !want3d {
                        polytabletop_scene::flat::flatten(&mut sc);
                    }
                    sc
                };
                Some(if fit && !want3d {
                    polytabletop_scene::fit::fit_scene((area.x, area.y), make)
                } else {
                    make(layout::scene_width(
                        ui.available_width(),
                        scene_ui::zoom(&ctx),
                    ))
                })
            };
            if fit {
                if let Some(v) = &view {
                    let s = v.fit_scale(area);
                    cards_ui::set_scale(s);
                    let c = v.content_size(area.x, s);
                    // la mărimea de bază țintele pentru degete nu se mai micșorează: se derulează
                    autofit::report("cards", c, egui::vec2(area.x, area.y.max(c.y)));
                } else if let Some(sc) = &scene {
                    let content = if want3d { area } else { egui::vec2(sc.w, sc.h) };
                    let area = if want3d {
                        area
                    } else {
                        egui::vec2(area.x, area.y.max(content.y))
                    };
                    autofit::report(if want3d { "3d" } else { "scene" }, content, area);
                }
            } else {
                cards_ui::set_scale(1.0);
            }
            // tastatura: scena (zone clicabile) sau lista mutărilor legale (cărți, zaruri, text)
            // o scenă fără zone clicabile (ex. „aruncă zarul”) se joacă prin lista mutărilor legale
            let scene_kb = scene.as_ref().filter(|sc| {
                (0..sc.hits.len()).any(|i| {
                    !matches!(
                        sc.click(&self.pick, i),
                        polytabletop_scene::compose::Click::Reset
                    )
                })
            });
            if let Some(sc) = scene_kb {
                if let Some(m) = self.scene_keys(sc, act) {
                    chosen = Some(m);
                }
                if let Some(h) = self.kb.and_then(|k| sc.hits.get(k)) {
                    kb_status = if h.label.is_empty() {
                        h.tok.clone()
                    } else {
                        h.label.clone()
                    };
                }
            } else if let Some(m) = self.legal_keys(act, &legal) {
                chosen = Some(m);
            }
            if scene_kb.is_none() {
                if let Some(m) = self.kb_move.and_then(|k| legal.get(k)) {
                    kb_status = m.clone();
                }
            }
            let mut clicked: Option<usize> = None;
            let compact =
                layout::classify(ctx.content_rect().width(), self.view_h) == layout::Class::Compact;
            // text de sine stătător (fără scenă / cărți): fontul se potrivește spațiului
            let text_size = if drawn || scene.is_some() {
                13.0
            } else if fit {
                let w16 = ui
                    .painter()
                    .layout_no_wrap(
                        render.clone(),
                        egui::FontId::monospace(16.0),
                        egui::Color32::WHITE,
                    )
                    .size()
                    .x;
                let a2 = egui::vec2(area.x, (rem - reserve).max(140.0));
                let f = autofit::fit_font(w16, render.lines().count(), a2);
                autofit::report(
                    "text",
                    egui::vec2(w16 * f / 16.0, render.lines().count() as f32 * f * 1.3),
                    a2,
                );
                f
            } else {
                16.0
            };
            let kb_cursor = self.kb;
            // telefon: derulează tot ecranul (zona exterioară); desktop: zona scenei are înălțime proprie,
            // iar controalele rămân vizibile dedesubt. Pe orizontală se derulează mereu (zoom).
            let scroll_h = if compact {
                f32::INFINITY
            } else {
                (rem - reserve).max(120.0)
            };
            let out = egui::ScrollArea::new([!fit, !compact])
                .id_salt("scene-area")
                .max_height(scroll_h)
                .show(ui, |ui| {
                    if let Some(v) = &view {
                        if let Some(m) = cards_ui::show(ui, v, my_turn && over.is_none()) {
                            chosen = Some(m);
                        }
                    }
                    if let Some(sc) = &scene {
                        let vp = if fit && want3d { Some(area) } else { None };
                        clicked = if want3d {
                            scene3d_ui::show(ui, sc, id, dark, vp, kb_cursor)
                        } else {
                            scene_ui::show(ui, sc, kb_cursor)
                        };
                    }
                    ui.label(egui::RichText::new(&render).monospace().size(text_size));
                });
            self.main_rect = out.inner_rect;
            if let (Some(sc), Some(i)) = (&scene, clicked) {
                if my_turn {
                    self.kb = None;
                    if let Some(m) = self.scene_click(sc, i) {
                        chosen = Some(m);
                    }
                }
            }
            if scene_ui::zoom(&ctx) > 1.01 {
                let z = scene_ui::zoom(&ctx);
                if ui.button(format!("{:.0}% ↺", z * 100.0)).clicked() {
                    scene_ui::set_zoom(&ctx, 1.0);
                }
            }
            scene_handle = scene.is_some();
            cards_handle = view.is_some_and(|v| v.handles_actions());
        }
        if !kb_status.is_empty() {
            ui.label(egui::RichText::new(trf("kb_cursor", &[&kb_status])).strong());
        }

        match over {
            Some(Outcome::Win(p)) => {
                ui.heading(trf("wins", &[who(p)]));
            }
            Some(Outcome::Draw) => {
                ui.heading(tr("draw"));
            }
            None => {
                ui.label(trf("to_move", &[who(self.game.to_move())]));
                if my_turn {
                    if parsed.is_some() || scene_handle {
                        if !self.choices.is_empty() {
                            let c = self.choices.clone();
                            if let Some(m) = Self::big_buttons(ui, &c, tr("choose_move")) {
                                chosen = Some(m);
                            }
                        }
                        let (_, special) = compose::split_special_k(kind, &legal);
                        if parsed.is_some() && !special.is_empty() {
                            if let Some(m) = Self::big_buttons(ui, &special, "") {
                                chosen = Some(m);
                            }
                        }
                        if !self.pick.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(trf("selection", &[&self.pick.join(" → ")]));
                                // mutări care se pot încheia aici (salt simplu înaintea unui salt
                                // multiplu, lanț de capturi); mai multe dacă diferă doar sufixul
                                for e in compose::ends_here_k(kind, &legal, &self.pick) {
                                    if ui.button(trf("end_here", &[&e])).clicked() {
                                        chosen = Some(e);
                                    }
                                }
                                if ui.button(tr("cancel_sel")).clicked() {
                                    self.clear_selection();
                                }
                            });
                        }
                    } else if cards_handle {
                        // mutările sunt desenate ca cărți / zaruri
                    } else if legal.len() == 1 {
                        if let Some(m) = Self::big_buttons(ui, &legal, tr("forced")) {
                            chosen = Some(m);
                        }
                    } else if legal.len() <= 6 {
                        if let Some(m) = Self::big_buttons(ui, &legal, tr("choose")) {
                            chosen = Some(m);
                        }
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.input)
                            .desired_width((ui.available_width() * 0.6).clamp(110.0, 360.0)),
                    );
                    let go = ui.button(tr("play")).clicked()
                        || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if go {
                        chosen = Some(self.input.clone());
                        r.request_focus();
                    }
                    if ui.button(tr("hint")).clicked() {
                        self.hint();
                    }
                });
                if parsed.is_none()
                    && !cards_handle
                    && !scene_handle
                    && legal.len() > 6
                    && legal.len() <= 60
                {
                    ui.separator();
                    ui.label(tr("legal_moves"));
                    ui.horizontal_wrapped(|ui| {
                        for m in &legal {
                            if ui
                                .add(
                                    egui::Button::new(m)
                                        .min_size(egui::vec2(0.0, ui.spacing().interact_size.y)),
                                )
                                .clicked()
                            {
                                chosen = Some(m.clone());
                            }
                        }
                    });
                }
            }
        }
        ui.horizontal(|ui| {
            let n = self.history.len();
            let b = ui.add_enabled(n > 0, egui::Button::new(tr("undo")));
            if b.on_hover_text(tr("undo_tip")).clicked() {
                undo = true;
            }
            if n > 0 {
                ui.small(format!("({n})"));
            }
        });
        if undo {
            self.undo();
            return;
        }
        if let Some(m) = chosen {
            self.try_move(&m);
        }
        if !self.msg.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_RED, &self.msg);
        }
    }
}

impl App {
    /// Salvează mărimea ferestrei (după ce s-a oprit din redimensionat) și factorul de zoom al interfeței.
    fn track_window(&mut self, ctx: &egui::Context) {
        let z = ctx.zoom_factor();
        if (z - self.zoom_saved).abs() > 1e-3 {
            self.zoom_saved = z;
            settings::save_zoom(z);
        }
        let (rect, max, full) = ctx.input(|i| {
            let v = i.viewport();
            (
                v.inner_rect,
                v.maximized.unwrap_or(false),
                v.fullscreen.unwrap_or(false),
            )
        });
        let Some(r) = rect else { return };
        if max || full {
            return;
        }
        let size = (r.width().round(), r.height().round());
        let now = ctx.input(|i| i.time);
        if self.win.last != Some(size) {
            self.win.last = Some(size);
            self.win.since = now;
        }
        if self.win.saved != Some(size) {
            if now - self.win.since > 0.8 {
                if settings::parse_win(&format!("{}x{}", size.0, size.1)).is_some() {
                    settings::save_win(size.0, size.1);
                }
                self.win.saved = Some(size);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(900));
            }
        }
    }

    /// Scurtături de tastatură (desktop). Nu se aplică cât se scrie într-un câmp de text.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
            let on = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!on));
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let k = |key: Key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, key));
        if k(Key::N) {
            self.restart();
        }
        if k(Key::Z) {
            self.undo();
        }
        if k(Key::S) {
            self.save();
        }
        if k(Key::O) {
            self.load();
        }
        if k(Key::H) && self.my_turn() && self.handover.is_none() {
            self.hint();
        }
        if k(Key::T) {
            self.dark = !self.dark;
            let m = if self.dark {
                access::Mode::Dark
            } else {
                access::Mode::Light
            };
            access::update(|a| a.mode = m);
        }
        let m = layout::metrics(ctx.content_rect().size(), layout::touch_seen());
        if k(Key::B) {
            self.show_games = Some(!self.games_shown(&m));
        }
        if k(Key::J) {
            self.show_log = Some(!self.log_shown(&m));
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.ui2.help_open || self.ui2.a11y_open || self.ui2.share_open {
                self.ui2.help_open = false;
                self.ui2.a11y_open = false;
                self.ui2.share_open = false;
            } else if self.tab != Tab::Board {
                self.tab = Tab::Board;
            } else {
                self.clear_selection();
            }
        }
    }

    /// Tot ecranul, adaptat mărimii ferestrei (folosit de `eframe::App::ui` și de testele de aranjament).
    fn ui_impl(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let t = session::window_title(game_title(
            self.games[self.sel].id,
            self.games[self.sel].title,
        ));
        if t != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
            self.title = t;
        }
        layout::note_input(&ctx);
        // modul „automat”: tema sistemului; modurile explicite le fixează utilizatorul
        if access::get().mode == access::Mode::Auto {
            if let Some(t) = ctx.system_theme() {
                self.dark = t == egui::Theme::Dark;
            }
        }
        theme::apply(&ctx, self.dark);
        let m = layout::metrics(ctx.content_rect().size(), layout::touch_seen());
        layout::apply_style(&ctx, &m);
        self.track_window(&ctx);
        self.shortcuts(&ctx);
        // 2D = planșă plată (și pentru cărți / zaruri / domino); 3D = randarea bogată
        cards_flat::set_flat(!(scene_fx::graphics_on() && scene3d_ui::view3d_on()));
        if m.class == layout::Class::Compact {
            self.compact_ui(ui, &m);
        } else {
            self.docked_ui(ui, &m);
        }
        self.access_shortcuts(&ctx);
        self.a11y_window(&ctx);
        self.share_window(&ctx);
        self.help_window(&ctx);
        self.png_step(&ctx);
    }

    fn central(&mut self, ui: &mut egui::Ui) {
        let center = egui::Frame::central_panel(ui.style()).fill(theme::palette(self.dark).bg);
        egui::CentralPanel::default().frame(center).show(ui, |ui| {
            self.view_h = ui.available_height();
            egui::ScrollArea::vertical()
                .id_salt("center")
                .auto_shrink([false, false])
                .show(ui, |ui| self.center(ui));
        });
    }

    /// Tabletă / desktop: panouri ancorate (stânga: jocuri, dreapta sau jos: mutări).
    fn docked_ui(&mut self, ui: &mut egui::Ui, m: &layout::Metrics) {
        let rtl = gui_i18n::lang().is_rtl();
        let h = ui.ctx().content_rect().height();
        egui::Panel::top("menubar").show(ui, |ui| self.menu_bar(ui, m));
        let log = self.log_shown(m);
        if log && m.class != layout::Class::Full {
            egui::Panel::bottom("log-bottom")
                .resizable(true)
                .default_size(150.0)
                .size_range(96.0..=(h * 0.4).max(96.0))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("log-bottom-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.log_flow(ui));
                });
        }
        if self.games_shown(m) {
            let p = if rtl {
                egui::Panel::right("games")
            } else {
                egui::Panel::left("games")
            };
            p.resizable(true)
                .default_size(m.side_default)
                .size_range(m.side_min..=m.side_max)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("games-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.left_panel(ui, m, h));
                });
        }
        if log && m.class == layout::Class::Full {
            let p = if rtl {
                egui::Panel::left("log")
            } else {
                egui::Panel::right("log")
            };
            p.resizable(true)
                .default_size(m.side_default)
                .size_range(m.side_min..=m.side_max)
                .show(ui, |ui| self.right_panel(ui));
        }
        self.central(ui);
    }

    /// Mutările + jurnalul într-un singur flux derulabil (panou jos / fila „Mutări”).
    fn log_flow(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("moves"));
        for l in &self.log {
            ui.label(l);
        }
        ui.separator();
        self.journal_controls(ui);
    }

    /// Telefon: o singură zonă pe ecran, selectată din bara de file de jos.
    fn compact_ui(&mut self, ui: &mut egui::Ui, m: &layout::Metrics) {
        egui::Panel::bottom("tabs").show(ui, |ui| {
            let tabs = [
                (Tab::Board, tr("board")),
                (Tab::Games, tr("games")),
                (Tab::Moves, tr("moves")),
                (Tab::Settings, tr("settings")),
            ];
            // 4 file pe un rând dacă încap toate etichetele, altfel 2×2 (germană, armeană…)
            let pad = 2.0 * ui.spacing().button_padding.x + 6.0;
            let widest = tabs
                .iter()
                .map(|(_, t)| {
                    ui.painter()
                        .layout_no_wrap(
                            (*t).to_string(),
                            egui::TextStyle::Button.resolve(ui.style()),
                            egui::Color32::WHITE,
                        )
                        .size()
                        .x
                })
                .fold(0.0, f32::max);
            let per_row = if (ui.available_width() - 3.0 * ui.spacing().item_spacing.x) / 4.0
                >= widest + pad
            {
                4
            } else {
                2
            };
            for chunk in tabs.chunks(per_row) {
                ui.columns(per_row, |cols| {
                    for (col, (t, label)) in cols.iter_mut().zip(chunk) {
                        let b = egui::Button::new(*label).selected(self.tab == *t);
                        let w = col.available_width();
                        if col.add_sized([w, m.min_hit], b).clicked() {
                            self.tab = *t;
                        }
                    }
                });
            }
        });
        match self.tab {
            Tab::Board => self.central(ui),
            tab => {
                let frame = egui::Frame::central_panel(ui.style());
                egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                    self.view_h = ui.available_height();
                    egui::ScrollArea::vertical()
                        .id_salt(("tab", tab as u8))
                        .auto_shrink([false, false])
                        .show(ui, |ui| match tab {
                            Tab::Games => {
                                let max_h = (self.view_h * 0.6).max(200.0);
                                if let Some(i) = self.games_list(ui, max_h) {
                                    self.sel = i;
                                    self.restart();
                                    self.tab = Tab::Board;
                                }
                                ui.separator();
                                self.play_as(ui);
                            }
                            Tab::Moves => self.log_flow(ui),
                            _ => {
                                ui.heading(tr("settings"));
                                ui.horizontal_wrapped(|ui| self.lang_level(ui));
                                ui.separator();
                                self.look_settings(ui);
                            }
                        });
                });
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.ui_impl(ui);
    }
}

fn main() -> eframe::Result<()> {
    let argv: Vec<String> = std::env::args().collect();
    if argv.iter().skip(1).any(|a| a == "--version" || a == "-V") {
        println!("polytabletop-gui {}", env!("PT_VERSION"));
        return Ok(());
    }
    // verificările headless rămân în română, indiferent de mediu
    gui_i18n::set_lang(if argv.iter().any(|a| a == "--selftest") {
        Lang::Ro
    } else {
        gui_i18n::detect(&argv)
    });
    match session::seed_from_args(&argv) {
        Ok(Some(n)) => {
            polytabletop_core::rng::Rng::set_global_seed(Some(n));
            share::set_cli_seed(Some(n));
        }
        Ok(None) => {}
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
    if std::env::args().any(|a| a == "--selftest") {
        match selftest::run() {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("SELFTEST EȘUAT: {e}");
                std::process::exit(1);
            }
        }
    }
    if let Some(r) = capture::maybe_run(&argv) {
        return r;
    }
    let (w, h) = settings::load_win().unwrap_or((1180.0, 760.0));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([w, h])
            .with_min_inner_size([320.0, 360.0]),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| {
            theme::install_fonts(&cc.egui_ctx);
            if let Some(z) = settings::load_zoom() {
                cc.egui_ctx.set_zoom_factor(z);
            }
            let mut app = App::new();
            match access::get().mode {
                access::Mode::Dark => app.dark = true,
                access::Mode::Light => app.dark = false,
                access::Mode::Auto => {}
            }
            app.zoom_saved = cc.egui_ctx.zoom_factor();
            Ok(Box::new(app))
        }),
    )
}
