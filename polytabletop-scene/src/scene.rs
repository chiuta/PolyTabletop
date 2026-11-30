//! Modelul scenei: primitive de desen în coordonate logice + zone clicabile + temă.
//!
//! Scena este independentă de backend (egui, canvas 2D, SVG…). Coordonatele sunt
//! „logice” (≈ pixeli CSS la scara 1); backend-ul scalează `w × h` la fereastra disponibilă.

use crate::json::{jstr, Jn};

/// Culoare RGBA 8 biți.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color(r, g, b, 255)
    }
    pub const fn hex(h: u32) -> Color {
        Color((h >> 16) as u8, (h >> 8) as u8, h as u8, 255)
    }
    pub const fn a(self, a: u8) -> Color {
        Color(self.0, self.1, self.2, a)
    }
    /// Amestec liniar cu `o` (t în 0..=1).
    pub fn mix(self, o: Color, t: f32) -> Color {
        let m = |a: u8, b: u8| {
            (a as f32 + (b as f32 - a as f32) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Color(
            m(self.0, o.0),
            m(self.1, o.1),
            m(self.2, o.2),
            m(self.3, o.3),
        )
    }
    pub fn lighten(self, t: f32) -> Color {
        self.mix(Color(255, 255, 255, self.3), t)
    }
    pub fn darken(self, t: f32) -> Color {
        self.mix(Color(0, 0, 0, self.3), t)
    }
    /// `#rrggbb` sau `rgba(r,g,b,a)` pentru canvas.
    pub fn css(self) -> String {
        if self.3 == 255 {
            format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
        } else {
            format!(
                "rgba({},{},{},{:.3})",
                self.0,
                self.1,
                self.2,
                self.3 as f32 / 255.0
            )
        }
    }
}

/// Umplere: culoare plină, gradient vertical sau radial (centrat sus-stânga, ca un bec).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    None,
    Solid(Color),
    /// sus → jos
    VGrad(Color, Color),
    /// centru luminos deplasat spre stânga-sus → margine
    Radial(Color, Color),
}

impl Paint {
    pub fn base(&self) -> Color {
        match *self {
            Paint::None => Color(0, 0, 0, 0),
            Paint::Solid(c) => c,
            Paint::VGrad(a, b) | Paint::Radial(a, b) => a.mix(b, 0.5),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub color: Color,
    pub w: f32,
}

/// Starea vizuală a unui obiect interactiv.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Normal,
    /// legal / se poate apăsa
    Hint,
    /// selectat în compunerea mutării
    Selected,
    /// ultima mutare
    Last,
    /// estompat
    Dim,
}

impl State {
    pub fn code(&self) -> &'static str {
        match self {
            State::Normal => "n",
            State::Hint => "h",
            State::Selected => "s",
            State::Last => "l",
            State::Dim => "d",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Forma pionului / jetonului.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenShape {
    /// disc cu muchie (piese de dame, go, reversi)
    Disc,
    /// piesă de pion (meeple)
    Meeple,
    /// cub / pătrat rotunjit
    Cube,
    /// hexagon plat
    Hex,
    /// romb
    Diamond,
    /// stea cu `n` colțuri
    Star(u8),
    /// triunghi
    Tri,
    /// piesă cu glif (șah/shogi/xiangqi): disc + literă
    Piece,
}

impl TokenShape {
    pub fn code(&self) -> String {
        match self {
            TokenShape::Disc => "disc".into(),
            TokenShape::Meeple => "meeple".into(),
            TokenShape::Cube => "cube".into(),
            TokenShape::Hex => "hex".into(),
            TokenShape::Diamond => "diamond".into(),
            TokenShape::Star(n) => format!("star{n}"),
            TokenShape::Tri => "tri".into(),
            TokenShape::Piece => "piece".into(),
        }
    }
}

/// Fața unei cărți.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardFace {
    /// carte recunoscută de parser (pachet + rang + culoare)
    Std(crate::cards::Card),
    /// carte generică: text scurt (rang/valoare) + culoare accent 0..7
    Generic { text: String, tint: u8 },
    /// spatele cărții
    Back,
}

/// Primitivele de desen.
#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        fill: Paint,
        stroke: Option<Stroke>,
        shadow: f32,
    },
    Circle {
        x: f32,
        y: f32,
        r: f32,
        fill: Paint,
        stroke: Option<Stroke>,
        shadow: f32,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        w: f32,
        color: Color,
        dash: bool,
    },
    Poly {
        pts: Vec<(f32, f32)>,
        fill: Paint,
        stroke: Option<Stroke>,
        shadow: f32,
    },
    Text {
        x: f32,
        y: f32,
        s: String,
        size: f32,
        color: Color,
        align: Align,
        bold: bool,
        mono: bool,
    },
    Card {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        face: CardFace,
        state: State,
    },
    Die {
        x: f32,
        y: f32,
        size: f32,
        value: u8,
        state: State,
        tint: Color,
    },
    Domino {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        a: u8,
        b: u8,
        state: State,
    },
    Token {
        x: f32,
        y: f32,
        r: f32,
        shape: TokenShape,
        color: Color,
        glyph: String,
        state: State,
    },
    /// scală orizontală (puncte / resurse / pistă): `value` din `max`
    Gauge {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        value: f32,
        max: f32,
        color: Color,
        label: String,
    },
    /// panou cu titlu (fundal + antet)
    Panel {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        title: String,
        fill: Paint,
    },
}

