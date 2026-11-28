//! Motoarele de așezare: transformă blocurile din `doc` în primitive + zone clicabile.
use crate::cards::{self, Role, Slot};
use crate::doc::{Grid, Item};
use crate::scene::*;
use crate::skin::Pal;
use crate::tk::Tk;
use std::collections::{BTreeSet, HashSet};

/// Context comun tuturor motoarelor.
pub struct Ctx<'a> {
    pub tk: Tk,
    pub union: HashSet<String>,
    pub next: BTreeSet<String>,
    pub pick: Vec<String>,
    pub last: HashSet<String>,
    pub th: &'a Theme,
    pub pal: Pal,
    pub fam: &'static str,
    pub skin: &'static str,
    pub style: GridStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridStyle {
    Checker,
    Plain,
    Lines,
}

pub struct Cv<'a> {
    pub sc: Scene,
    pub cx: &'a Ctx<'a>,
    pub w: f32,
    pub y: f32,
    pub claimed: HashSet<String>,
}

pub const M: f32 = 12.0;

pub fn tw(s: &str, size: f32) -> f32 {
    s.chars().count() as f32 * size * 0.56
}

pub fn wrap(text: &str, size: f32, max_w: f32) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for w in text.split_whitespace() {
        let cand = if cur.is_empty() {
            w.to_string()
        } else {
            format!("{cur} {w}")
        };
        if tw(&cand, size) > max_w && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
            cur = w.to_string();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn hash(s: &str) -> usize {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h as usize
}

fn is_p1_label(l: &str) -> Option<bool> {
    let t = l.trim_start();
    let low = t.to_lowercase();
    if low.starts_with("j1")
        || low.starts_with("jucătorul 1")
        || low.starts_with("jucător 1")
        || low.starts_with("mâna jucătorului 1")
        || low.contains("(j1)")
    {
        Some(true)
    } else if low.starts_with("j2")
        || low.starts_with("jucătorul 2")
        || low.starts_with("jucător 2")
        || low.contains("(j2)")
    {
        Some(false)
    } else {
        None
    }
}

impl<'a> Cv<'a> {
    pub fn new(w: f32, cx: &'a Ctx<'a>) -> Cv<'a> {
        let mut sc = Scene::new(w, 100.0, cx.th);
        sc.bg = Paint::VGrad(cx.pal.bg_top, cx.pal.bg_bot);
        Cv {
            sc,
            cx,
            w,
            y: M,
            claimed: HashSet::new(),
        }
    }

    pub(crate) fn state_of(&self, tok: &str) -> State {
        if self.cx.pick.iter().any(|p| p == tok) {
            State::Selected
        } else if self.cx.last.contains(tok) {
            State::Last
        } else if self.cx.next.len() <= 30
            && self.cx.next.contains(tok)
            && self.cx.union.contains(tok)
        {
            State::Hint
        } else {
            State::Normal
        }
    }

    pub(crate) fn add_hit(&mut self, shape: Shape, tok: &str, label: &str) {
        if !tok.is_empty() && self.cx.union.contains(tok) {
            self.claimed.insert(tok.to_string());
            self.sc.hit(shape, tok, None, label);
        }
    }

    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let p = &self.cx.pal;
        self.sc.rect_s(
            x,
            y,
            w,
            h,
            12.0,
            Paint::Solid(p.panel),
            Stroke {
                color: p.panel_edge,
                w: 1.0,
            },
            5.0,
        );
    }

    // ───────── titlu ─────────
    pub fn title(&mut self, t: &str) {
        let p = &self.cx.pal;
        let h = 46.0;
        let x = M;
        let w = self.w - 2.0 * M;
        self.sc.push(Prim::Rect {
            x,
            y: self.y,
            w,
            h,
            r: 14.0,
            fill: Paint::VGrad(p.accent.lighten(0.12), p.accent.darken(0.28)),
            stroke: None,
            shadow: 6.0,
        });
        let ch: String = t
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        self.sc.circle_s(
            x + 26.0,
            self.y + h / 2.0,
            15.0,
            Paint::Solid(Color(255, 255, 255, 40)),
            Stroke {
                color: Color(255, 255, 255, 140),
                w: 1.5,
            },
            0.0,
        );
        self.sc.text(
            x + 26.0,
            self.y + h / 2.0,
            &ch,
            17.0,
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
        let size = if tw(t, 20.0) > w - 70.0 { 15.0 } else { 20.0 };
        let maxc = ((w - 70.0) / (size * 0.56)) as usize;
        let tt: String = if t.chars().count() > maxc {
            t.chars()
                .take(maxc.saturating_sub(1))
                .chain("…".chars())
                .collect()
        } else {
            t.to_string()
        };
        self.sc.text(
            x + 50.0,
            self.y + h / 2.0,
            &tt,
            size,
            Color(255, 255, 255, 255),
            Align::Left,
            true,
        );
        self.y += h + 10.0;
    }

    // ───────── text ─────────
    pub fn note(&mut self, label: &str, text: &str) {
        let size = 14.0;
        let max_w = self.w - 2.0 * M - 16.0;
        let lab = if label.is_empty() {
            String::new()
        } else {
            format!("{label}: ")
        };
        let who = is_p1_label(label);
        let full = format!("{lab}{text}");
        let lines = wrap(&full, size, max_w - if who.is_some() { 16.0 } else { 0.0 });
        let h = lines.len() as f32 * 19.0 + 8.0;
        let p = self.cx.pal.clone();
        if let Some(one) = who {
            let c = if one { self.cx.th.p1 } else { self.cx.th.p2 };
            self.sc.circle_s(
                M + 10.0,
                self.y + 13.0,
                5.5,
                Paint::Solid(c),
                Stroke {
                    color: p.frame,
                    w: 1.0,
                },
                0.0,
            );
        }
        for (i, l) in lines.iter().enumerate() {
            let x = M + 6.0 + if who.is_some() { 16.0 } else { 0.0 };
            let col = if i == 0 && !label.is_empty() {
                p.ink
            } else {
                p.ink.mix(p.dim, 0.35)
            };
            self.sc.text(
                x,
                self.y + 13.0 + i as f32 * 19.0,
                l,
                size,
                col,
                Align::Left,
                i == 0 && !label.is_empty() && lines.len() == 1 && false,
            );
        }
        self.y += h;
    }

    // ───────── jucătorul la mutare / sintaxă ─────────
    pub fn turn(&mut self, who: Option<bool>, text: &str) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let size = 13.0;
        let label = format!("La mutare: {text}");
        let w = (tw(&label, size) + 44.0).min(self.w - 2.0 * M);
        let h = 30.0;
        self.sc.rect_s(
            M,
            self.y,
            w,
            h,
            15.0,
            Paint::VGrad(p.panel, p.panel.mix(p.accent, 0.16)),
            Stroke {
                color: p.accent.a(170),
                w: 1.3,
            },
            3.0,
        );
        let c = match who {
            Some(true) => th.p1,
            Some(false) => th.p2,
            None => p.accent,
        };
        self.sc.circle_s(
            M + 17.0,
            self.y + h / 2.0,
            7.0,
            Paint::Radial(c.lighten(0.3), c),
            Stroke {
                color: p.frame,
                w: 1.2,
            },
            0.0,
        );
        self.sc.text(
            M + 30.0,
            self.y + h / 2.0,
            &label,
            size,
            p.ink,
            Align::Left,
            true,
        );
        self.y += h + 8.0;
    }

    pub fn hint(&mut self, text: &str) {
        let p = self.cx.pal.clone();
        let lines = wrap(text, 11.0, self.w - 2.0 * M - 12.0);
        for (i, l) in lines.iter().take(3).enumerate() {
            self.sc.text(
                M + 6.0,
                self.y + 8.0 + i as f32 * 14.0,
                l,
                11.0,
                p.dim,
                Align::Left,
                false,
            );
        }
        self.y += lines.len().min(3) as f32 * 14.0 + 6.0;
    }

    // ───────── statistici ─────────
    pub fn stats(&mut self, label: &str, items: &[(String, String)]) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let x0 = M;
        let w = self.w - 2.0 * M;
        let who = is_p1_label(label);
        let cell_h = 46.0;
        let gap = 8.0;
        // lățimi
        let widths: Vec<f32> = items
            .iter()
            .map(|(k, v)| {
                let base = tw(k, 11.0).max(tw(v, 17.0)) + 22.0;
                if v.is_empty() {
                    (tw(k, 13.0) + 24.0).clamp(60.0, w - 20.0)
                } else if v.contains('/') {
                    base.max(104.0)
                } else {
                    base.max(70.0)
                }
            })
            .collect();
        // înălțimea totală
        let mut rows: Vec<Vec<usize>> = vec![vec![]];
        let mut cur = 0.0;
        let head_w = if label.is_empty() {
            0.0
        } else {
            (tw(label, 13.0) + 30.0).min(w * 0.4)
        };
        for (i, wi) in widths.iter().enumerate() {
            let avail = w - 16.0 - if rows.len() == 1 { head_w } else { 0.0 };
            if cur + wi > avail && !rows.last().unwrap().is_empty() {
                rows.push(vec![]);
                cur = 0.0;
            }
            rows.last_mut().unwrap().push(i);
            cur += wi + gap;
        }
        let total_h = rows.len() as f32 * (cell_h + gap) + 8.0;
        self.panel(x0, self.y, w, total_h);
        let mut y = self.y + 8.0;
        for (ri, row) in rows.iter().enumerate() {
            let mut x = x0 + 8.0;
            if ri == 0 && !label.is_empty() {
                if let Some(one) = who {
                    let c = if one { th.p1 } else { th.p2 };
                    self.sc.circle_s(
                        x + 6.0,
                        y + cell_h / 2.0,
                        6.0,
                        Paint::Solid(c),
                        Stroke {
                            color: p.frame,
                            w: 1.2,
                        },
                        0.0,
                    );
                    x += 16.0;
                }
                let lab: String = label
                    .chars()
                    .take(((head_w - 10.0) / 7.2).max(4.0) as usize)
                    .collect();
                self.sc
                    .text(x, y + cell_h / 2.0, &lab, 13.0, p.ink, Align::Left, true);
                x += head_w - if who.is_some() { 16.0 } else { 0.0 };
            }
            for &i in row {
                let (k, v) = &items[i];
                let cw = widths[i];
                let col = stat_color(th, k);
                self.sc.rect_s(
                    x,
                    y,
                    cw,
                    cell_h,
                    9.0,
                    Paint::VGrad(p.panel.mix(col, 0.08), p.panel.mix(col, 0.2)),
                    Stroke {
                        color: col.a(150),
                        w: 1.0,
                    },
                    0.0,
                );
                if v.is_empty() {
                    let maxc = ((cw - 14.0) / 7.3) as usize;
                    let kk: String = if k.chars().count() > maxc {
                        k.chars()
                            .take(maxc.saturating_sub(1))
                            .chain("…".chars())
                            .collect()
                    } else {
                        k.clone()
                    };
                    self.sc.text(
                        x + cw / 2.0,
                        y + cell_h / 2.0,
                        &kk,
                        13.0,
                        p.ink,
                        Align::Center,
                        false,
                    );
                } else {
                    self.sc
                        .text(x + 9.0, y + 12.0, k, 11.0, p.dim, Align::Left, false);
                    if let Some((a, b)) = v.split_once('/') {
                        let (fa, fb) = (
                            a.parse::<f32>().unwrap_or(0.0),
                            b.parse::<f32>().unwrap_or(0.0),
                        );
                        self.sc
                            .text(x + 9.0, y + 27.0, v, 15.0, p.ink, Align::Left, true);
                        if fb > 0.0 {
                            self.sc.push(Prim::Gauge {
                                x: x + 9.0,
                                y: y + cell_h - 9.0,
                                w: cw - 18.0,
                                h: 5.0,
                                value: fa,
                                max: fb,
                                color: col,
                                label: String::new(),
                            });
                        }
                    } else {
                        self.sc
                            .text(x + 9.0, y + 30.0, v, 17.0, p.ink, Align::Left, true);
                    }
                }
                x += cw + gap;
            }
            y += cell_h + gap;
        }
        self.y += total_h + 8.0;
    }

    // ───────── zaruri ─────────
    pub fn dice(&mut self, label: &str, values: &[u8]) {
        let p = self.cx.pal.clone();
        if !label.is_empty() {
            self.sc
                .text(M + 4.0, self.y + 8.0, label, 12.0, p.dim, Align::Left, true);
            self.y += 18.0;
        }
        let size = if values.len() > 6 { 38.0 } else { 46.0 };
        let mut x = M + 6.0;
        let mut y = self.y;
        for (i, &v) in values.iter().enumerate() {
            if x + size > self.w - M {
                x = M + 6.0;
                y += size + 10.0;
            }
            let tint = self.cx.th.tint(i % 8).mix(Color(255, 255, 255, 255), 0.8);
            self.sc.push(Prim::Die {
                x,
                y,
                size,
                value: v,
                state: State::Normal,
                tint,
            });
            x += size + 10.0;
        }
        self.y = y + size + 12.0;
    }

    // ───────── domino ─────────
    pub fn dominoes(&mut self, label: &str, pairs: &[(u8, u8)]) {
        let p = self.cx.pal.clone();
        if !label.is_empty() {
            self.sc
                .text(M + 4.0, self.y + 8.0, label, 12.0, p.dim, Align::Left, true);
            self.y += 18.0;
        }
        let (dw, dh) = (30.0, 58.0);
        let mut x = M + 6.0;
        let mut y = self.y;
        for &(a, b) in pairs {
            if x + dw > self.w - M {
                x = M + 6.0;
                y += dh + 10.0;
            }
            let tok = format!("{a}-{b}");
            let st = self.state_of(&tok);
            self.sc.push(Prim::Domino {
                x,
                y,
                w: dw,
                h: dh,
                a,
                b,
                state: st,
            });
            self.add_hit(Shape::Rect(x, y, dw, dh), &tok, &tok);
            x += dw + 8.0;
        }
        self.y = y + dh + 12.0;
    }

    // ───────── jetoane (tiles) / cărți generice ─────────
    pub fn tiles(&mut self, label: &str, toks: &[String]) {
        let p = self.cx.pal.clone();
        if !label.is_empty() {
            self.sc
                .text(M + 4.0, self.y + 8.0, label, 12.0, p.dim, Align::Left, true);
            self.y += 18.0;
        }
        let as_cards = self.cx.fam == "cards";
        let (tw_, th_) = if as_cards { (46.0, 66.0) } else { (40.0, 40.0) };
        let mut x = M + 6.0;
        let mut y = self.y;
        for t in toks {
            if x + tw_ > self.w - M {
                x = M + 6.0;
                y += th_ + 8.0;
            }
            let st = self.state_of(t);
            if as_cards {
                self.sc.push(Prim::Card {
                    x,
                    y,
                    w: tw_,
                    h: th_,
                    face: CardFace::Generic {
                        text: t.clone(),
                        tint: (hash(&t.chars().take(1).collect::<String>()) % 8) as u8,
                    },
                    state: st,
                });
            } else {
                self.tile(x, y, tw_, t, st);
            }
            self.add_hit(Shape::Rect(x, y, tw_, th_), t, t);
            x += tw_ + 7.0;
        }
        self.y = y + th_ + 12.0;
    }

    fn tile(&mut self, x: f32, y: f32, s: f32, t: &str, st: State) {
        let th = self.cx.th;
        let p = self.cx.pal.clone();
        let first = t.chars().next().unwrap_or('?');
        let col = match first {
            'R' => Color::hex(0xc8352b),
            'G' => Color::hex(0x2f8a52),
            'B' => Color::hex(0x2f62b5),
            'Y' => Color::hex(0xd9a21f),
            'P' => Color::hex(0x7e4aa5),
            'O' => Color::hex(0xe07a1f),
            'W' => Color::hex(0xb8b2a2),
            'K' => Color::hex(0x2a2118),
            _ => th.tint(hash(&first.to_string())),
        };
        let stroke = match st {
            State::Hint => Stroke {
                color: th.hint,
                w: 2.5,
            },
            State::Selected => Stroke {
                color: th.last,
                w: 3.0,
            },
            State::Last => Stroke {
                color: th.gold,
                w: 2.5,
            },
            _ => Stroke {
                color: p.panel_edge,
                w: 1.2,
            },
        };
        self.sc.rect_s(
            x,
            y,
            s,
            s,
            9.0,
            Paint::VGrad(Color::hex(0xfffaf0), Color::hex(0xe8dcc0)),
            stroke,
            3.0,
        );
        let rest: String = t.chars().skip(1).collect();
        let digit = rest
            .chars()
            .next()
            .and_then(|c| c.to_digit(10))
            .unwrap_or(0);
        let (cx, cy, r) = (x + s / 2.0, y + s / 2.0 - 3.0, s * 0.25);
        let shape = match digit % 6 {
            1 => TokenShape::Disc,
            2 => TokenShape::Cube,
            3 => TokenShape::Diamond,
            4 => TokenShape::Star(5),
            5 => TokenShape::Hex,
            _ => TokenShape::Tri,
        };
        if first.is_ascii_uppercase() && "RGBYPOWK".contains(first) {
            self.sc.push(Prim::Token {
                x: cx,
                y: cy,
                r,
                shape,
                color: col,
                glyph: String::new(),
                state: State::Normal,
            });
            self.sc.text(
                cx,
                y + s - 7.0,
                t,
                10.0,
                Color::hex(0x3a2f20),
                Align::Center,
                true,
            );
        } else {
            self.sc
                .rect(x + 4.0, y + 4.0, s - 8.0, 5.0, 2.0, Paint::Solid(col));
            self.sc.text(
                cx,
                y + s / 2.0 + 3.0,
                t,
                if t.chars().count() > 2 { 13.0 } else { 16.0 },
                Color::hex(0x2a2118),
                Align::Center,
                true,
            );
        }
    }

    // ───────── liste numerotate (cărți / unități / opțiuni) ─────────
    pub fn items(&mut self, label: &str, items: &[Item]) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        if !label.is_empty() {
            self.sc
                .text(M + 4.0, self.y + 8.0, label, 12.0, p.dim, Align::Left, true);
            self.y += 18.0;
        }
        let avail = self.w - 2.0 * M;
        let gap = 8.0;
        let minw = if items.iter().all(|i| i.text.chars().count() < 18) {
            100.0
        } else {
            178.0
        };
        let cols = (((avail + gap) / (minw + gap)).floor() as usize).clamp(1, items.len().max(1));
        let cw = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
        let mut i = 0;
        while i < items.len() {
            let row = &items[i..(i + cols).min(items.len())];
            // înălțimea rândului
            let layout: Vec<(String, Vec<String>, Option<u32>)> = row
                .iter()
                .map(|it| item_parts(&it.text, cw - 20.0))
                .collect();
            let hh = layout
                .iter()
                .map(|(t, d, _)| {
                    22.0 + wrap(t, 14.0, cw - 44.0).len() as f32 * 17.0
                        + d.len() as f32 * 15.0
                        + 10.0
                })
                .fold(52.0_f32, f32::max);
            for (k, it) in row.iter().enumerate() {
                let x = M + k as f32 * (cw + gap);
                let (title, det, cost) = &layout[k];
                let tok = it.n.to_string();
                let st = self.state_of(&tok);
                let kc = th.tint(hash(det.first().map(|s| s.as_str()).unwrap_or("")));
                let stroke = match st {
                    State::Hint => Stroke {
                        color: th.hint,
                        w: 2.5,
                    },
                    State::Selected => Stroke {
                        color: th.last,
                        w: 3.0,
                    },
                    State::Last => Stroke {
                        color: th.gold,
                        w: 2.5,
                    },
                    _ => Stroke {
                        color: p.panel_edge,
                        w: 1.0,
                    },
                };
                self.sc.rect_s(
                    x,
                    self.y,
                    cw,
                    hh,
                    11.0,
                    Paint::VGrad(p.panel, p.panel.mix(kc, 0.14)),
                    stroke,
                    4.0,
                );
                self.sc
                    .rect(x, self.y + 10.0, 4.0, hh - 20.0, 2.0, Paint::Solid(kc));
                self.sc.circle_s(
                    x + 20.0,
                    self.y + 18.0,
                    11.0,
                    Paint::Solid(p.accent),
                    Stroke {
                        color: Color(255, 255, 255, 120),
                        w: 1.0,
                    },
                    0.0,
                );
                self.sc.text(
                    x + 20.0,
                    self.y + 18.0,
                    &tok,
                    12.0,
                    Color(255, 255, 255, 255),
                    Align::Center,
                    true,
                );
                if let Some(c) = cost {
                    self.sc.circle_s(
                        x + cw - 18.0,
                        self.y + 18.0,
                        11.0,
                        Paint::Radial(th.gold.lighten(0.3), th.gold),
                        Stroke {
                            color: th.gold.darken(0.3),
                            w: 1.0,
                        },
                        0.0,
                    );
                    self.sc.text(
                        x + cw - 18.0,
                        self.y + 18.0,
                        &c.to_string(),
                        12.0,
                        Color::hex(0x2a2118),
                        Align::Center,
                        true,
                    );
                }
                let tl = wrap(title, 14.0, cw - 70.0);
                for (j, l) in tl.iter().enumerate() {
                    self.sc.text(
                        x + 38.0,
                        self.y + 18.0 + j as f32 * 17.0,
                        l,
                        14.0,
                        p.ink,
                        Align::Left,
                        true,
                    );
                }
                let mut dy = self.y + 18.0 + tl.len() as f32 * 17.0 + 4.0;
                if tl.len() == 1 {
                    dy = self.y + 40.0;
                }
                for d in det {
                    self.sc
                        .text(x + 12.0, dy, d, 12.0, p.dim, Align::Left, false);
                    dy += 15.0;
                }
                self.add_hit(
                    Shape::Rect(x, self.y, cw, hh),
                    &tok,
                    &format!("{} {}", it.n, title),
                );
            }
            self.y += hh + gap;
            i += cols;
        }
        self.y += 2.0;
    }

    // ───────── desen ASCII ─────────
    pub fn art(&mut self, lines: &[String]) {
        let p = self.cx.pal.clone();
        let maxc = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
        let avail = self.w - 2.0 * M - 20.0;
        let size = (avail / (maxc * 0.6)).clamp(8.0, 13.0);
        let lh = size * 1.18;
        let h = lines.len() as f32 * lh + 16.0;
        self.sc.rect_s(
            M,
            self.y,
            self.w - 2.0 * M,
            h,
            10.0,
            Paint::Solid(p.panel.mix(p.ink, 0.06)),
            Stroke {
                color: p.panel_edge,
                w: 1.0,
            },
            3.0,
        );
        for (i, l) in lines.iter().enumerate() {
            self.sc.push(Prim::Text {
                x: M + 10.0,
                y: self.y + 10.0 + i as f32 * lh + lh / 2.0,
                s: l.clone(),
                size,
                color: p.ink,
                align: Align::Left,
                bold: false,
                mono: true,
            });
        }
        self.y += h + 8.0;
    }

    // ───────── șir (pistă) ─────────
    pub fn strip(&mut self, label: &str, chars: &[char]) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        if !label.is_empty() {
            self.sc
                .text(M + 4.0, self.y + 8.0, label, 12.0, p.dim, Align::Left, true);
            self.y += 18.0;
        }
        let avail = self.w - 2.0 * M - 12.0;
        let cs = (avail / chars.len() as f32).clamp(14.0, 30.0);
        let per = ((avail / cs).floor() as usize).max(1);
        let rows = chars.len().div_ceil(per);
        let h = rows as f32 * (cs + 3.0) + 10.0;
        self.sc.rect_s(
            M,
            self.y,
            self.w - 2.0 * M,
            h,
            10.0,
            Paint::VGrad(p.sq_a, p.sq_b.mix(p.sq_a, 0.5)),
            Stroke {
                color: p.frame,
                w: 1.5,
            },
            4.0,
        );
        for (i, &c) in chars.iter().enumerate() {
            let (cx, cy) = (
                M + 8.0 + (i % per) as f32 * cs + cs / 2.0,
                self.y + 6.0 + (i / per) as f32 * (cs + 3.0) + cs / 2.0,
            );
            self.sc.rect_s(
                cx - cs / 2.0 + 1.0,
                cy - cs / 2.0 + 1.0,
                cs - 2.0,
                cs - 2.0,
                4.0,
                Paint::Solid(Color(255, 255, 255, 60)),
                Stroke {
                    color: p.frame.a(90),
                    w: 0.8,
                },
                0.0,
            );
            match c {
                '.' | '·' | '_' | '-' => {}
                '+' | '*' => self.sc.push(Prim::Token {
                    x: cx,
                    y: cy,
                    r: cs * 0.34,
                    shape: TokenShape::Star(5),
                    color: th.gold,
                    glyph: String::new(),
                    state: State::Normal,
                }),
                '#' => self.sc.rect(
                    cx - cs * 0.38,
                    cy - cs * 0.38,
                    cs * 0.76,
                    cs * 0.76,
                    3.0,
                    Paint::Solid(p.frame),
                ),
                'x' | 'X' | '@' => self.sc.push(Prim::Token {
                    x: cx,
                    y: cy,
                    r: cs * 0.36,
                    shape: TokenShape::Disc,
                    color: th.tint(0),
                    glyph: String::new(),
                    state: State::Normal,
                }),
                'o' | 'O' | '&' => self.sc.push(Prim::Token {
                    x: cx,
                    y: cy,
                    r: cs * 0.36,
                    shape: TokenShape::Disc,
                    color: th.p1,
                    glyph: String::new(),
                    state: State::Normal,
                }),
                d => self.sc.push(Prim::Token {
                    x: cx,
                    y: cy,
                    r: cs * 0.36,
                    shape: TokenShape::Disc,
                    color: th.tint(hash(&d.to_string())),
                    glyph: d.to_string(),
                    state: State::Normal,
                }),
            }
        }
        self.y += h + 8.0;
    }

    // ───────── rânduri de cărți (spec) ─────────
    pub fn card_rows(&mut self, rows: &[cards::Row]) {
        let p = self.cx.pal.clone();
        for r in rows {
            let hidden = r.role == Role::Hidden;
            self.sc.text(
                M + 4.0,
                self.y + 8.0,
                &r.label,
                12.0,
                p.dim.mix(p.ink, 0.3),
                Align::Left,
                true,
            );
            self.y += 18.0;
            let n = r.slots.len();
            let cw = if hidden {
                38.0
            } else if n > 14 {
                44.0
            } else if n > 8 {
                54.0
            } else {
                62.0
            };
            let ch = cw * 1.42;
            let avail = self.w - 2.0 * M - 12.0 - cw;
            let step = if n > 1 {
                ((avail) / (n as f32 - 1.0)).min(cw * 1.12).max(cw * 0.42)
            } else {
                cw
            };
            let per = if n > 1 {
                (((avail) / step).floor() as usize + 1).max(1)
            } else {
                1
            };
            let mut y = self.y;
            for (i, s) in r.slots.iter().enumerate() {
                let (col, row) = (i % per, i / per);
                let x = M + 6.0 + col as f32 * step;
                let yy = y + row as f32 * (ch * 0.72);
                match s {
                    Slot::Card(c) => {
                        let tok = c.token();
                        let st = self.state_of(&tok);
                        let lift = if st == State::Hint || st == State::Selected {
                            -6.0
                        } else {
                            0.0
                        };
                        self.sc.push(Prim::Card {
                            x,
                            y: yy + lift,
                            w: cw,
                            h: ch,
                            face: CardFace::Std(*c),
                            state: st,
                        });
                        self.add_hit(
                            Shape::Rect(
                                x,
                                yy + lift,
                                if col + 1 < per.min(n - row * per) {
                                    step
                                } else {
                                    cw
                                },
                                ch,
                            ),
                            &tok,
                            &tok,
                        );
                    }
                    Slot::Domino(a, b) => {
                        let tok = format!("{a}-{b}");
                        let st = self.state_of(&tok);
                        self.sc.push(Prim::Domino {
                            x,
                            y: yy,
                            w: cw * 0.6,
                            h: cw * 1.2,
                            a: *a,
                            b: *b,
                            state: st,
                        });
                        self.add_hit(Shape::Rect(x, yy, cw * 0.6, cw * 1.2), &tok, &tok);
                    }
                    Slot::Back => self.sc.push(Prim::Card {
                        x,
                        y: yy,
                        w: cw,
                        h: ch,
                        face: CardFace::Back,
                        state: State::Normal,
                    }),
                    Slot::Pair(def, atk) => {
                        self.sc.push(Prim::Card {
                            x,
                            y: yy,
                            w: cw,
                            h: ch,
                            face: CardFace::Std(*atk),
                            state: State::Normal,
                        });
                        if let Some(d) = def {
                            self.sc.push(Prim::Card {
                                x: x + 12.0,
                                y: yy + 12.0,
                                w: cw,
                                h: ch,
                                face: CardFace::Std(*d),
                                state: State::Normal,
                            });
                        }
                    }
                }
                y = y.max(yy);
            }
            let rows_n = n.div_ceil(per);
            self.y += ch + (rows_n.saturating_sub(1)) as f32 * ch * 0.72 + 14.0;
        }
    }

    // ───────── grila ─────────
    pub fn grid(&mut self, g: &Grid) {
        if crate::layout_board::try_grid(self, g) {
            return;
        }
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let rows = g.rows();
        let cols = g.cols();
        let ragged = g.ragged;
        let lab_w = if g.row_labels.iter().any(|l| !l.is_empty()) {
            16.0
        } else {
            0.0
        };
        let hdr_h = if g.col_labels.is_empty() { 0.0 } else { 14.0 };
        let avail = self.w - 2.0 * M - 2.0 * lab_w - 20.0;
        let units_w = cols as f32 + if ragged { 0.5 } else { 0.0 };
        let cs = (avail / units_w).clamp(12.0, 58.0);
        let ry = if ragged { cs * 0.866 } else { cs };
        let bw = units_w * cs + 20.0;
        let bh = (rows as f32 - 1.0) * ry + cs + 20.0;
        let ox = (self.w - bw) / 2.0;
        let oy = self.y + hdr_h;
        // cadru
        let style = if self.cx.style == GridStyle::Checker && ragged {
            GridStyle::Plain
        } else {
            self.cx.style
        };
        self.sc.push(Prim::Rect {
            x: ox,
            y: oy,
            w: bw,
            h: bh,
            r: 10.0,
            fill: Paint::VGrad(p.frame.lighten(0.12), p.frame),
            stroke: None,
            shadow: 10.0,
        });
        self.sc.rect(
            ox + 5.0,
            oy + 5.0,
            bw - 10.0,
            bh - 10.0,
            6.0,
            Paint::VGrad(p.sq_a.lighten(0.05), p.sq_a.darken(0.04)),
        );
        let cell_xy = |r: usize, c: usize| -> (f32, f32) {
            let rowlen = g.cells[r].len();
            let shift = if ragged {
                (cols - rowlen) as f32 * 0.5 * cs + (r as f32 % 2.0) * 0.0
            } else {
                0.0
            };
            (
                ox + 10.0 + shift + c as f32 * cs + cs / 2.0 + if ragged { cs * 0.25 } else { 0.0 },
                oy + 10.0 + r as f32 * ry + cs / 2.0,
            )
        };
        // piesele distincte
        let mut kinds: BTreeSet<String> = BTreeSet::new();
        for r in &g.cells {
            for t in r {
                if is_piece(t) {
                    kinds.insert(t.clone());
                }
            }
        }
        let has_xo = kinds.contains("X") && kinds.contains("O");
        // fundal celule
        for r in 0..rows {
            for c in 0..g.cells[r].len() {
                let (x, y) = cell_xy(r, c);
                match style {
                    GridStyle::Checker => {
                        let dark = (r + c) % 2 == 1;
                        let col = if dark { p.sq_b } else { p.sq_a };
                        self.sc.rect(
                            x - cs / 2.0,
                            y - cs / 2.0,
                            cs,
                            cs,
                            0.0,
                            Paint::VGrad(col.lighten(0.04), col.darken(0.05)),
                        );
                    }
                    GridStyle::Plain => {
                        if ragged {
                            let pts: Vec<(f32, f32)> = (0..6)
                                .map(|k| {
                                    let a = std::f32::consts::PI / 180.0 * (60.0 * k as f32 - 30.0);
                                    (x + a.cos() * cs * 0.55, y + a.sin() * cs * 0.55)
                                })
                                .collect();
                            self.sc.push(Prim::Poly {
                                pts,
                                fill: Paint::VGrad(p.sq_a.lighten(0.1), p.sq_b.mix(p.sq_a, 0.4)),
                                stroke: Some(Stroke {
                                    color: p.frame.a(180),
                                    w: 1.0,
                                }),
                                shadow: 0.0,
                            });
                        } else {
                            self.sc.rect_s(
                                x - cs / 2.0 + 1.0,
                                y - cs / 2.0 + 1.0,
                                cs - 2.0,
                                cs - 2.0,
                                4.0,
                                Paint::VGrad(p.sq_a.lighten(0.1), p.sq_b.mix(p.sq_a, 0.35)),
                                Stroke {
                                    color: p.frame.a(150),
                                    w: 1.0,
                                },
                                0.0,
                            );
                        }
                    }
                    GridStyle::Lines => {}
                }
            }
        }
        if style == GridStyle::Lines {
            for r in 0..rows {
                let (x0, y0) = cell_xy(r, 0);
                let (x1, _) = cell_xy(r, g.cells[r].len().saturating_sub(1));
                self.sc.line(x0, y0, x1, y0, 1.2, p.grid_line);
            }
            for c in 0..cols {
                let (x0, y0) = cell_xy(0, c.min(g.cells[0].len().saturating_sub(1)));
                let (_, y1) = cell_xy(rows - 1, 0);
                self.sc.line(x0, y0, x0, y1, 1.2, p.grid_line);
            }
        }
        // etichete
        for (c, l) in g.col_labels.iter().enumerate() {
            let (x, _) = cell_xy(0, c.min(cols - 1));
            self.sc
                .text(x, self.y + 7.0, l, 10.0, p.dim, Align::Center, false);
        }
        for (r, l) in g.row_labels.iter().enumerate() {
            if !l.is_empty() {
                let (_, y) = cell_xy(r, 0);
                self.sc
                    .text(ox - 9.0, y, l, 10.0, p.dim, Align::Center, false);
            }
        }
        // conținut
        for r in 0..rows {
            for c in 0..g.cells[r].len() {
                let t = &g.cells[r][c];
                let name = &g.names[r][c];
                let (x, y) = cell_xy(r, c);
                let st = if name.is_empty() {
                    State::Normal
                } else {
                    self.state_of(name)
                };
                if st == State::Last {
                    self.sc.rect(
                        x - cs / 2.0,
                        y - cs / 2.0,
                        cs,
                        cs,
                        3.0,
                        Paint::Solid(th.last.a(110)),
                    );
                }
                if st == State::Selected {
                    self.sc.rect_s(
                        x - cs / 2.0 + 1.0,
                        y - cs / 2.0 + 1.0,
                        cs - 2.0,
                        cs - 2.0,
                        3.0,
                        Paint::Solid(th.last.a(70)),
                        Stroke {
                            color: th.last,
                            w: 2.5,
                        },
                        0.0,
                    );
                }
                match t.as_str() {
                    "." | "·" | "_" | "-" | "—" | "" => {
                        if st == State::Hint {
                            self.sc
                                .circle(x, y, cs * 0.14, Paint::Solid(th.hint.a(220)));
                            self.sc.circle_s(
                                x,
                                y,
                                cs * 0.27,
                                Paint::None,
                                Stroke {
                                    color: th.hint.a(120),
                                    w: 1.5,
                                },
                                0.0,
                            );
                        } else if style == GridStyle::Lines {
                            self.sc.circle(x, y, cs * 0.05, Paint::Solid(p.grid_line));
                        }
                    }
                    "+" => {
                        self.sc
                            .line(x - cs * 0.15, y, x + cs * 0.15, y, 1.4, p.grid_line);
                        self.sc
                            .line(x, y - cs * 0.15, x, y + cs * 0.15, 1.4, p.grid_line);
                    }
                    "*" => self.sc.push(Prim::Token {
                        x,
                        y,
                        r: cs * 0.24,
                        shape: TokenShape::Star(5),
                        color: th.gold,
                        glyph: String::new(),
                        state: State::Normal,
                    }),
                    "#" => self.sc.rect_s(
                        x - cs * 0.46,
                        y - cs * 0.46,
                        cs * 0.92,
                        cs * 0.92,
                        4.0,
                        Paint::VGrad(p.frame.lighten(0.1), p.frame.darken(0.3)),
                        Stroke {
                            color: p.frame.darken(0.4),
                            w: 1.0,
                        },
                        2.0,
                    ),
                    "?" => self.sc.push(Prim::Token {
                        x,
                        y,
                        r: cs * 0.36,
                        shape: TokenShape::Disc,
                        color: p.dim,
                        glyph: "?".into(),
                        state: State::Normal,
                    }),
                    _ => {
                        if t.chars().all(|ch| ch.is_ascii_digit()) {
                            // număr
                            self.sc
                                .text(x, y, t, (cs * 0.5).min(22.0), p.ink, Align::Center, true);
                            if st == State::Hint {
                                self.sc.circle_s(
                                    x,
                                    y,
                                    cs * 0.4,
                                    Paint::None,
                                    Stroke {
                                        color: th.hint,
                                        w: 2.0,
                                    },
                                    0.0,
                                );
                            }
                        } else {
                            let (shape, color, glyph) = piece_look(t, has_xo, th, &p);
                            self.sc.push(Prim::Token {
                                x,
                                y,
                                r: cs * 0.4,
                                shape,
                                color,
                                glyph,
                                state: st,
                            });
                        }
                    }
                }
                if !name.is_empty() {
                    self.add_hit(Shape::Rect(x - cs / 2.0, y - cs / 2.0, cs, cs), name, name);
                }
            }
        }
        self.y = oy + bh + 10.0;
    }

    // ───────── butoane (mutări) ─────────
    pub fn chips(&mut self, moves: &[String], cap: usize) {
        if moves.is_empty() {
            return;
        }
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let size = 13.0;
        let h = 30.0;
        let mut x = M;
        let mut y = self.y;
        let shown = moves.len().min(cap);
        for m in &moves[..shown] {
            let w = (tw(m, size) + 22.0).min(self.w - 2.0 * M);
            if x + w > self.w - M && x > M {
                x = M;
                y += h + 7.0;
            }
            let st = if self.cx.pick.iter().any(|q| q == m) {
                State::Selected
            } else {
                State::Normal
            };
            let _ = st;
            self.sc.rect_s(
                x,
                y,
                w,
                h,
                15.0,
                Paint::VGrad(
                    p.accent.lighten(0.15).mix(p.panel, 0.7),
                    p.accent.mix(p.panel, 0.78),
                ),
                Stroke {
                    color: p.accent.a(190),
                    w: 1.3,
                },
                2.0,
            );
            let lab: String = if w >= self.w - 2.0 * M {
                m.chars()
                    .take(((w - 20.0) / (size * 0.56)) as usize)
                    .collect()
            } else {
                m.clone()
            };
            self.sc.text(
                x + w / 2.0,
                y + h / 2.0,
                &lab,
                size,
                p.ink,
                Align::Center,
                false,
            );
            self.sc
                .hit(Shape::Rect(x, y, w, h), "", Some(m.clone()), m.clone());
            x += w + 7.0;
        }
        y += h;
        if moves.len() > shown {
            self.sc.text(
                M + 4.0,
                y + 14.0,
                &format!("+{} mutări (scrie în câmpul de text)", moves.len() - shown),
                12.0,
                th.dim,
                Align::Left,
                false,
            );
            y += 20.0;
        }
        self.y = y + 8.0;
    }
}

