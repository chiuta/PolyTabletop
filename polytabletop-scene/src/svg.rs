//! Export SVG static al unei [`Scene`]: temă luminoasă, artă proprie, fără fonturi externe.
//!
//! Ieșirea este compactă: coordonate rotunjite la o zecimală, gradiente și simboluri refolosite
//! prin `<defs>`, linii consecutive unite într-un singur `<path>`, text stilat prin clase CSS.
//! `level` crește simplificarea (0 = complet; 1 = fără umbre și lustru; 2 = fără decor pe cărți
//! și gradiente plate; 3 = coordonate întregi, fără contururi fine).

use crate::scene::*;
use std::collections::HashMap;
use std::fmt::Write;

/// Opțiuni de export.
#[derive(Clone, Copy, Debug)]
pub struct SvgOpts {
    /// lățimea atributului `width` (px); înălțimea păstrează raportul scenei
    pub width: f32,
    /// nivel de simplificare 0..=6
    pub level: u8,
}

impl Default for SvgOpts {
    fn default() -> Self {
        SvgOpts {
            width: 560.0,
            level: 0,
        }
    }
}

const SANS: &str = "system-ui,-apple-system,'Segoe UI',Roboto,'Helvetica Neue',Arial,'Noto Sans','DejaVu Sans',sans-serif";
const SERIF: &str = "Georgia,'Times New Roman','Noto Serif','DejaVu Serif',serif";
const MONO: &str = "ui-monospace,Menlo,Consolas,'DejaVu Sans Mono',monospace";

const RED: &str = "#b3261e";
const INK: &str = "#1d1710";
const GOLD: &str = "#c8832a";

struct W {
    lv: u8,
    defs: String,
    grads: HashMap<String, String>,
    syms: HashMap<char, bool>,
    pats: HashMap<String, String>,
    body: String,
    nid: usize,
    marks: [Color; 5],
    has_shadow: bool,
    has_tg: bool,
    shadows_left: i32,
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o
}