/// Forma unei zone clicabile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Rect(f32, f32, f32, f32),
    Circle(f32, f32, f32),
}

impl Shape {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        match *self {
            Shape::Rect(x, y, w, h) => px >= x && px <= x + w && py >= y && py <= y + h,
            Shape::Circle(x, y, r) => (px - x).powi(2) + (py - y).powi(2) <= r * r,
        }
    }
}

/// Zonă clicabilă. Dacă `mv` este `Some`, click-ul joacă direct acea mutare legală;
/// altfel `tok` este un jeton (pătrat / carte / zar) care se compune cu următoarele click-uri.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub shape: Shape,
    pub tok: String,
    pub mv: Option<String>,
    pub label: String,
}

/// Tema vizuală („Fără Frontiere”: crem cald, cerneală, cărămiziu, auriu, verde-pin).
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color,
    pub panel: Color,
    pub panel2: Color,
    pub ink: Color,
    pub dim: Color,
    pub line: Color,
    pub accent: Color,
    pub accent2: Color,
    pub good: Color,
    pub bad: Color,
    pub gold: Color,
    pub felt: Color,
    pub wood_light: Color,
    pub wood_dark: Color,
    pub p1: Color,
    pub p2: Color,
    pub hint: Color,
    pub last: Color,
}

impl Theme {
    pub fn light() -> Theme {
        Theme {
            dark: false,
            bg: Color::hex(0xf3ecde),
            panel: Color::hex(0xfbf6ea),
            panel2: Color::hex(0xe9dfc9),
            ink: Color::hex(0x231c12),
            dim: Color::hex(0x7a6b52),
            line: Color::hex(0xcdbf9f),
            accent: Color::hex(0xb3261e),
            accent2: Color::hex(0x1f6f5c),
            good: Color::hex(0x2e7d4f),
            bad: Color::hex(0xb3261e),
            gold: Color::hex(0xc8832a),
            felt: Color::hex(0x2f6b4f),
            wood_light: Color::hex(0xe3c593),
            wood_dark: Color::hex(0x9a6a36),
            p1: Color::hex(0xf4efe4),
            p2: Color::hex(0x2a2118),
            hint: Color::hex(0x2e9e6a),
            last: Color::hex(0xe8b43a),
        }
    }
    pub fn dark() -> Theme {
        Theme {
            dark: true,
            bg: Color::hex(0x15130f),
            panel: Color::hex(0x211d16),
            panel2: Color::hex(0x2c261c),
            ink: Color::hex(0xefe6d2),
            dim: Color::hex(0xa39579),
            line: Color::hex(0x4a4130),
            accent: Color::hex(0xe5655a),
            accent2: Color::hex(0x4fb89b),
            good: Color::hex(0x5ec98a),
            bad: Color::hex(0xe5655a),
            gold: Color::hex(0xe0a447),
            felt: Color::hex(0x24543f),
            wood_light: Color::hex(0xc9a874),
            wood_dark: Color::hex(0x7d5429),
            p1: Color::hex(0xf1ebdc),
            p2: Color::hex(0x2a2118),
            hint: Color::hex(0x4fd18f),
            last: Color::hex(0xf0c24a),
        }
    }
    /// Culoare de accent indexată (0..7) — pentru culori de jucător / resurse.
    pub fn tint(&self, i: usize) -> Color {
        const L: [u32; 8] = [
            0xb3261e, 0x1f6f5c, 0xc8832a, 0x3b5f9e, 0x7a4a8c, 0x8a6d1d, 0x2a7f8f, 0x8d4b3a,
        ];
        const D: [u32; 8] = [
            0xe5655a, 0x4fb89b, 0xe0a447, 0x6f95d8, 0xb487c6, 0xd0b14a, 0x5cc0d0, 0xc9806c,
        ];
        Color::hex(if self.dark { D[i % 8] } else { L[i % 8] })
    }
}