fn stat_color(th: &Theme, k: &str) -> Color {
    let l = k.to_lowercase();
    if l.contains("viață")
        || l.contains("viata")
        || l.starts_with("pv")
        || l.contains("sănătate")
        || l.contains("hp")
    {
        th.tint(0)
    } else if l.contains("energie") || l.contains("mană") || l.contains("mana") || l.contains("zar")
    {
        th.tint(3)
    } else if l.contains("bani") || l.contains("aur") || l.contains("monede") || l.contains("monez")
    {
        th.gold
    } else if l.contains("scor") || l.contains("punct") {
        th.tint(1)
    } else if l.contains("mână")
        || l.contains("mana ")
        || l.contains("pachet")
        || l.contains("cimitir")
    {
        th.tint(4)
    } else {
        th.tint(hash(&l))
    }
}

/// Titlu / detalii / cost dintr-un element de listă: `Nume (unitate cost 5, 6/5, Elan)`.
fn item_parts(text: &str, w: f32) -> (String, Vec<String>, Option<u32>) {
    let (title, inner) = match text.find(" (") {
        Some(i) if text.ends_with(')') => (
            text[..i].to_string(),
            text[i + 2..text.len() - 1].to_string(),
        ),
        _ => match text.split_once(" — ") {
            Some((a, b)) => (a.to_string(), b.to_string()),
            None => (text.to_string(), String::new()),
        },
    };
    let mut cost = None;
    if let Some(i) = inner.find("cost ") {
        let n: String = inner[i + 5..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        cost = n.parse().ok();
    }
    let det = if inner.is_empty() {
        vec![]
    } else {
        wrap(&inner, 12.0, w)
    };
    let det: Vec<String> = det.into_iter().take(4).collect();
    (title, det, cost)
}

fn is_piece(t: &str) -> bool {
    !matches!(t, "." | "·" | "_" | "-" | "—" | "" | "+" | "*" | "#" | "?")
        && !t.chars().all(|c| c.is_ascii_digit())
}

fn piece_look(t: &str, has_xo: bool, th: &Theme, p: &Pal) -> (TokenShape, Color, String) {
    let mut ch = t.chars();
    let first = ch.next().unwrap_or('?');
    let rest: String = ch.collect();
    if let Some(d) = rest.chars().next().and_then(|c| c.to_digit(10)) {
        // „P4”: litera = piesa, cifra = armata
        let col = th.tint(d as usize);
        return (TokenShape::Piece, col, first.to_string());
    }
    if t.chars().count() == 1 {
        if has_xo && (first == 'X' || first == 'O') {
            return if first == 'X' {
                (TokenShape::Disc, th.tint(0), String::new())
            } else {
                (TokenShape::Disc, p.p1, String::new())
            };
        }
        match first {
            'x' | '@' => return (TokenShape::Disc, th.tint(0), String::new()),
            'o' | '&' => return (TokenShape::Disc, th.p2.lighten(0.15), String::new()),
            'X' => return (TokenShape::Disc, th.p2.lighten(0.1), String::new()),
            'O' => return (TokenShape::Disc, p.p1, String::new()),
            _ => {}
        }
        if first.is_uppercase() {
            return (TokenShape::Piece, p.p1, first.to_string());
        }
        if first.is_lowercase() {
            return (
                TokenShape::Piece,
                p.p2,
                first.to_ascii_uppercase().to_string(),
            );
        }
    }
    (
        TokenShape::Piece,
        th.tint(hash(t)),
        t.chars().take(2).collect(),
    )
}