fn hexc(c: Color) -> String {
    let (r, g, b) = (c.0, c.1, c.2);
    if r >> 4 == r & 15 && g >> 4 == g & 15 && b >> 4 == b & 15 {
        format!("#{:x}{:x}{:x}", r & 15, g & 15, b & 15)
    } else {
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

impl W {
    fn n(&self, v: f32) -> String {
        let v = if v.is_finite() { v } else { 0.0 };
        let p = if self.lv >= 3 { 1.0 } else { 10.0 };
        let r = (v * p).round() / p;
        if r == 0.0 {
            return "0".into();
        }
        if r == r.trunc() {
            return format!("{}", r as i64);
        }
        let s = format!("{r:.1}");
        if let Some(t) = s.strip_prefix("0.") {
            format!(".{t}")
        } else if let Some(t) = s.strip_prefix("-0.") {
            format!("-.{t}")
        } else {
            s
        }
    }
    fn op(a: u8) -> String {
        let v = (a as f32 / 255.0 * 100.0).round() / 100.0;
        let s = format!("{v}");
        s.strip_prefix('0').map(|t| t.to_string()).unwrap_or(s)
    }
    /// ` fill=".." [fill-opacity=".."]` pentru o culoare.
    fn fc(&self, c: Color) -> String {
        if c.3 == 255 {
            format!(" fill=\"{}\"", hexc(c))
        } else if c.3 == 0 {
            " fill=\"none\"".into()
        } else {
            format!(" fill=\"{}\" fill-opacity=\"{}\"", hexc(c), Self::op(c.3))
        }
    }
    fn sc(&self, c: Color, w: f32) -> String {
        let mut s = format!(" stroke=\"{}\"", hexc(c));
        if c.3 != 255 {
            let _ = write!(s, " stroke-opacity=\"{}\"", Self::op(c.3));
        }
        let _ = write!(s, " stroke-width=\"{}\"", self.n(w));
        s
    }
    fn stop(c: Color, off: &str) -> String {
        let mut s = format!("<stop{} stop-color=\"{}\"", off, hexc(c));
        if c.3 != 255 {
            let _ = write!(s, " stop-opacity=\"{}\"", Self::op(c.3));
        }
        s.push_str("/>");
        s
    }
    fn grad(&mut self, kind: char, a: Color, b: Color) -> String {
        let key = format!("{kind}{}{}", hexc(a), hexc(b));
        let key = format!("{key}{}{}", a.3, b.3);
        if let Some(id) = self.grads.get(&key) {
            return format!("url(#{id})");
        }
        let id = format!("g{}", self.nid);
        self.nid += 1;
        let head = match kind {
            'v' => format!("<linearGradient id=\"{id}\" x2=\"0\" y2=\"1\">"),
            'd' => format!("<linearGradient id=\"{id}\" x2=\"1\" y2=\"1\">"),
            'h' => format!("<linearGradient id=\"{id}\">"),
            _ => format!("<radialGradient id=\"{id}\" fx=\".36\" fy=\".3\" r=\".75\">"),
        };
        let tail = if kind == 'r' {
            "</radialGradient>"
        } else {
            "</linearGradient>"
        };
        let _ = write!(
            self.defs,
            "{head}{}{}{tail}",
            Self::stop(a, ""),
            Self::stop(b, " offset=\"1\"")
        );
        self.grads.insert(key, id.clone());
        format!("url(#{id})")
    }
    fn paint(&mut self, p: Paint) -> String {
        match p {
            Paint::None => " fill=\"none\"".into(),
            Paint::Solid(c) => self.fc(c),
            Paint::VGrad(a, b) => {
                if self.lv >= 2 {
                    self.fc(p.base())
                } else {
                    format!(" fill=\"{}\"", self.grad('v', a, b))
                }
            }
            Paint::Radial(a, b) => {
                if self.lv >= 2 {
                    self.fc(p.base())
                } else {
                    format!(" fill=\"{}\"", self.grad('r', a, b))
                }
            }
        }
    }
    fn shadow_attr(&mut self, sh: f32) -> &'static str {
        if sh > 0.0 && self.lv == 0 && self.shadows_left > 0 {
            self.shadows_left -= 1;
            self.has_shadow = true;
            " filter=\"url(#sh)\""
        } else {
            ""
        }
    }
    fn stroke_opt(&self, s: &Option<Stroke>) -> String {
        match s {
            Some(s) if self.lv < 6 && (self.lv < 3 || s.w >= 1.0) => self.sc(s.color, s.w),
            _ => String::new(),
        }
    }
    fn ring(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, st: State) {
        let (ci, lw, d) = match st {
            State::Hint => (0, 2.6, 1.5),
            State::Selected => (1, 3.4, 2.0),
            State::Last => (2, 2.6, 1.5),
            _ => return,
        };
        let c = self.marks[ci];
        let _ = write!(
            self.body,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\"{}/>",
            self.n(x - d),
            self.n(y - d),
            self.n(w + 2.0 * d),
            self.n(h + 2.0 * d),
            self.n(r + d),
            self.sc(c, lw)
        );
    }
    fn text(&mut self, x: f32, y: f32, s: &str, size: f32, col: Color, al: char, cls: &str) {
        if s.is_empty() || (self.lv >= 5 && size < 8.0) {
            return;
        }
        let a = match al {
            'l' => " l",
            'r' => " r",
            _ => "",
        };
        let _ = write!(
            self.body,
            "<text class=\"t{cls}{a}\" x=\"{}\" y=\"{}\" font-size=\"{}\"{}>{}</text>",
            self.n(x),
            self.n(y),
            self.n(size),
            self.fc(col),
            esc(s)
        );
    }

    // ───────── simboluri de culoare de carte ─────────
    fn sym(&mut self, k: char) -> bool {
        if self.syms.contains_key(&k) {
            return true;
        }
        let d = match k {
            'H' => format!("<path id=\"sH\" fill=\"{RED}\" d=\"M0 .9C-1.2 .1-.8-.9 0-.4C.8-.9 1.2 .1 0 .9Z\"/>"),
            'D' => format!("<path id=\"sD\" fill=\"{RED}\" d=\"M0-1L.7 0 0 1-.7 0Z\"/>"),
            'S' => format!("<path id=\"sS\" fill=\"{INK}\" d=\"M0-1C1.5-.1 .9 .85 .1 .5Q.1 .85 .5 1H-.5Q-.1 .85-.1 .5C-.9 .85-1.5-.1 0-1Z\"/>"),
            'C' => format!("<path id=\"sC\" fill=\"{INK}\" d=\"M-.42-.45a.42 .42 0 1 0 .84 0a.42 .42 0 1 0-.84 0M-.87 .2a.42 .42 0 1 0 .84 0a.42 .42 0 1 0-.84 0M.03 .2a.42 .42 0 1 0 .84 0a.42 .42 0 1 0-.84 0M0 0L-.1 1H.1Z\"/>"),
            'o' => {
                let g = self.grad(
                    'r',
                    Color::hex(0xf0c25a),
                    Color::hex(0xa8651a),
                );
                format!("<g id=\"so\" stroke=\"#6b3d0c\" stroke-width=\".1\"><circle r=\"1\" fill=\"{g}\"/><circle r=\".62\" fill=\"none\"/><path fill=\"#6b3d0c\" stroke=\"none\" d=\"{}\"/></g>", star_d(0.0, 0.0, 0.38, 5, 0.45, 1.0))
            }
            'u' => format!("<g id=\"su\" fill=\"{RED}\"><path d=\"M-.9-.8H.9Q.9 .2 0 .35Q-.9 .2-.9-.8Z\"/><path d=\"M-.1 .3h.2v.45h-.2z\"/><ellipse cy=\".85\" rx=\".55\" ry=\".14\"/></g>"),
            'e' => "<g id=\"se\" fill=\"#3b4a5a\" stroke=\"#3b4a5a\"><path stroke=\"none\" d=\"M0-1L.2 .35H-.2Z\"/><path stroke-width=\".25\" d=\"M-.62 .38H.62\"/><path stroke-width=\".2\" d=\"M0 .38V.95\"/></g>".to_string(),
            'b' => "<g id=\"sb\" stroke-linecap=\"round\"><path stroke=\"#7a4e1d\" stroke-width=\".5\" d=\"M-.45 .85L.45-.85\"/><path stroke=\"#a97a3a\" stroke-width=\".12\" d=\"M-.45 .85L.45-.85\"/></g>".to_string(),
            _ => return false,
        };
        self.defs.push_str(&d);
        self.syms.insert(k, true);
        true
    }
    fn suit(&mut self, k: &str, x: f32, y: f32, r: f32) {
        let Some(c) = k.chars().next() else { return };
        if !self.sym(c) {
            return;
        }
        let _ = write!(
            self.body,
            "<use href=\"#s{c}\" transform=\"matrix({r:.2} 0 0 {r:.2} {} {})\"/>",
            self.n(x),
            self.n(y),
            r = r
        );
    }
}

fn star_d(cx: f32, cy: f32, r: f32, n: u32, inner: f32, _s: f32) -> String {
    let mut d = String::new();
    for i in 0..n * 2 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / n as f32;
        let rad = if i % 2 == 1 { r * inner } else { r };
        let (px, py) = (cx + a.cos() * rad, cy + a.sin() * rad);
        let _ = write!(d, "{}{:.2} {:.2}", if i == 0 { "M" } else { "L" }, px, py);
    }
    d.push('Z');
    d
}

fn rr_d(w: &W, x: f32, y: f32, ww: f32, hh: f32, r: f32) -> String {
    // dreptunghi rotunjit ca path (pentru decupaje)
    let r = r.min(ww / 2.0).min(hh / 2.0).max(0.0);
    format!(
        "M{} {}h{}a{r2} {r2} 0 0 1 {r2} {r2}v{}a{r2} {r2} 0 0 1-{r2} {r2}h-{}a{r2} {r2} 0 0 1-{r2}-{r2}v-{}a{r2} {r2} 0 0 1 {r2}-{r2}Z",
        w.n(x + r),
        w.n(y),
        w.n(ww - 2.0 * r),
        w.n(hh - 2.0 * r),
        w.n(ww - 2.0 * r),
        w.n(hh - 2.0 * r),
        r2 = w.n(r)
    )
}

fn dp(pts: &[(f32, f32)], eps: f32, keep: &mut [bool], a: usize, b: usize) {
    if b <= a + 1 {
        return;
    }
    let (ax, ay) = pts[a];
    let (bx, by) = pts[b];
    let (dx, dy) = (bx - ax, by - ay);
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let (mut mi, mut md) = (a, -1.0f32);
    for i in a + 1..b {
        let d = ((pts[i].0 - ax) * dy - (pts[i].1 - ay) * dx).abs() / len;
        let d = if len < 1e-3 {
            ((pts[i].0 - ax).powi(2) + (pts[i].1 - ay).powi(2)).sqrt()
        } else {
            d
        };
        if d > md {
            md = d;
            mi = i;
        }
    }
    if md > eps {
        keep[mi] = true;
        dp(pts, eps, keep, a, mi);
        dp(pts, eps, keep, mi, b);
    }
}