/// Scena completă.
#[derive(Clone, Debug)]
pub struct Scene {
    pub w: f32,
    pub h: f32,
    pub bg: Paint,
    pub family: &'static str,
    pub skin: &'static str,
    pub dark: bool,
    pub items: Vec<Prim>,
    pub hits: Vec<Hit>,
    /// mesaj scurt de stare / instrucțiune (opțional)
    pub caption: String,
    /// culorile de marcaj (indiciu legal, ultima mutare, selecție, cerneală, estompat)
    pub marks: [Color; 5],
    /// mutările legale pe care le-a văzut constructorul (pentru compunerea click-urilor)
    pub legal: Vec<String>,
    pub tk: crate::tk::Tk,
    /// stil „plat” (vedere 2D de sus, fără umbre / gradiente): vezi [`crate::flat`]; backend-urile desenează
    /// jetoanele, cărțile, zarurile și panourile în varianta plată
    pub flat: bool,
}

impl Scene {
    pub fn new(w: f32, h: f32, th: &Theme) -> Scene {
        Scene {
            w,
            h,
            bg: Paint::Solid(th.bg),
            family: "generic",
            skin: "generic",
            dark: th.dark,
            items: Vec::new(),
            hits: Vec::new(),
            caption: String::new(),
            marks: [th.hint, th.last, th.gold, th.ink, th.dim],
            legal: Vec::new(),
            tk: crate::tk::Tk::plain(),
            flat: false,
        }
    }

    /// Procesează click-ul pe zona `i` având selecția curentă `pick`.
    pub fn click(&self, pick: &[String], i: usize) -> crate::compose::Click {
        use crate::compose::{click_f, Click};
        let Some(h) = self.hits.get(i) else {
            return Click::Reset;
        };
        if let Some(m) = &h.mv {
            return Click::Play(m.clone());
        }
        let tk = self.tk;
        click_f(&|m| tk.tokens(m), &self.legal, pick, &h.tok)
    }

    pub fn push(&mut self, p: Prim) {
        self.items.push(p);
    }
    pub fn hit(
        &mut self,
        shape: Shape,
        tok: impl Into<String>,
        mv: Option<String>,
        label: impl Into<String>,
    ) {
        self.hits.push(Hit {
            shape,
            tok: tok.into(),
            mv,
            label: label.into(),
        });
    }
    /// Indicele zonei de la `(x, y)`; ultimele adăugate au prioritate (sunt „deasupra”).
    pub fn hit_at(&self, x: f32, y: f32) -> Option<usize> {
        (0..self.hits.len())
            .rev()
            .find(|&i| self.hits[i].shape.contains(x, y))
    }

