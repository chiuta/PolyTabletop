//! Legătura WebAssembly: expune lista de jocuri și o partidă (`Match`) către JavaScript.
//! Toată logica (reguli, AI, informație ascunsă) vine neschimbată din `polytabletop-games`.
use polytabletop_core::i18n::Lang;
use polytabletop_core::rng::Rng;
use polytabletop_core::{ai, GameObj, Outcome, Player};
use polytabletop_games as pg;
use polytabletop_scene as sc;
use wasm_bindgen::prelude::*;

fn lang_of(code: &str) -> Lang {
    Lang::from_code(code).unwrap_or(Lang::En)
}

fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => {}
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Lista jocurilor ca JSON: `[{"id":..,"title":..,"cat":..}, ...]`, cu titlul în limba cerută.
#[wasm_bindgen]
pub fn games_json(lang: &str) -> String {
    let l = lang_of(lang);
    let items: Vec<String> = pg::playable()
        .iter()
        .map(|p| {
            let t = pg::i18n::title(p.id, l).unwrap_or(p.title);
            format!(
                "{{\"id\":{},\"title\":{},\"cat\":{},\"hidden\":{}}}",
                json_str(p.id),
                json_str(t),
                json_str(p.category),
                pg::HOTSEAT_SAFE.contains(&p.id)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// Încarcă titluri și/sau reguli pentru o limbă (text TSV `id<TAB>limba<TAB>titlu<TAB>reguli`).
/// Motorul nu conține traducerile (19 MB): pagina aduce doar fișierul limbii curente, la cerere.
#[wasm_bindgen]
pub fn set_lang_data(tsv: &str) {
    pg::i18n::load_tsv(tsv);
}

/// Regulile unui joc în limba cerută (română dacă nu există traducere).
#[wasm_bindgen]
pub fn rules_text(id: &str, lang: &str) -> String {
    pg::i18n::rules(id, lang_of(lang)).unwrap_or("").to_string()
}

fn level_of(n: u8) -> ai::Level {
    match n {
        0 => ai::Level::Easy,
        2 => ai::Level::Hard,
        3 => ai::Level::Expert,
        _ => ai::Level::Normal,
    }
}

/// Setează nivelul AI-ului (0 ușor, 1 normal, 2 greu, 3 expert) și bugetul de gândire în milisecunde.
#[wasm_bindgen]
pub fn set_ai(level: u8, budget_ms: u32) {
    ai::set_level(level_of(level));
    ai::set_time_budget_override_ms(if budget_ms > 0 {
        Some(budget_ms as u64)
    } else {
        None
    });
}

/// O partidă. `mode`: 0 = tu joci primul contra AI, 1 = tu joci al doilea, 2 = doi oameni (același ecran).
#[wasm_bindgen]
pub struct Match {
    g: Box<dyn GameObj>,
    mode: u8,
    seed: u64,
    step: u64,
    id: String,
    cat: &'static str,
    /// ultima mutare jucată (evidențiată în scenă)
    last: Option<String>,
    /// jetoanele deja apăsate pentru mutarea în curs
    pick: Vec<String>,
    /// ultima scenă construită (pentru `scene_click`)
    scene: Option<sc::Scene>,
    /// camera 3D (orbită liberă; pan-ul se păstrează aici)
    cam3: sc::d3::Camera,
    /// viewportul ultimului cadru 3D (pentru reset / vedere de sus încadrate)
    vp3: (f32, f32),
}

impl Match {
    fn build_scene(&self, width: f32, dark: bool, title: &str) -> sc::Scene {
        let legal = if self.ai_turn() || self.g.outcome().is_some() {
            Vec::new()
        } else {
            self.g.legal_moves()
        };
        let render = self.g.render();
        let mut inp = sc::Input::new(&self.id, &render, &legal);
        inp.category = self.cat;
        inp.title = title;
        inp.mover_one = self.g.to_move() == Player::One;
        inp.last_move = self.last.as_deref();
        inp.pick = &self.pick;
        inp.dark = dark;
        inp.width = width;
        sc::build(&inp)
    }

    fn cam_json(c: &sc::d3::Camera) -> String {
        let c = c.sanitized();
        format!(
            "{{\"yaw\":{},\"pitch\":{},\"dist\":{},\"px\":{},\"py\":{}}}",
            c.yaw, c.pitch, c.dist, c.pan.0, c.pan.1
        )
    }

    fn cam3_with(&self, yaw: f32, pitch: f32, dist: f32) -> sc::d3::Camera {
        sc::d3::Camera {
            yaw,
            pitch,
            dist,
            pan: self.cam3.pan,
            ..sc::d3::Camera::default()
        }
        .sanitized()
    }
}

#[wasm_bindgen]
impl Match {
    #[wasm_bindgen(constructor)]
    pub fn new(id: &str, mode: u8, seed: f64) -> Result<Match, JsValue> {
        let p = pg::find(id).ok_or_else(|| JsValue::from_str("joc necunoscut"))?;
        // Reproducible deal: games draw their shuffle/dice RNG from `Rng::from_clock()`, which ignores the Match seed unless the
        // global override is set. Seed it just for construction (so a new Match with the same id/mode/seed starts from the same
        // position, which the page's undo/hint rely on), then give the clock back so later draws are not tied to other Matches.
        Rng::set_global_seed(Some(seed as u64));
        let mut g = (p.make)();
        Rng::set_global_seed(None);
        let viewer = match mode {
            0 => Some(Player::One),
            1 => Some(Player::Two),
            _ => None,
        };
        g.set_viewer(viewer);
        Ok(Match {
            g,
            mode,
            seed: seed as u64,
            step: 0,
            id: id.to_string(),
            cat: p.category,
            last: None,
            pick: Vec::new(),
            scene: None,
            cam3: sc::d3::Camera::default(),
            vp3: (800.0, 600.0),
        })
    }

    /// Textul tablei, din punctul de vedere al jucătorului (informația ascunsă a adversarului nu apare).
    pub fn render(&self) -> String {
        self.g.render()
    }

    /// Mutările legale, ca JSON (listă de texte).
    pub fn moves(&self) -> String {
        // on the AI's turn the legal moves would spell out the AI's private cards
        if self.ai_turn() {
            return "[]".into();
        }
        let v: Vec<String> = self.g.legal_moves().iter().map(|m| json_str(m)).collect();
        format!("[{}]", v.join(","))
    }

    /// Joacă o mutare scrisă de om. Întoarce textul canonic sau mesajul de eroare precedat de „!”.
    pub fn play(&mut self, mv: &str) -> String {
        match self.g.play(mv) {
            Ok(t) => {
                self.last = Some(t.clone());
                self.pick.clear();
                t
            }
            Err(e) => format!("!{e}"),
        }
    }

    /// Este rândul AI-ului?
    pub fn ai_turn(&self) -> bool {
        if self.g.outcome().is_some() || self.mode > 1 {
            return false;
        }
        let human = if self.mode == 0 {
            Player::One
        } else {
            Player::Two
        };
        self.g.to_move() != human
    }

    /// AI-ul alege și joacă o mutare; întoarce textul ei (sau gol dacă nu e rândul lui).
    pub fn ai_step(&mut self) -> String {
        if !self.ai_turn() {
            return String::new();
        }
        self.step += 1;
        let s = self.seed ^ self.step.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        match self.g.ai_move(s) {
            Some(m) => {
                let t = self.g.play(&m).unwrap_or_default();
                if !t.is_empty() {
                    self.last = Some(t.clone());
                }
                self.pick.clear();
                t
            }
            None => String::new(),
        }
    }

    /// Scena 2D a stării curente, ca JSON (primitive + zone clicabile).
    /// `width` = lățimea logică disponibilă (px CSS), `dark` = temă întunecată, `title` = titlul localizat.
    pub fn scene_json(&mut self, width: f32, dark: bool, title: &str) -> String {
        // vederea 2D e planșa plată, de sus (`flat::flatten`); vederea 3D (`scene3d_json`) randează modele cu perspectivă
        let mut s = self.build_scene(width, dark, title);
        sc::flat::flatten(&mut s);
        let j = s.to_json();
        self.scene = Some(s);
        j
    }

    /// Cadrul 3D al stării curente (JSON compact: `{"w","h","bg","ops"}`, vezi README-ul `polytabletop-scene`).
    /// `yaw`/`pitch` în radiani (pitch negativ = sub masă), `dist` = multiplicator de zoom (1 = masa încape),
    /// `time` în secunde (animă piesele selectabile). Pan-ul vine din starea `cam3_*`.
    #[allow(clippy::too_many_arguments)]
    pub fn scene3d_json(
        &mut self,
        w: f32,
        h: f32,
        yaw: f32,
        pitch: f32,
        dist: f32,
        time: f32,
        dark: bool,
    ) -> String {
        let s = self.build_scene(sc::d3::scene_width((w, h)), dark, "");
        self.vp3 = (w.max(1.0), h.max(1.0));
        let cam = self.cam3_with(yaw, pitch, dist);
        let f = sc::d3::render3(&s, &cam, (w, h), time, dark);
        self.scene = Some(s);
        sc::d3::frame_json(&f)
    }

    /// Click în pixeli `(x, y)` pe cadrul 3D din ultimul `scene3d_json` (aceiași `w, h, yaw, pitch, dist`).
    /// Răspunsul are forma lui `scene_click`.
    #[allow(clippy::too_many_arguments)]
    pub fn scene3d_click(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        yaw: f32,
        pitch: f32,
        dist: f32,
    ) -> String {
        let cam = self.cam3_with(yaw, pitch, dist);
        let idx = match &self.scene {
            Some(s) => sc::d3::pick(s, &cam, (w, h), x, y),
            None => None,
        };
        self.scene_click(idx.map(|i| i as u32).unwrap_or(u32::MAX))
    }

    /// Orbitare liberă a camerei 3D (pixeli de drag); întoarce starea camerei ca JSON.
    pub fn cam3_orbit(&mut self, dx: f32, dy: f32) -> String {
        self.cam3.orbit(dx, dy);
        self.cam3_json()
    }

    /// Zoom multiplicativ (rotiță / pinch): `f < 1` apropie.
    pub fn cam3_zoom(&mut self, f: f32) -> String {
        self.cam3.zoom(f);
        self.cam3_json()
    }

    /// Pan din pixeli de drag (click dreapta / două degete) pe un viewport `w × h`.
    pub fn cam3_pan(&mut self, dx: f32, dy: f32, w: f32, h: f32) -> String {
        let t = self
            .scene
            .as_ref()
            .map(|s| (s.w, s.h))
            .unwrap_or((800.0, 600.0));
        self.cam3.pan_px(dx, dy, t, (w, h));
        self.cam3_json()
    }

    /// Dublu-click: revenire la vederea implicită.
    pub fn cam3_reset(&mut self) -> String {
        self.cam3 = match &self.scene {
            Some(s) => sc::d3::home_camera(s, self.vp3),
            None => sc::d3::Camera::default(),
        };
        self.cam3_json()
    }

    /// Camera de pornire încadrată pentru viewportul `w × h` și scena curentă (nu schimbă starea): JSON ca la `cam3_json`.
    /// Toată masa încape cu margine (`dist = 1`), înclinarea alege după aspect (portret → mai de sus); JS o compară cu
    /// camera curentă și, dacă utilizatorul n-a umblat la vedere, o aplică prin `cam3_fit` (start de joc, redimensionare).
    pub fn cam3_home(&mut self, w: f32, h: f32) -> String {
        if self.scene.is_none() {
            self.scene = Some(self.build_scene(sc::d3::scene_width((w, h)), false, ""));
        }
        let s = self.scene.as_ref().expect("scenă");
        let c = sc::d3::home_camera(s, (w.max(1.0), h.max(1.0)));
        Self::cam_json(&c)
    }

    /// Re-încadrare (start de joc, redimensionare): camera de pornire pentru `w × h`; întoarce starea camerei.
    pub fn cam3_fit(&mut self, w: f32, h: f32) -> String {
        if self.scene.is_none() {
            self.scene = Some(self.build_scene(sc::d3::scene_width((w, h)), false, ""));
        }
        self.vp3 = (w.max(1.0), h.max(1.0));
        if let Some(s) = &self.scene {
            self.cam3 = sc::d3::home_camera(s, self.vp3);
        }
        self.cam3_json()
    }

    /// Vedere de sus (`top = true`) sau de jos (`top = false`).
    pub fn cam3_preset(&mut self, top: bool) -> String {
        self.cam3 = if top {
            match &self.scene {
                Some(s) => sc::d3::top_camera(s, self.vp3),
                None => sc::d3::Camera::top_down(),
            }
        } else {
            sc::d3::Camera::bottom_up()
        };
        self.cam3_json()
    }

    /// Starea camerei: `{"yaw","pitch","dist","px","py"}` (de dat înapoi lui `scene3d_json`).
    pub fn cam3_json(&self) -> String {
        Self::cam_json(&self.cam3)
    }

    /// Click pe zona `idx` din ultima scenă. Întoarce JSON:
    /// `{"a":"play","m":"…"}` (joacă mutarea), `{"a":"pick"}` (selecție parțială, cere scenă nouă),
    /// `{"a":"choose","c":[…]}` (mai multe mutări posibile) sau `{"a":"reset"}`.
    pub fn scene_click(&mut self, idx: u32) -> String {
        use sc::compose::Click;
        let Some(s) = &self.scene else {
            return "{\"a\":\"reset\"}".into();
        };
        let tok = s
            .hits
            .get(idx as usize)
            .map(|h| h.tok.clone())
            .unwrap_or_default();
        match s.click(&self.pick, idx as usize) {
            Click::Play(m) => {
                self.pick.clear();
                format!("{{\"a\":\"play\",\"m\":{}}}", json_str(&m))
            }
            Click::Choose(c) => {
                self.pick.push(tok);
                let v: Vec<String> = c.iter().map(|m| json_str(m)).collect();
                format!("{{\"a\":\"choose\",\"c\":[{}]}}", v.join(","))
            }
            Click::Pending { sel, .. } => {
                self.pick = sel;
                "{\"a\":\"pick\"}".into()
            }
            Click::Reset => {
                self.pick.clear();
                "{\"a\":\"reset\"}".into()
            }
        }
    }

    /// Anulează selecția parțială.
    pub fn scene_reset(&mut self) {
        self.pick.clear();
    }

    /// 1 sau 2 = jucătorul la mutare.
    pub fn to_move(&self) -> u8 {
        match self.g.to_move() {
            Player::One => 1,
            Player::Two => 2,
        }
    }

    /// Rezultatul: "" = în desfășurare, "1" sau "2" = a câștigat, "d" = remiză.
    pub fn outcome(&self) -> String {
        match self.g.outcome() {
            None => String::new(),
            Some(Outcome::Win(Player::One)) => "1".into(),
            Some(Outcome::Win(Player::Two)) => "2".into(),
            Some(Outcome::Draw) => "d".into(),
        }
    }

    /// Hot-seat: arată informația privată a jucătorului la mutare.
    pub fn show_mover(&mut self) {
        if self.mode > 1 {
            self.g.set_viewer(None);
        }
    }
}

#[cfg(test)]
mod n2_tests {
    use super::*;

    fn first_move(json: &str) -> String {
        json.split('"').nth(1).unwrap_or("").to_string()
    }

    /// On the AI's turn the legal moves would spell out the AI's private cards: `moves()` is empty
    /// then (the page uses it for the human's move list).
    #[test]
    fn moves_do_not_leak_the_ais_cards() {
        for id in ["septica", "macao", "domino", "poker"] {
            for mode in [0u8, 1] {
                let mut m = Match::new(id, mode, 5.0).ok().expect("game");
                for _ in 0..40 {
                    if !m.outcome().is_empty() {
                        break;
                    }
                    if m.ai_turn() {
                        assert_eq!(m.moves(), "[]", "{id}: legal moves shown on the AI's turn");
                        m.ai_step();
                    } else {
                        let mv = first_move(&m.moves());
                        assert!(!mv.is_empty(), "{id}: no move for the human");
                        assert!(!m.play(&mv).starts_with('!'), "{id}: {mv}");
                    }
                }
            }
        }
    }
}