/// Poligon închis, simplificat (Douglas–Peucker) și scris cu coordonate relative.
fn poly_d(w: &W, pts: &[(f32, f32)]) -> String {
    let eps = [0.12f32, 0.35, 0.6, 1.0, 1.4, 2.0, 2.0][w.lv as usize];
    let mut p: Vec<(f32, f32)> = pts.to_vec();
    if p.len() > 8 {
        let n = p.len();
        let mut keep = vec![false; n];
        keep[0] = true;
        keep[n - 1] = true;
        // împarte în două jumătăți pentru a trata corect poligonul închis
        let m = n / 2;
        keep[m] = true;
        dp(&p, eps, &mut keep, 0, m);
        dp(&p, eps, &mut keep, m, n - 1);
        p = p
            .iter()
            .zip(keep)
            .filter(|(_, k)| *k)
            .map(|(q, _)| *q)
            .collect();
    }
    let pr = if w.lv >= 3 { 1.0 } else { 10.0 };
    let q = |v: f32| (v * pr).round() as i64;
    let mut d = String::new();
    let (mut cx, mut cy) = (0i64, 0i64);
    for (i, (x, y)) in p.iter().enumerate() {
        let (ix, iy) = (q(*x), q(*y));
        if i == 0 {
            let _ = write!(d, "M{} {}l", w.n(*x), w.n(*y));
        } else {
            let (dx, dy) = (ix - cx, iy - cy);
            if dx == 0 && dy == 0 {
                continue;
            }
            for v in [dx, dy] {
                let t = w.n(v as f32 / pr);
                if !d.ends_with('l') && !t.starts_with('-') {
                    d.push(' ');
                }
                d.push_str(&t);
            }
        }
        cx = ix;
        cy = iy;
    }
    d.push('z');
    d
}

fn token_geom(w: &W, shape: TokenShape, x: f32, y: f32, r: f32) -> (String, bool) {
    // întoarce (element fără atribute de pictură, închis cu "/>" de apelant) — prefixul
    match shape {
        TokenShape::Cube => (
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"",
                w.n(x - r * 0.85),
                w.n(y - r * 0.85),
                w.n(r * 1.7),
                w.n(r * 1.7),
                w.n(r * 0.3)
            ),
            true,
        ),
        TokenShape::Hex => {
            let pts: Vec<(f32, f32)> = (0..6)
                .map(|i| {
                    let a = std::f32::consts::PI / 3.0 * i as f32 - std::f32::consts::PI / 6.0;
                    (x + a.cos() * r, y + a.sin() * r)
                })
                .collect();
            (format!("<path d=\"{}\"", poly_d(w, &pts)), true)
        }
        TokenShape::Diamond => (
            format!(
                "<path d=\"{}\"",
                poly_d(
                    w,
                    &[(x, y - r), (x + r * 0.72, y), (x, y + r), (x - r * 0.72, y)]
                )
            ),
            true,
        ),
        TokenShape::Tri => (
            format!(
                "<path d=\"{}\"",
                poly_d(
                    w,
                    &[
                        (x, y - r),
                        (x + r * 0.95, y + r * 0.8),
                        (x - r * 0.95, y + r * 0.8)
                    ]
                )
            ),
            true,
        ),
        TokenShape::Meeple => {
            let hr = r * 0.38;
            let body = [
                (x - r * 0.25, y - r * 0.2),
                (x - r * 0.95, y + r * 0.05),
                (x - r * 0.6, y + r * 0.35),
                (x - r * 0.55, y + r * 0.9),
                (x - r * 0.05, y + r * 0.9),
                (x, y + r * 0.45),
                (x + r * 0.05, y + r * 0.9),
                (x + r * 0.55, y + r * 0.9),
                (x + r * 0.6, y + r * 0.35),
                (x + r * 0.95, y + r * 0.05),
                (x + r * 0.25, y - r * 0.2),
            ];
            (
                format!(
                    "<path d=\"M{} {}a{h} {h} 0 1 0 {h2} 0a{h} {h} 0 1 0-{h2} 0{}\"",
                    w.n(x - hr),
                    w.n(y - r * 0.55),
                    poly_d(w, &body),
                    h = w.n(hr),
                    h2 = w.n(hr * 2.0)
                ),
                true,
            )
        }
        TokenShape::Star(n) => {
            let n = (n as u32).max(3);
            (
                format!("<path d=\"{}\"", star_d(x, y, r, n, 0.45, 1.0)),
                true,
            )
        }
        _ => (
            format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"",
                w.n(x),
                w.n(y),
                w.n(r)
            ),
            true,
        ),
    }
}

fn pips_d(w: &W, n: u8, x: f32, y: f32, s: f32, rad: f32) -> String {
    let l: &[(f32, f32)] = match n {
        1 => &[(0.5, 0.5)],
        2 => &[(0.28, 0.28), (0.72, 0.72)],
        3 => &[(0.25, 0.25), (0.5, 0.5), (0.75, 0.75)],
        4 => &[(0.27, 0.27), (0.73, 0.27), (0.27, 0.73), (0.73, 0.73)],
        5 => &[
            (0.27, 0.27),
            (0.73, 0.27),
            (0.5, 0.5),
            (0.27, 0.73),
            (0.73, 0.73),
        ],
        6 => &[
            (0.27, 0.25),
            (0.73, 0.25),
            (0.27, 0.5),
            (0.73, 0.5),
            (0.27, 0.75),
            (0.73, 0.75),
        ],
        _ => &[],
    };
    let mut d = String::new();
    for (px, py) in l {
        let _ = write!(
            d,
            "M{} {}a{r} {r} 0 1 0 {r2} 0a{r} {r} 0 1 0-{r2} 0",
            w.n(x + px * s - rad),
            w.n(y + py * s),
            r = w.n(rad),
            r2 = w.n(rad * 2.0)
        );
    }
    d
}