    // ───── scurtături de desen ─────
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Paint) {
        self.push(Prim::Rect {
            x,
            y,
            w,
            h,
            r,
            fill,
            stroke: None,
            shadow: 0.0,
        });
    }
    pub fn rect_s(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        fill: Paint,
        stroke: Stroke,
        shadow: f32,
    ) {
        self.push(Prim::Rect {
            x,
            y,
            w,
            h,
            r,
            fill,
            stroke: Some(stroke),
            shadow,
        });
    }
    pub fn circle(&mut self, x: f32, y: f32, r: f32, fill: Paint) {
        self.push(Prim::Circle {
            x,
            y,
            r,
            fill,
            stroke: None,
            shadow: 0.0,
        });
    }
    pub fn circle_s(&mut self, x: f32, y: f32, r: f32, fill: Paint, stroke: Stroke, shadow: f32) {
        self.push(Prim::Circle {
            x,
            y,
            r,
            fill,
            stroke: Some(stroke),
            shadow,
        });
    }
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, color: Color) {
        self.push(Prim::Line {
            x1,
            y1,
            x2,
            y2,
            w,
            color,
            dash: false,
        });
    }
    pub fn text(
        &mut self,
        x: f32,
        y: f32,
        s: &str,
        size: f32,
        color: Color,
        align: Align,
        bold: bool,
    ) {
        self.push(Prim::Text {
            x,
            y,
            s: s.to_string(),
            size,
            color,
            align,
            bold,
            mono: false,
        });
    }

    /// Serializare JSON (fără dependențe): `{w,h,bg,fam,skin,dark,cap,items:[…],hits:[…]}`.
    pub fn to_json(&self) -> String {
        let mut o = String::with_capacity(4096);
        o.push('{');
        o.push_str(&format!(
            "\"w\":{},\"h\":{},\"bg\":{},\"fam\":{},\"skin\":{},\"dark\":{},\"flat\":{},\"cap\":{},\"mk\":[{},{},{},{},{}],\"items\":[",
            Jn(self.w),
            Jn(self.h),
            paint_json(&self.bg),
            jstr(self.family),
            jstr(self.skin),
            self.dark,
            self.flat,
            jstr(&self.caption),
            col_json(self.marks[0]),
            col_json(self.marks[1]),
            col_json(self.marks[2]),
            col_json(self.marks[3]),
            col_json(self.marks[4])
        ));
        for (i, p) in self.items.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            prim_json(p, &mut o);
        }
        o.push_str("],\"hits\":[");
        for (i, h) in self.hits.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let sh = match h.shape {
                Shape::Rect(x, y, w, hh) => {
                    format!("[\"r\",{},{},{},{}]", Jn(x), Jn(y), Jn(w), Jn(hh))
                }
                Shape::Circle(x, y, r) => format!("[\"c\",{},{},{}]", Jn(x), Jn(y), Jn(r)),
            };
            o.push_str(&format!(
                "{{\"s\":{},\"t\":{},\"m\":{},\"l\":{}}}",
                sh,
                jstr(&h.tok),
                h.mv.as_deref().map(jstr).unwrap_or_else(|| "null".into()),
                jstr(&h.label)
            ));
        }
        o.push_str("]}");
        o
    }
}

fn col_json(c: Color) -> String {
    jstr(&c.css())
}

fn paint_json(p: &Paint) -> String {
    match *p {
        Paint::None => "null".into(),
        Paint::Solid(c) => col_json(c),
        Paint::VGrad(a, b) => format!("[\"v\",{},{}]", col_json(a), col_json(b)),
        Paint::Radial(a, b) => format!("[\"r\",{},{}]", col_json(a), col_json(b)),
    }
}

fn stroke_json(s: &Option<Stroke>) -> String {
    match s {
        None => "null".into(),
        Some(s) => format!("[{},{}]", col_json(s.color), Jn(s.w)),
    }
}

fn al(a: Align) -> &'static str {
    match a {
        Align::Left => "l",
        Align::Center => "c",
        Align::Right => "r",
    }
}

fn face_json(f: &CardFace) -> String {
    match f {
        CardFace::Back => "{\"k\":\"back\"}".into(),
        CardFace::Generic { text, tint } => {
            format!("{{\"k\":\"gen\",\"t\":{},\"i\":{}}}", jstr(text), tint)
        }
        CardFace::Std(c) => {
            use crate::cards::{Deck, Rank, Suit};
            let deck = match c.deck {
                Deck::French => "fr",
                Deck::Italian => "it",
                Deck::Spanish => "es",
                Deck::Tarot => "ta",
            };
            let suit = match c.suit {
                None => "",
                Some(Suit::Hearts) => "H",
                Some(Suit::Diamonds) => "D",
                Some(Suit::Clubs) => "C",
                Some(Suit::Spades) => "S",
                Some(Suit::Coins) => "o",
                Some(Suit::Cups) => "u",
                Some(Suit::Swords) => "e",
                Some(Suit::Batons) => "b",
            };
            let (rk, rn) = match c.rank {
                Rank::Ace => ("A", 1),
                Rank::Num(n) => ("N", n as i32),
                Rank::Jack => ("J", 0),
                Rank::Queen => ("Q", 0),
                Rank::King => ("K", 0),
                Rank::Knight => ("C", 0),
                Rank::Joker => ("X", 0),
                Rank::Trump(n) => ("T", n as i32),
                Rank::Excuse => ("E", 0),
            };
            format!("{{\"k\":\"std\",\"d\":\"{deck}\",\"s\":\"{suit}\",\"r\":\"{rk}\",\"n\":{rn}}}")
        }
    }
}

fn prim_json(p: &Prim, o: &mut String) {
    use std::fmt::Write;
    match p {
        Prim::Rect {
            x,
            y,
            w,
            h,
            r,
            fill,
            stroke,
            shadow,
        } => {
            let _ = write!(
                o,
                "[\"rect\",{},{},{},{},{},{},{},{}]",
                Jn(*x),
                Jn(*y),
                Jn(*w),
                Jn(*h),
                Jn(*r),
                paint_json(fill),
                stroke_json(stroke),
                Jn(*shadow)
            );
        }
        Prim::Circle {
            x,
            y,
            r,
            fill,
            stroke,
            shadow,
        } => {
            let _ = write!(
                o,
                "[\"circ\",{},{},{},{},{},{}]",
                Jn(*x),
                Jn(*y),
                Jn(*r),
                paint_json(fill),
                stroke_json(stroke),
                Jn(*shadow)
            );
        }
        Prim::Line {
            x1,
            y1,
            x2,
            y2,
            w,
            color,
            dash,
        } => {
            let _ = write!(
                o,
                "[\"line\",{},{},{},{},{},{},{}]",
                Jn(*x1),
                Jn(*y1),
                Jn(*x2),
                Jn(*y2),
                Jn(*w),
                col_json(*color),
                dash
            );
        }
        Prim::Poly {
            pts,
            fill,
            stroke,
            shadow,
        } => {
            let pp: Vec<String> = pts
                .iter()
                .map(|(x, y)| format!("{},{}", Jn(*x), Jn(*y)))
                .collect();
            let _ = write!(
                o,
                "[\"poly\",[{}],{},{},{}]",
                pp.join(","),
                paint_json(fill),
                stroke_json(stroke),
                Jn(*shadow)
            );
        }
        Prim::Text {
            x,
            y,
            s,
            size,
            color,
            align,
            bold,
            mono,
        } => {
            let _ = write!(
                o,
                "[\"text\",{},{},{},{},{},\"{}\",{},{}]",
                Jn(*x),
                Jn(*y),
                jstr(s),
                Jn(*size),
                col_json(*color),
                al(*align),
                bold,
                mono
            );
        }
        Prim::Card {
            x,
            y,
            w,
            h,
            face,
            state,
        } => {
            let _ = write!(
                o,
                "[\"card\",{},{},{},{},{},\"{}\"]",
                Jn(*x),
                Jn(*y),
                Jn(*w),
                Jn(*h),
                face_json(face),
                state.code()
            );
        }
        Prim::Die {
            x,
            y,
            size,
            value,
            state,
            tint,
        } => {
            let _ = write!(
                o,
                "[\"die\",{},{},{},{},\"{}\",{}]",
                Jn(*x),
                Jn(*y),
                Jn(*size),
                value,
                state.code(),
                col_json(*tint)
            );
        }
        Prim::Domino {
            x,
            y,
            w,
            h,
            a,
            b,
            state,
        } => {
            let _ = write!(
                o,
                "[\"domino\",{},{},{},{},{},{},\"{}\"]",
                Jn(*x),
                Jn(*y),
                Jn(*w),
                Jn(*h),
                a,
                b,
                state.code()
            );
        }
        Prim::Token {
            x,
            y,
            r,
            shape,
            color,
            glyph,
            state,
        } => {
            let _ = write!(
                o,
                "[\"token\",{},{},{},\"{}\",{},{},\"{}\"]",
                Jn(*x),
                Jn(*y),
                Jn(*r),
                shape.code(),
                col_json(*color),
                jstr(glyph),
                state.code()
            );
        }
        Prim::Gauge {
            x,
            y,
            w,
            h,
            value,
            max,
            color,
            label,
        } => {
            let _ = write!(
                o,
                "[\"gauge\",{},{},{},{},{},{},{},{}]",
                Jn(*x),
                Jn(*y),
                Jn(*w),
                Jn(*h),
                Jn(*value),
                Jn(*max),
                col_json(*color),
                jstr(label)
            );
        }
        Prim::Panel {
            x,
            y,
            w,
            h,
            title,
            fill,
        } => {
            let _ = write!(
                o,
                "[\"panel\",{},{},{},{},{},{}]",
                Jn(*x),
                Jn(*y),
                Jn(*w),
                Jn(*h),
                jstr(title),
                paint_json(fill)
            );
        }
    }
}