const PIPS10: [&[(f32, f32)]; 11] = [
    &[],
    &[(0.5, 0.5)],
    &[(0.5, 0.12), (0.5, 0.88)],
    &[(0.5, 0.12), (0.5, 0.5), (0.5, 0.88)],
    &[(0.25, 0.12), (0.75, 0.12), (0.25, 0.88), (0.75, 0.88)],
    &[
        (0.25, 0.12),
        (0.75, 0.12),
        (0.5, 0.5),
        (0.25, 0.88),
        (0.75, 0.88),
    ],
    &[
        (0.25, 0.12),
        (0.75, 0.12),
        (0.25, 0.5),
        (0.75, 0.5),
        (0.25, 0.88),
        (0.75, 0.88),
    ],
    &[
        (0.25, 0.12),
        (0.75, 0.12),
        (0.5, 0.31),
        (0.25, 0.5),
        (0.75, 0.5),
        (0.25, 0.88),
        (0.75, 0.88),
    ],
    &[
        (0.25, 0.12),
        (0.75, 0.12),
        (0.5, 0.31),
        (0.25, 0.5),
        (0.75, 0.5),
        (0.5, 0.69),
        (0.25, 0.88),
        (0.75, 0.88),
    ],
    &[
        (0.25, 0.1),
        (0.75, 0.1),
        (0.25, 0.37),
        (0.75, 0.37),
        (0.5, 0.5),
        (0.25, 0.63),
        (0.75, 0.63),
        (0.25, 0.9),
        (0.75, 0.9),
    ],
    &[
        (0.25, 0.1),
        (0.75, 0.1),
        (0.5, 0.24),
        (0.25, 0.37),
        (0.75, 0.37),
        (0.25, 0.63),
        (0.75, 0.63),
        (0.5, 0.76),
        (0.25, 0.9),
        (0.75, 0.9),
    ],
];

fn lum(c: Color) -> f32 {
    c.0 as f32 * 0.3 + c.1 as f32 * 0.59 + c.2 as f32 * 0.11
}

impl W {
    fn card(&mut self, x: f32, y: f32, w: f32, h: f32, face: &CardFace, st: State) {
        use crate::cards::{Deck, Rank, Suit};
        let r = w.min(h) * 0.11;
        let dim = st == State::Dim;
        if dim {
            self.body.push_str("<g opacity=\".5\">");
        }
        let back = matches!(face, CardFace::Back);
        if back {
            let sh = self.shadow_attr(4.0);
            let _ = write!(
                self.body,
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"#2a2010\"{sh}/>",
                self.n(x),
                self.n(y),
                self.n(w),
                self.n(h),
                self.n(r)
            );
            let (ix, iy, iw, ih) = (x + w * 0.07, y + w * 0.07, w * 0.86, h - w * 0.14);
            let f = if self.lv >= 2 {
                " fill=\"#52211a\"".to_string()
            } else {
                format!(
                    " fill=\"{}\"",
                    self.grad('v', Color::hex(0x6b2a22), Color::hex(0x3a1612))
                )
            };
            let _ = write!(
                self.body,
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"{f}/>",
                self.n(ix),
                self.n(iy),
                self.n(iw),
                self.n(ih),
                self.n(r * 0.7)
            );
            if self.lv < 2 {
                let s = (w * 0.22).max(2.0);
                let key = format!("{}", self.n(s));
                let id = if let Some(id) = self.pats.get(&key) {
                    id.clone()
                } else {
                    let id = format!("p{}", self.nid);
                    self.nid += 1;
                    let _ = write!(
                        self.defs,
                        "<pattern id=\"{id}\" width=\"{s}\" height=\"{s}\" patternUnits=\"userSpaceOnUse\"><path d=\"M0 0L{s} {s}M{s} 0L0 {s}\" stroke=\"#f0c878\" stroke-opacity=\".35\" fill=\"none\"/></pattern>",
                        s = self.n(s)
                    );
                    self.pats.insert(key, id.clone());
                    id
                };
                let _ = write!(
                    self.body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"url(#{id})\"/>",
                    self.n(ix),
                    self.n(iy),
                    self.n(iw),
                    self.n(ih),
                    self.n(r * 0.7)
                );
            }
            let _ = write!(
                self.body,
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"{GOLD}\" stroke-width=\"1.4\"/>",
                self.n(ix),
                self.n(iy),
                self.n(iw),
                self.n(ih),
                self.n(r * 0.7)
            );
            let _ = write!(
                self.body,
                "<path fill=\"#e8b45a\" d=\"{}\"/>",
                star_d(x + w / 2.0, y + h / 2.0, w * 0.2, 4, 0.4, 1.0)
            );
            if dim {
                self.body.push_str("</g>");
            }
            self.ring(x, y, w, h, r, st);
            return;
        }
        let f = if self.lv >= 2 {
            " fill=\"#f8f0e0\"".to_string()
        } else {
            format!(
                " fill=\"{}\"",
                self.grad('v', Color::hex(0xfffaf0), Color::hex(0xf1e6d0))
            )
        };
        let sh = self.shadow_attr(4.0);
        let _ = write!(
            self.body,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"{f} stroke=\"#b9a88a\"{sh}/>",
            self.n(x),
            self.n(y),
            self.n(w),
            self.n(h),
            self.n(r)
        );
        match face {
            CardFace::Generic { text, tint } => {
                let th = Theme::light();
                let c = th.tint(*tint as usize);
                let _ = write!(
                    self.body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"{}/>",
                    self.n(x + w * 0.08),
                    self.n(y + w * 0.08),
                    self.n(w * 0.84),
                    self.n(h * 0.22),
                    self.n(r * 0.6),
                    self.fc(c)
                );
                let fs = (w * 0.36).min(20.0);
                let est = text.chars().count() as f32 * fs * 0.6;
                let maxw = w * 0.86;
                let tl = if est > maxw {
                    format!(
                        " textLength=\"{}\" lengthAdjust=\"spacingAndGlyphs\"",
                        self.n(maxw)
                    )
                } else {
                    String::new()
                };
                let _ = write!(
                    self.body,
                    "<text class=\"t b\" x=\"{}\" y=\"{}\" font-size=\"{}\" fill=\"{INK}\"{tl}>{}</text>",
                    self.n(x + w / 2.0),
                    self.n(y + h * 0.62),
                    self.n(fs),
                    esc(text)
                );
            }
            CardFace::Std(c) => {
                let sk = match c.suit {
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
                let red = matches!(sk, "H" | "D" | "u");
                let col = Color::hex(if red { 0xb3261e } else { 0x1d1710 });
                let (rk, rn) = match c.rank {
                    Rank::Ace => ('A', 1u8),
                    Rank::Num(n) => ('N', n),
                    Rank::Jack => ('J', 0),
                    Rank::Queen => ('Q', 0),
                    Rank::King => ('K', 0),
                    Rank::Knight => ('C', 0),
                    Rank::Joker => ('X', 0),
                    Rank::Trump(n) => ('T', n),
                    Rank::Excuse => ('E', 0),
                };
                let d = c.deck;
                let mut lab = match rk {
                    'A' => "A".to_string(),
                    'J' => "J".into(),
                    'Q' => "Q".into(),
                    'K' => "K".into(),
                    'C' => match d {
                        Deck::Spanish => "11".into(),
                        _ => "C".into(),
                    },
                    'X' => "Jk".into(),
                    'E' => "Ex".into(),
                    _ => rn.to_string(),
                };
                match (d, rk) {
                    (Deck::Italian, 'J') => lab = "F".into(),
                    (Deck::Italian, 'K') => lab = "R".into(),
                    (Deck::Spanish, 'J') => lab = "10".into(),
                    (Deck::Spanish, 'K') => lab = "12".into(),
                    (Deck::Spanish, 'A') => lab = "1".into(),
                    (Deck::Tarot, 'J') => lab = "V".into(),
                    (Deck::Tarot, 'Q') => lab = "D".into(),
                    (Deck::Tarot, 'K') => lab = "R".into(),
                    (Deck::Tarot, 'A') => lab = "1".into(),
                    _ => {}
                }
                let purple = Color::hex(0x3b2a5e);
                let lc = if rk == 'T' || rk == 'E' { purple } else { col };
                let fs = (w * 0.25).max(9.0);
                let corner = |s: &mut W| {
                    s.text(
                        x + w * 0.08,
                        y + h * 0.04 + fs * 0.55,
                        &lab,
                        fs,
                        lc,
                        'l',
                        " s",
                    );
                    if !sk.is_empty() {
                        s.suit(sk, x + w * 0.17, y + h * 0.04 + fs * 1.55, w * 0.1);
                    }
                };
                corner(self);
                if self.lv < 2 {
                    let _ = write!(
                        self.body,
                        "<g transform=\"rotate(180 {} {})\">",
                        self.n(x + w / 2.0),
                        self.n(y + h / 2.0)
                    );
                    corner(self);
                    self.body.push_str("</g>");
                }
                let (ix, iy, iw, ih) = (x + w * 0.2, y + h * 0.2, w * 0.6, h * 0.6);
                let small = (w * 0.17).min(14.0);
                if rk == 'N' && d != Deck::Tarot && (1..=10).contains(&rn) && !sk.is_empty() {
                    let pips = PIPS10[rn as usize];
                    let lim = if self.lv >= 2 { 0 } else { pips.len() };
                    for (px, py) in pips.iter().take(lim) {
                        self.suit(sk, ix + px * iw, iy + py * ih, small);
                    }
                    if lim == 0 {
                        self.suit(sk, x + w / 2.0, y + h / 2.0, w * 0.22);
                    }
                } else if rk == 'A' && !sk.is_empty() {
                    self.suit(sk, x + w / 2.0, y + h / 2.0, w * 0.3);
                } else if matches!(rk, 'J' | 'Q' | 'K' | 'C') {
                    if self.lv < 2 {
                        let _ = write!(
                            self.body,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"none\"{}/>",
                            self.n(ix),
                            self.n(iy),
                            self.n(iw),
                            self.n(ih),
                            self.sc(col, 1.2)
                        );
                    }
                    self.text(x + w / 2.0, y + h * 0.43, &lab, w * 0.4, col, 'c', " s");
                    if !sk.is_empty() {
                        self.suit(sk, x + w / 2.0, y + h * 0.7, w * 0.14);
                    }
                    if (rk == 'K' || rk == 'Q') && self.lv < 2 {
                        let _ = write!(
                            self.body,
                            "<path fill=\"{GOLD}\" d=\"{}\"/>",
                            poly_d(
                                self,
                                &[
                                    (x + w * 0.34, iy + 8.0),
                                    (x + w * 0.38, iy + 1.0),
                                    (x + w * 0.5, iy + 7.0),
                                    (x + w * 0.62, iy + 1.0),
                                    (x + w * 0.66, iy + 8.0)
                                ]
                            )
                        );
                    }
                } else {
                    let cc = if rk == 'X' {
                        Color::hex(0xb3261e)
                    } else {
                        purple
                    };
                    self.text(x + w / 2.0, y + h / 2.0, &lab, w * 0.4, cc, 'c', " s");
                    if self.lv < 2 {
                        let _ = write!(
                            self.body,
                            "<path fill=\"{GOLD}\" d=\"{}\"/>",
                            star_d(x + w / 2.0, y + h * 0.28, w * 0.1, 5, 0.45, 1.0)
                        );
                    }
                }
            }
            CardFace::Back => {}
        }
        if dim {
            self.body.push_str("</g>");
        }
        self.ring(x, y, w, h, r, st);
    }

    fn token(
        &mut self,
        x: f32,
        y: f32,
        r: f32,
        shape: TokenShape,
        color: Color,
        glyph: &str,
        st: State,
    ) {
        let (pre, _) = token_geom(self, shape, x, y, r);
        let dim = st == State::Dim;
        let sw = (r * 0.07).max(1.0);
        let stroke = if self.lv >= 3 {
            String::new()
        } else {
            self.sc(Color(0, 0, 0, 115), sw)
        };
        let op = if dim { " opacity=\".45\"" } else { "" };
        let grp = dim && (self.lv < 1 || !glyph.is_empty());
        if grp {
            self.body.push_str("<g opacity=\".45\">");
        }
        let _ = write!(
            self.body,
            "{pre}{}{stroke}{}/>",
            self.fc(color),
            if grp { "" } else { op }
        );
        if self.lv == 0 {
            if !self.has_tg {
                self.has_tg = true;
                self.defs.push_str("<radialGradient id=\"tg\" cx=\".5\" cy=\".5\" fx=\".32\" fy=\".28\" r=\".6\"><stop stop-color=\"#fff\" stop-opacity=\".55\"/><stop offset=\".35\" stop-color=\"#fff\" stop-opacity=\"0\"/><stop offset=\"1\" stop-opacity=\".28\"/></radialGradient>");
            }
            let _ = write!(self.body, "{pre} fill=\"url(#tg)\"/>");
        }
        if self.lv <= 1 && matches!(shape, TokenShape::Piece | TokenShape::Disc) {
            let _ = write!(
                self.body,
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"#fff\" stroke-opacity=\".35\" stroke-width=\"{}\"/>",
                self.n(x),
                self.n(y),
                self.n(r * 0.78),
                self.n((r * 0.06).max(1.0))
            );
        }
        if !glyph.is_empty() {
            let tc = if lum(color) > 150.0 {
                Color::hex(0x231c12)
            } else {
                Color::hex(0xfbf3e2)
            };
            let fs = r * if glyph.chars().count() > 1 {
                0.95
            } else {
                1.15
            };
            self.text(x, y + r * 0.04, glyph, fs, tc, 'c', " s");
        }
        if grp {
            self.body.push_str("</g>");
        }
        let (ci, lw, d) = match st {
            State::Hint => (0, 2.6, 3.0),
            State::Selected => (1, 3.4, 3.5),
            State::Last => (2, 2.6, 3.0),
            _ => return,
        };
        let c = self.marks[ci];
        let _ = write!(
            self.body,
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\"{}/>",
            self.n(x),
            self.n(y),
            self.n(r + d),
            self.sc(c, lw)
        );
    }
}

/// Exportă scena ca SVG (șir UTF-8 complet, cu `xmlns`).
pub fn to_svg(s: &Scene, o: &SvgOpts) -> String {
    let lv = o.level.min(6);
    let mut w = W {
        lv,
        defs: String::new(),
        grads: HashMap::new(),
        syms: HashMap::new(),
        pats: HashMap::new(),
        body: String::with_capacity(16 * 1024),
        nid: 0,
        marks: s.marks,
        has_shadow: false,
        has_tg: false,
        shadows_left: 60,
    };
    let mut i = 0;
    let items = &s.items;
    while i < items.len() {
        match &items[i] {
            Prim::Line { .. } => {
                // unește seria de linii consecutive: grupate după (culoare, grosime, linie punctată);
                // segmentele care se continuă devin o singură polilinie
                let mut j = i;
                while matches!(items.get(j), Some(Prim::Line { .. })) {
                    j += 1;
                }
                let mut groups: Vec<(
                    String,
                    f32,
                    bool,
                    Color,
                    String,
                    Option<(f32, f32)>,
                    (f32, f32),
                )> = Vec::new();
                for it in &items[i..j] {
                    let Prim::Line {
                        x1,
                        y1,
                        x2,
                        y2,
                        w: lw,
                        color,
                        dash,
                    } = it
                    else {
                        continue;
                    };
                    let key = format!("{}{}{}", w.n(*lw), hexc(*color), color.3);
                    let gi = match groups.iter().position(|g| g.0 == key && g.2 == *dash) {
                        Some(k) => k,
                        None => {
                            groups.push((
                                key,
                                *lw,
                                *dash,
                                *color,
                                String::new(),
                                None,
                                (f32::MAX, 0.0),
                            ));
                            groups.len() - 1
                        }
                    };
                    let g = &mut groups[gi];
                    let cont = matches!(g.5, Some((ex, ey)) if (ex - x1).abs() < 0.05 && (ey - y1).abs() < 0.05);
                    let thr = [0.6f32, 1.5, 2.5, 4.0, 5.0, 6.0, 6.0][w.lv as usize];
                    if cont {
                        if (x2 - g.6 .0).abs() + (y2 - g.6 .1).abs() >= thr {
                            let _ = write!(g.4, "L{} {}", w.n(*x2), w.n(*y2));
                            g.6 = (*x2, *y2);
                        }
                    } else {
                        let _ = write!(g.4, "M{} {}L{} {}", w.n(*x1), w.n(*y1), w.n(*x2), w.n(*y2));
                        g.6 = (*x2, *y2);
                    }
                    g.5 = Some((*x2, *y2));
                }
                for (_, lw, dash, color, d, _, _) in groups {
                    let da = if dash {
                        format!(" stroke-dasharray=\"{0} {0}\"", w.n(lw * 2.0))
                    } else {
                        String::new()
                    };
                    let _ = write!(
                        w.body,
                        "<path class=\"k\" d=\"{d}\" fill=\"none\"{}{da}/>",
                        w.sc(color, lw)
                    );
                }
                i = j;
                continue;
            }
            Prim::Rect {
                r,
                fill: Paint::Solid(_),
                shadow,
                w: w0,
                h: h0,
                ..
            } if *r < 0.05
                && *shadow == 0.0
                && matches!(items.get(i + 1), Some(Prim::Rect { r: r2, fill: Paint::Solid(_), shadow: sh2, w: w2, h: h2, .. })
                        if *r2 < 0.05 && *sh2 == 0.0 && w2 == w0 && h2 == h0) =>
            {
                // serie de celule egale (damă, grile): grupate după stil, un path pe stil
                let mut groups: Vec<(Color, Option<Stroke>, String)> = Vec::new();
                let mut j = i;
                while let Some(Prim::Rect {
                    x,
                    y,
                    w: rw,
                    h,
                    r: r2,
                    fill: Paint::Solid(f2),
                    stroke: s2,
                    shadow: sh2,
                }) = items.get(j)
                {
                    if !(*r2 < 0.05 && *sh2 == 0.0 && rw == w0 && h == h0) {
                        break;
                    }
                    j += 1;
                    if *x + *rw < 0.0 || *y + *h < 0.0 || *x > s.w || *y > s.h {
                        continue;
                    }
                    let gi = match groups.iter().position(|g| g.0 == *f2 && g.1 == *s2) {
                        Some(k) => k,
                        None => {
                            groups.push((*f2, *s2, String::new()));
                            groups.len() - 1
                        }
                    };
                    let _ = write!(
                        groups[gi].2,
                        "M{} {}h{}v{}h-{}z",
                        w.n(*x),
                        w.n(*y),
                        w.n(*rw),
                        w.n(*h),
                        w.n(*rw)
                    );
                }
                for (fc0, st0, d) in groups {
                    let f = w.fc(fc0);
                    let sk = w.stroke_opt(&st0);
                    let _ = write!(w.body, "<path d=\"{d}\"{f}{sk}/>");
                }
                i = j;
                continue;
            }
            Prim::Rect {
                x,
                y,
                w: ww,
                h,
                r,
                fill,
                stroke,
                shadow,
            } => {
                if *x + *ww < 0.0 || *y + *h < 0.0 || *x > s.w || *y > s.h {
                    i += 1;
                    continue;
                }
                let f = w.paint(*fill);
                let sk = w.stroke_opt(stroke);
                let sh = w.shadow_attr(*shadow);
                let rx = if *r > 0.05 {
                    format!(" rx=\"{}\"", w.n((*r).min(ww / 2.0).min(h / 2.0)))
                } else {
                    String::new()
                };
                let _ = write!(
                    w.body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{rx}{f}{sk}{sh}/>",
                    w.n(*x),
                    w.n(*y),
                    w.n(*ww),
                    w.n(*h)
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
                if lv >= 5 && (matches!(fill, Paint::None) || *r < 1.5) {
                    i += 1;
                    continue;
                }
                let f = w.paint(*fill);
                let sk = w.stroke_opt(stroke);
                let sh = w.shadow_attr(*shadow);
                let _ = write!(
                    w.body,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"{f}{sk}{sh}/>",
                    w.n(*x),
                    w.n(*y),
                    w.n(*r)
                );
            }
            Prim::Poly {
                pts,
                fill,
                stroke,
                shadow,
            } => {
                let small = lv >= 5 && {
                    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
                    for (px, py) in pts {
                        x0 = x0.min(*px);
                        x1 = x1.max(*px);
                        y0 = y0.min(*py);
                        y1 = y1.max(*py);
                    }
                    (x1 - x0).max(y1 - y0) < 9.0
                };
                if pts.len() >= 2 && !small {
                    let f = w.paint(*fill);
                    let sk = w.stroke_opt(stroke);
                    let sh = w.shadow_attr(*shadow);
                    let _ = write!(w.body, "<path d=\"{}\"{f}{sk}{sh}/>", poly_d(&w, pts));
                }
            }
            Prim::Text {
                x,
                y,
                s: t,
                size,
                color,
                align,
                bold,
                mono,
            } => {
                let a = match align {
                    Align::Left => 'l',
                    Align::Right => 'r',
                    Align::Center => 'c',
                };
                let cls = format!(
                    "{}{}",
                    if *bold { " b" } else { "" },
                    if *mono { " m" } else { "" }
                );
                w.text(*x, *y, t, *size, *color, a, &cls);
            }
            Prim::Card {
                x,
                y,
                w: cw,
                h,
                face,
                state,
            } => w.card(*x, *y, *cw, *h, face, *state),
            Prim::Die {
                x,
                y,
                size,
                value,
                state,
                tint,
            } => {
                let f = if lv >= 2 {
                    w.fc(tint.lighten(0.5))
                } else {
                    format!(" fill=\"{}\"", w.grad('d', Color::hex(0xffffff), *tint))
                };
                let sh = w.shadow_attr(5.0);
                let _ = write!(
                    w.body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"{f} stroke=\"#503c1e\" stroke-opacity=\".55\" stroke-width=\"1.2\"{sh}/>",
                    w.n(*x),
                    w.n(*y),
                    w.n(*size),
                    w.n(*size),
                    w.n(size * 0.2)
                );
                let d = pips_d(&w, *value, *x, *y, *size, size * 0.085);
                if !d.is_empty() {
                    let _ = write!(w.body, "<path fill=\"#231c12\" d=\"{d}\"/>");
                }
                w.ring(*x, *y, *size, *size, size * 0.2, *state);
            }
            Prim::Domino {
                x,
                y,
                w: dw,
                h,
                a,
                b,
                state,
            } => {
                let f = if lv >= 2 {
                    " fill=\"#f4ead4\"".to_string()
                } else {
                    format!(
                        " fill=\"{}\"",
                        w.grad('h', Color::hex(0xfffaf0), Color::hex(0xeadfc5))
                    )
                };
                let sh = w.shadow_attr(4.0);
                let _ = write!(
                    w.body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"{f} stroke=\"#8a7a58\" stroke-width=\"1.1\"{sh}/>",
                    w.n(*x),
                    w.n(*y),
                    w.n(*dw),
                    w.n(*h),
                    w.n(dw * 0.2)
                );
                let _ = write!(
                    w.body,
                    "<path d=\"M{} {}H{}\" stroke=\"#8a7a58\"/>",
                    w.n(x + dw * 0.12),
                    w.n(y + h / 2.0),
                    w.n(x + dw * 0.88)
                );
                let mut d = String::new();
                for (n, hy) in [(*a, *y), (*b, y + h / 2.0)] {
                    if n <= 6 {
                        d.push_str(&pips_d(
                            &w,
                            n,
                            x + dw * 0.06,
                            hy + h * 0.02,
                            (dw * 0.88).min(h * 0.46),
                            dw * 0.07,
                        ));
                    } else {
                        w.text(
                            x + dw / 2.0,
                            hy + h * 0.25,
                            &n.to_string(),
                            dw * 0.5,
                            Color::hex(0x231c12),
                            'c',
                            " b",
                        );
                    }
                }
                if !d.is_empty() {
                    let _ = write!(w.body, "<path fill=\"#231c12\" d=\"{d}\"/>");
                }
                w.ring(*x, *y, *dw, *h, dw * 0.2, *state);
            }
            Prim::Token {
                x,
                y,
                r,
                shape,
                color,
                glyph,
                state,
            } => w.token(*x, *y, *r, *shape, *color, glyph, *state),
            Prim::Gauge {
                x,
                y,
                w: gw,
                h,
                value,
                max,
                color,
                label,
            } => {
                let _ = write!(
                    w.body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"#000\" fill-opacity=\".14\"/>",
                    w.n(*x),
                    w.n(*y),
                    w.n(*gw),
                    w.n(*h),
                    w.n(h / 2.0)
                );
                let f = if *max > 0.0 {
                    (value / max).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                if f > 0.0 {
                    let fw = h.max(gw * f);
                    let _ = write!(
                        w.body,
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"{}/>",
                        w.n(*x),
                        w.n(*y),
                        w.n(fw),
                        w.n(*h),
                        w.n(h / 2.0),
                        w.fc(*color)
                    );
                    if lv < 2 {
                        let _ = write!(
                            w.body,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"#fff\" fill-opacity=\".28\"/>",
                            w.n(x + 1.0),
                            w.n(y + 1.0),
                            w.n((h - 2.0).max(fw - 2.0)),
                            w.n(h / 2.0 - 0.5),
                            w.n(h / 4.0)
                        );
                    }
                }
                let ink = w.marks[3];
                w.text(
                    x + 4.0,
                    y + h / 2.0,
                    label,
                    (h * 0.9).max(9.0),
                    ink,
                    'l',
                    " s",
                );
            }
            Prim::Panel {
                x,
                y,
                w: pw,
                h,
                title,
                fill,
            } => {
                let f = w.paint(*fill);
                let sh = w.shadow_attr(4.0);
                let _ = write!(
                    w.body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"12\"{f} stroke=\"#000\" stroke-opacity=\".2\"{sh}/>",
                    w.n(*x),
                    w.n(*y),
                    w.n(*pw),
                    w.n(*h)
                );
                let ink = w.marks[3];
                w.text(x + 12.0, y + 16.0, title, 13.0, ink, 'l', " b");
            }
        }
        i += 1;
    }
    let _ = rr_d; // rezervat pentru decupaje
    let width = o.width;
    let height = (s.h * width / s.w.max(1.0)).round();
    let bg = {
        let p = w.paint(s.bg);
        p
    };
    let mut out = String::with_capacity(w.body.len() + w.defs.len() + 1024);
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">",
        w.n(s.w),
        w.n(s.h),
        w.n(width),
        w.n(height)
    );
    let _ = write!(
        out,
        "<style>.t{{font-family:{SANS};text-anchor:middle;dominant-baseline:central}}.s{{font-family:{SERIF}}}.b{{font-weight:700}}.m{{font-family:{MONO}}}.l{{text-anchor:start}}.r{{text-anchor:end}}.k{{stroke-linecap:round}}</style>"
    );
    let (body, css) = if lv >= 4 {
        classify(&w.body)
    } else {
        (w.body.clone(), String::new())
    };
    if !css.is_empty() {
        out.truncate(out.len() - "</style>".len());
        out.push_str(&css);
        out.push_str("</style>");
    }
    out.push_str("<defs>");
    if w.has_shadow {
        out.push_str("<filter id=\"sh\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"150%\"><feDropShadow dx=\"0\" dy=\"1.5\" stdDeviation=\"2.5\" flood-opacity=\".3\"/></filter>");
    }
    out.push_str(&w.defs);
    out.push_str("</defs>");
    let _ = write!(
        out,
        "<rect width=\"{}\" height=\"{}\"{bg}/>",
        w.n(s.w),
        w.n(s.h)
    );
    out.push_str(&body);
    out.push_str("</svg>");
    out
}

/// Parsează ` k="v" k="v"` în perechi; `None` dacă apare altceva.
fn parse_attrs(t: &str) -> Option<Vec<(&str, &str)>> {
    let mut v = Vec::new();
    let mut r = t.trim_start();
    while !r.is_empty() {
        let eq = r.find("=\"")?;
        let key = &r[..eq];
        if !matches!(
            key,
            "fill"
                | "fill-opacity"
                | "stroke"
                | "stroke-opacity"
                | "stroke-width"
                | "stroke-dasharray"
        ) {
            return None;
        }
        let rest = &r[eq + 2..];
        let end = rest.find('"')?;
        v.push((key, &rest[..end]));
        r = rest[end + 1..].trim_start();
    }
    Some(v)
}

/// Mută stilurile (fill/stroke) repetate de cel puțin 3 ori în clase CSS.
fn classify(body: &str) -> (String, String) {
    // pasul 1: numără
    let mut count: HashMap<String, usize> = HashMap::new();
    let split = |tag: &str| -> Option<(usize, usize)> {
        // (început tail, sfârșit tail) în `tag` (fără < >)
        let name_end = tag.find(' ')?;
        if !matches!(&tag[..name_end], "rect" | "circle" | "path" | "text") {
            return None;
        }
        let a = [tag.find(" fill=\""), tag.find(" stroke=\"")]
            .into_iter()
            .flatten()
            .min()?;
        let b = if tag.ends_with('/') {
            tag.len() - 1
        } else {
            tag.len()
        };
        if tag[a..b].len() < 24 {
            return None;
        }
        Some((a, b))
    };
    let mut i = 0;
    let bytes = body.as_bytes();
    let mut tags: Vec<(usize, usize)> = Vec::new();
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let j = body[i..]
                .find('>')
                .map(|k| i + k)
                .unwrap_or(bytes.len() - 1);
            tags.push((i + 1, j));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    for &(a, b) in &tags {
        let tag = &body[a..b];
        if tag.starts_with('/') {
            continue;
        }
        if let Some((x, y)) = split(tag) {
            if parse_attrs(&tag[x..y]).is_some() {
                *count.entry(tag[x..y].to_string()).or_default() += 1;
            }
        }
    }
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut css = String::new();
    let mut keys: Vec<&String> = count
        .iter()
        .filter(|(_, c)| **c >= 3)
        .map(|(k, _)| k)
        .collect();
    keys.sort();
    for k in keys {
        let id = ids.len();
        ids.insert(k.clone(), id);
        let _ = write!(css, ".c{id}{{");
        for (kk, vv) in parse_attrs(k).unwrap() {
            let _ = write!(css, "{kk}:{vv};");
        }
        css.push('}');
    }
    // pasul 2: rescrie
    let mut out = String::with_capacity(body.len());
    let mut last = 0;
    for &(a, b) in &tags {
        out.push_str(&body[last..a]);
        last = b;
        let tag = &body[a..b];
        let mut done = false;
        if !tag.starts_with('/') {
            if let Some((x, y)) = split(tag) {
                if let Some(id) = ids.get(&tag[x..y]) {
                    let head = &tag[..x];
                    if let Some(p) = head.find(" class=\"") {
                        let q = head[p + 9..].find('"').unwrap() + p + 9;
                        let _ = write!(out, "{} c{id}\"{}", &head[..q], &head[q + 1..]);
                    } else {
                        let _ = write!(out, "{head} class=\"c{id}\"");
                    }
                    if tag.ends_with('/') {
                        out.push('/');
                    }
                    done = true;
                }
            }
        }
        if !done {
            out.push_str(tag);
        }
    }
    out.push_str(&body[last..]);
    (out, css)
}
