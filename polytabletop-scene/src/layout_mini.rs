//! Jocuri cu miniaturi (familia `mini`): hartă văzută de sus cu teren desenat (stâncă, apă,
//! adăpost, înălțime, obiective, pradă), jetoane de unitate cu bară de viață, rază de acțiune
//! pentru unitatea aleasă și panouri de armată.
use crate::doc::{self, Grid};
use crate::gfx::{self, fit, icon, Icon};
use crate::layout::{tw, wrap, Cv, M};
use crate::layout_tcg::first_pair;
use crate::scene::*;

#[derive(Clone, Debug, Default)]
pub struct Info {
    pub tag: String,
    pub j1: Option<bool>,
    pub name: String,
    pub hp: Option<i32>,
    pub hpmax: Option<i32>,
    pub pos: String,
    pub id: String,
    pub range: Option<i32>,
    pub stats: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Terr {
    Plain,
    Rock,
    Water,
    Cover,
    Obj,
    Loot,
    Hill,
    Forest,
    Crater,
    Ball,
    Fog,
    Unit(String, bool),
}

pub fn terrain(t: &str) -> Terr {
    match t {
        "." | "·" | "" | "_" | "-" | "--" | ".." => Terr::Plain,
        "#" | "##" | "###" | "####" => Terr::Rock,
        "~" | "~~" => Terr::Water,
        ":" | "::" => Terr::Cover,
        "+" | "O" => Terr::Obj,
        "*" | "$" => Terr::Loot,
        "^" | "^^" => Terr::Hill,
        "f" | "ff" => Terr::Forest,
        "()" => Terr::Crater,
        "o" => Terr::Ball,
        "{?}" | "?" => Terr::Fog,
        _ => Terr::Unit(
            t.to_string(),
            t.chars()
                .next()
                .map(|c| c.is_uppercase() || c.is_ascii_digit() && false)
                .unwrap_or(true),
        ),
    }
}

fn is_pos(w: &str) -> bool {
    let c: Vec<char> = w.chars().collect();
    c.len() >= 2
        && c.len() <= 4
        && c[0].is_ascii_lowercase()
        && c[1..].iter().all(|x| x.is_ascii_digit())
}

fn owner_of(w: &str) -> Option<bool> {
    match w {
        "J1" => Some(true),
        "J2" => Some(false),
        _ => None,
    }
}

fn hp_of(s: &str) -> (Option<i32>, Option<i32>) {
    for key in ["viață ", "PV ", "răni ", "viata "] {
        if let Some(i) = s.find(key) {
            if let Some((a, b, _, _)) = first_pair(&s[i + key.len()..]) {
                return (Some(a), Some(b));
            }
        }
    }
    (None, None)
}

/// Linii de unități în toate formatele familiei.
pub fn parse_units(lines: &[&str]) -> (Vec<Info>, std::collections::HashMap<String, i32>) {
    let mut out: Vec<Info> = vec![];
    let mut ranges = std::collections::HashMap::new();
    for raw in lines {
        let t = raw.trim();
        let w: Vec<&str> = t.split_whitespace().collect();
        if w.len() < 3 {
            continue;
        }
        // tipuri: „Tipuri (…): r=Ritualist 2/3/3/2/0; …”
        if t.starts_with("Tipuri") {
            if let Some(ci) = t.find("): ").or_else(|| t.find(": ")) {
                for seg in t[ci + 2..].split(';') {
                    if let Some((sym, rest)) = seg.trim().split_once('=') {
                        let nums: Vec<&str> = rest
                            .split_whitespace()
                            .last()
                            .unwrap_or("")
                            .split('/')
                            .collect();
                        if nums.len() >= 3 {
                            if let Ok(r) = nums[2].parse::<i32>() {
                                ranges.insert(sym.trim().to_string(), r);
                            }
                        }
                    }
                }
            }
            continue;
        }
        let mut u = Info::default();
        let ok = (|| -> bool {
            // a) uN J1 Nume poz viață a/b ...
            if w[0].starts_with('u')
                && w[0][1..].chars().all(|c| c.is_ascii_digit())
                && w[0].len() > 1
                && owner_of(w[1]).is_some()
            {
                u.id = w[0].to_string();
                u.j1 = owner_of(w[1]);
                let mut name = vec![];
                let mut k = 2;
                while k < w.len() && !is_pos(w[k]) && !matches!(w[k], "viață" | "PV") {
                    name.push(w[k]);
                    k += 1;
                }
                if k < w.len() && is_pos(w[k]) {
                    u.pos = w[k].to_string();
                    k += 1;
                }
                u.name = name.join(" ");
                u.stats = w[k.min(w.len())..].join(" ");
                let (a, b) = hp_of(t);
                u.hp = a;
                u.hpmax = b;
                u.done = t.contains("mutat") || t.contains("[activat");
                return true;
            }
            // b) X = uN J1 Nume PV a/b …
            if w.len() > 4 && w[1] == "=" && w[2].starts_with('u') && owner_of(w[3]).is_some() {
                u.tag = w[0].to_string();
                u.id = w[2].to_string();
                u.j1 = owner_of(w[3]);
                let mut name = vec![];
                let mut k = 4;
                while k < w.len() && !matches!(w[k], "PV" | "viață") {
                    name.push(w[k]);
                    k += 1;
                }
                u.name = name.join(" ");
                u.stats = w[k.min(w.len())..].join(" ");
                let (a, b) = hp_of(t);
                u.hp = a;
                u.hpmax = b;
                if let Some(i) = t.find("rază ") {
                    u.range = t[i + 5..]
                        .split_whitespace()
                        .next()
                        .and_then(|x| x.parse().ok());
                }
                u.done = t.contains("[activat");
                return true;
            }
            // c) X J1 Nume a/b @poz
            if w[0].chars().count() == 1 && owner_of(w[1]).is_some() {
                u.tag = w[0].to_string();
                u.j1 = owner_of(w[1]);
                let mut name = vec![];
                for x in &w[2..] {
                    if x.contains('/') || x.starts_with('@') {
                        break;
                    }
                    name.push(*x);
                }
                u.name = name.join(" ");
                if let Some((a, b, _, _)) = first_pair(t) {
                    u.hp = Some(a);
                    u.hpmax = Some(b);
                }
                if let Some(i) = t.find('@') {
                    u.pos = t[i + 1..]
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_string();
                }
                return true;
            }
            // e) X Nume poz [în picioare|răni a/b] …
            if w[0].chars().count() == 1 && w[0].chars().all(|c| c.is_ascii_alphabetic()) {
                if let Some(pi) = w.iter().position(|x| is_pos(x)) {
                    if pi >= 2 {
                        u.tag = w[0].to_string();
                        u.name = w[1..pi].join(" ");
                        u.pos = w[pi].to_string();
                        u.j1 = Some(w[0].chars().next().unwrap().to_ascii_uppercase() <= 'M');
                        let (a, b) = hp_of(t);
                        u.hp = a;
                        u.hpmax = b;
                        u.done = t.contains("a acționat");
                        u.stats = w[pi + 1..].join(" ");
                        return true;
                    }
                }
            }
            false
        })();
        if ok {
            out.push(u);
            continue;
        }
        // d) „J1: Nume@a1 2/2 Nume@c1 3/3*”
        if (w[0] == "J1:" || w[0] == "J2:") && t.contains('@') {
            let j1 = w[0] == "J1:";
            let mut name: Vec<&str> = vec![];
            let mut cur: Option<Info> = None;
            for x in &w[1..] {
                if let Some((pre, pos)) = x.split_once('@') {
                    name.push(pre);
                    cur = Some(Info {
                        j1: Some(j1),
                        name: name.join(" "),
                        pos: pos.to_string(),
                        ..Default::default()
                    });
                    name.clear();
                } else if let Some(mut c) = cur.take() {
                    if let Some((a, b, _, _)) = first_pair(x) {
                        c.hp = Some(a);
                        c.hpmax = Some(b);
                    }
                    out.push(c);
                } else {
                    name.push(x);
                }
            }
        }
    }
    (out, ranges)
}

fn unit_colors(th: &Theme, j1: bool) -> Color {
    if j1 {
        th.tint(3)
    } else {
        th.tint(0)
    }
}

impl<'a> Cv<'a> {
    fn mini_terrain(&mut self, t: &Terr, x: f32, y: f32, cs: f32, seed: usize) {
        let dark = self.cx.th.dark;
        let k = if dark { 0.45 } else { 0.0 };
        let c = |h: u32| Color::hex(h).darken(k);
        let h = cs * 0.5;
        match t {
            Terr::Rock => {
                self.sc
                    .rect(x - h, y - h, cs, cs, 3.0, Paint::Solid(c(0xb9b2a0)));
                self.sc.push(Prim::Poly {
                    pts: vec![
                        (x - h * 0.85, y + h * 0.7),
                        (x - h * 0.5, y - h * 0.3),
                        (x - h * 0.05, y - h * 0.8),
                        (x + h * 0.5, y - h * 0.4),
                        (x + h * 0.85, y + h * 0.7),
                    ],
                    fill: Paint::VGrad(c(0x8f8a7c), c(0x6b665a)),
                    stroke: Some(Stroke {
                        color: c(0x4c483f),
                        w: 1.0,
                    }),
                    shadow: 1.5,
                });
                self.sc.push(Prim::Poly {
                    pts: vec![
                        (x - h * 0.05, y - h * 0.8),
                        (x + h * 0.5, y - h * 0.4),
                        (x + h * 0.85, y + h * 0.7),
                        (x + h * 0.1, y + h * 0.7),
                    ],
                    fill: Paint::Solid(c(0x58544a).a(160)),
                    stroke: None,
                    shadow: 0.0,
                });
            }
            Terr::Water => {
                self.sc.rect(
                    x - h,
                    y - h,
                    cs,
                    cs,
                    3.0,
                    Paint::VGrad(c(0x6fb1d4), c(0x3d86b0)),
                );
                for i in 0..2 {
                    let yy = y - h * 0.3 + i as f32 * h * 0.65;
                    let mut prev = (x - h * 0.8, yy);
                    for s in 1..=6 {
                        let tx = x - h * 0.8 + s as f32 * h * 1.6 / 6.0;
                        let ty = yy + if s % 2 == 0 { 0.0 } else { -h * 0.18 };
                        self.sc
                            .line(prev.0, prev.1, tx, ty, 1.2, Color(255, 255, 255, 150));
                        prev = (tx, ty);
                    }
                }
            }
            Terr::Cover => {
                self.sc
                    .rect(x - h, y - h, cs, cs, 3.0, Paint::Solid(c(0xcfc3a0).a(120)));
                for i in 0..3 {
                    let bx = x - h * 0.75 + i as f32 * h * 0.55;
                    self.sc.push(Prim::Rect {
                        x: bx,
                        y: y - h * 0.2,
                        w: h * 0.5,
                        h: h * 0.7,
                        r: 2.0,
                        fill: Paint::VGrad(c(0xb08a52), c(0x7e5f33)),
                        stroke: Some(Stroke {
                            color: c(0x5c4423),
                            w: 0.8,
                        }),
                        shadow: 0.0,
                    });
                }
            }
            Terr::Hill => {
                self.sc
                    .rect(x - h, y - h, cs, cs, 3.0, Paint::Solid(c(0xd8c58f).a(150)));
                self.sc.push(Prim::Poly {
                    pts: vec![
                        (x - h * 0.9, y + h * 0.6),
                        (x - h * 0.3, y - h * 0.5),
                        (x + h * 0.3, y + h * 0.6),
                    ],
                    fill: Paint::VGrad(c(0xb69a58), c(0x8c733a)),
                    stroke: None,
                    shadow: 0.0,
                });
                self.sc.push(Prim::Poly {
                    pts: vec![
                        (x - h * 0.1, y + h * 0.6),
                        (x + h * 0.4, y - h * 0.2),
                        (x + h * 0.9, y + h * 0.6),
                    ],
                    fill: Paint::VGrad(c(0xc7ab68), c(0x9a8044)),
                    stroke: None,
                    shadow: 0.0,
                });
            }
            Terr::Forest => {
                for i in 0..2 {
                    let tx = x - h * 0.35 + i as f32 * h * 0.7;
                    let ty = y + if i == 0 { h * 0.1 } else { h * 0.25 };
                    self.sc.push(Prim::Poly {
                        pts: vec![
                            (tx - h * 0.4, ty + h * 0.45),
                            (tx, ty - h * 0.7),
                            (tx + h * 0.4, ty + h * 0.45),
                        ],
                        fill: Paint::VGrad(c(0x4a8a52), c(0x2c5f37)),
                        stroke: Some(Stroke {
                            color: c(0x1f4527),
                            w: 0.8,
                        }),
                        shadow: 0.0,
                    });
                }
            }
            Terr::Crater => {
                self.sc.push(Prim::Circle {
                    x,
                    y,
                    r: h * 0.55,
                    fill: Paint::Radial(c(0x7e6a4a), c(0x4f402a)),
                    stroke: Some(Stroke {
                        color: c(0x3a2f1e),
                        w: 1.0,
                    }),
                    shadow: 0.0,
                });
            }
            Terr::Obj => {
                self.sc.push(Prim::Circle {
                    x,
                    y,
                    r: h * 0.62,
                    fill: Paint::Solid(self.cx.th.gold.a(46)),
                    stroke: Some(Stroke {
                        color: self.cx.th.gold,
                        w: 1.6,
                    }),
                    shadow: 0.0,
                });
                icon(&mut self.sc, Icon::Flag, x, y, h * 0.4, self.cx.th.gold);
            }
            Terr::Loot => icon(&mut self.sc, Icon::Coin, x, y, h * 0.5, self.cx.th.gold),
            Terr::Ball => {
                self.sc.push(Prim::Circle {
                    x,
                    y,
                    r: h * 0.34,
                    fill: Paint::Radial(Color::hex(0xc28a52), Color::hex(0x7b4a22)),
                    stroke: Some(Stroke {
                        color: Color::hex(0x4a2a10),
                        w: 1.0,
                    }),
                    shadow: 1.5,
                });
                self.sc.line(
                    x - h * 0.2,
                    y,
                    x + h * 0.2,
                    y,
                    1.0,
                    Color(255, 255, 255, 200),
                );
            }
            Terr::Fog => {
                self.sc.rect(
                    x - h,
                    y - h,
                    cs,
                    cs,
                    3.0,
                    Paint::Solid(self.cx.pal.dim.a(80)),
                );
                self.sc
                    .text(x, y, "?", cs * 0.4, self.cx.pal.dim, Align::Center, true);
            }
            _ => {
                let _ = seed;
            }
        }
    }

    fn mini_row(&mut self, x: f32, y: f32, w: f32, u: &Info, tok: &str) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let col = unit_colors(th, u.j1.unwrap_or(true));
        let st = if tok.is_empty() {
            State::Normal
        } else {
            self.state_of(tok)
        };
        self.sc.push(Prim::Rect {
            x,
            y,
            w,
            h: 32.0,
            r: 9.0,
            fill: Paint::VGrad(p.panel.lighten(0.2), p.panel.mix(col, 0.12)),
            stroke: Some(Stroke {
                color: col.a(150),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        let glyph: String = if u.tag.is_empty() {
            u.name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default()
        } else {
            u.tag.clone()
        };
        self.sc.push(Prim::Token {
            x: x + 17.0,
            y: y + 16.0,
            r: 11.0,
            shape: TokenShape::Piece,
            color: col,
            glyph,
            state: State::Normal,
        });
        let nw = (w - 36.0 - 70.0).max(60.0);
        self.sc.text(
            x + 34.0,
            y + 11.0,
            &fit(&u.name, 12.0, nw),
            12.0,
            p.ink,
            Align::Left,
            true,
        );
        if !u.stats.is_empty() {
            self.sc.text(
                x + 34.0,
                y + 24.0,
                &fit(&u.stats, 9.5, nw + 60.0),
                9.5,
                p.dim,
                Align::Left,
                false,
            );
        }
        if let (Some(a), Some(b)) = (u.hp, u.hpmax) {
            self.sc.push(Prim::Gauge {
                x: x + w - 66.0,
                y: y + 20.0,
                w: 56.0,
                h: 6.0,
                value: a as f32,
                max: b.max(1) as f32,
                color: if a * 3 <= b { th.tint(0) } else { th.tint(1) },
                label: String::new(),
            });
            self.sc.text(
                x + w - 10.0,
                y + 10.0,
                &format!("{a}/{b}"),
                10.5,
                p.ink,
                Align::Right,
                true,
            );
        }
        if u.done {
            self.sc
                .rect(x, y, w, 32.0, 9.0, Paint::Solid(p.panel.a(90)));
        }
        gfx::ring(&mut self.sc, th, x, y, w, 32.0, 9.0, st);
        if !tok.is_empty() {
            self.add_hit_live(Shape::Rect(x, y, w, 32.0), tok, &u.name);
        }
    }
}

/// Grilă cu antet de coloane (litere/cifre) și etichete numerice de rând; mai robustă decât detecția generică
/// atunci când celulele conțin jetoane de unitate.
fn own_grid(lines: &[&str]) -> Option<Grid> {
    for (hi, l) in lines.iter().enumerate() {
        let t: Vec<&str> = l.split_whitespace().collect();
        if t.len() < 4
            || !t
                .iter()
                .all(|x| x.chars().count() <= 2 && x.chars().all(|c| c.is_ascii_lowercase()))
        {
            continue;
        }
        let n = t.len();
        let mut cells = vec![];
        let mut labels = vec![];
        let mut top = hi + 1;
        let take = |r: &str, cells: &mut Vec<Vec<String>>, labels: &mut Vec<String>| -> bool {
            let w: Vec<&str> = r.split_whitespace().collect();
            if w.len() < n || w[0].parse::<u32>().is_err() {
                return false;
            }
            labels.push(w[0].to_string());
            let end = (n + 1).min(w.len());
            cells.push(w[1..end].iter().map(|x| x.to_string()).collect::<Vec<_>>());
            true
        };
        for r in &lines[hi + 1..] {
            if !take(r, &mut cells, &mut labels) {
                break;
            }
        }
        if cells.len() < 4 {
            // antetul poate fi sub grilă
            cells.clear();
            labels.clear();
            let mut k = hi;
            let mut rev: Vec<&str> = vec![];
            while k > 0
                && lines[k - 1]
                    .split_whitespace()
                    .next()
                    .map(|x| x.parse::<u32>().is_ok())
                    .unwrap_or(false)
            {
                rev.push(lines[k - 1]);
                k -= 1;
            }
            rev.reverse();
            for r in rev {
                take(r, &mut cells, &mut labels);
            }
            top = k;
        }
        let last = if top <= hi { hi } else { hi + cells.len() };
        let first = if top <= hi { top } else { hi };
        if cells.len() < 4 {
            continue;
        }
        let names = cells
            .iter()
            .enumerate()
            .map(|(ri, row)| {
                row.iter()
                    .enumerate()
                    .map(|(ci, _)| format!("{}{}", t[ci], labels[ri]))
                    .collect::<Vec<_>>()
            })
            .collect();
        let ragged = cells.iter().any(|r| r.len() != n);
        return Some(Grid {
            cells,
            names,
            col_labels: t.iter().map(|x| x.to_string()).collect(),
            row_labels: labels,
            ragged,
            first_line: first,
            last_line: last,
        });
    }
    None
}

pub fn draw(cv: &mut Cv, render: &str, title: &str, mover_one: bool) -> bool {
    let all_lines: Vec<&str> = render.lines().collect();
    let og = own_grid(&all_lines);
    let blocks = if og.is_some() {
        vec![]
    } else {
        doc::parse(render, !title.is_empty())
    };
    let grid: Option<&Grid> = og.as_ref().or_else(|| {
        blocks
            .iter()
            .filter_map(|b| {
                if let doc::Block::Grid(g) = b {
                    Some(g)
                } else {
                    None
                }
            })
            .filter(|g| g.rows() >= 4 && g.cols() >= 4)
            .max_by_key(|g| g.rows() * g.cols())
    });
    let _unused: Option<&Grid> = blocks
        .iter()
        .filter_map(|b| {
            if let doc::Block::Grid(g) = b {
                Some(g)
            } else {
                None
            }
        })
        .filter(|g| g.rows() >= 4 && g.cols() >= 4)
        .max_by_key(|g| g.rows() * g.cols());
    let Some(g0) = grid else { return false };
    let mut gl = g0.clone();
    // etichete de rând lipite la dreapta („r0”, „r1”…) nu sunt celule
    if gl.cells.iter().all(|r| {
        r.last()
            .map(|c| {
                c.len() >= 2 && c.starts_with('r') && c[1..].chars().all(|d| d.is_ascii_digit())
            })
            .unwrap_or(false)
    }) {
        for (r, n) in gl.cells.iter_mut().zip(gl.names.iter_mut()) {
            r.pop();
            n.pop();
        }
    }
    let g = &gl;
    let lines: Vec<&str> = render.lines().collect();
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    if !title.is_empty() {
        cv.title(title);
    }
    // antet: runda + scor
    let head: String = lines
        .iter()
        .take(g.first_line.max(1))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    let low = head.to_lowercase();
    let num_after = |key: &str| -> Option<(i32, i32)> {
        let i = low.find(key)?;
        let rest = &low[i + key.len()..];
        let d: String = rest
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let a: i32 = d.parse().ok()?;
        let after = &rest.trim_start()[d.len()..];
        let b: i32 = if let Some(r) = after.strip_prefix('/') {
            r.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap_or(0)
        } else {
            0
        };
        Some((a, b))
    };
    let round = num_after("runda ")
        .or_else(|| num_after("repriza "))
        .or_else(|| num_after("tura "));
    let mut score: Vec<(String, String)> = vec![];
    for (k, v) in [("j1", "J1"), ("j2", "J2")] {
        let mut from = 0;
        while let Some(i) = low[from..].find(k) {
            let rest = low[from + i + 2..].trim_start();
            let d: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !d.is_empty()
                && (low[..from + i].ends_with("puncte ")
                    || low[..from + i].ends_with("scor ")
                    || low[..from + i].ends_with("/ ")
                    || low[..from + i].ends_with(", ")
                    || low[..from + i].ends_with("· "))
            {
                score.push((v.to_string(), d));
                break;
            }
            from += i + 2;
        }
    }
    {
        let x0 = M;
        let w = cv.w - 2.0 * M;
        let y0 = cv.y;
        cv.sc.push(Prim::Rect {
            x: x0,
            y: y0,
            w,
            h: 34.0,
            r: 17.0,
            fill: Paint::VGrad(p.panel.lighten(0.15), p.panel.mix(p.accent, 0.1)),
            stroke: Some(Stroke {
                color: p.panel_edge,
                w: 1.0,
            }),
            shadow: 3.0,
        });
        let mut x = x0 + 12.0;
        if let Some((a, b)) = round {
            icon(&mut cv.sc, Icon::Clock, x + 7.0, y0 + 17.0, 7.5, th.tint(5));
            let lab = if b > 0 {
                format!("runda {a}/{b}")
            } else {
                format!("runda {a}")
            };
            cv.sc
                .text(x + 20.0, y0 + 17.5, &lab, 12.5, p.ink, Align::Left, true);
            x += tw(&lab, 12.5) + 30.0;
            if b > 0 && w > 420.0 {
                cv.sc.push(Prim::Gauge {
                    x,
                    y: y0 + 14.0,
                    w: 50.0,
                    h: 6.0,
                    value: a as f32,
                    max: b as f32,
                    color: th.tint(5),
                    label: String::new(),
                });
                x += 60.0;
            }
        }
        for (who, v) in &score {
            let col = unit_colors(th, who == "J1");
            cv.sc.push(Prim::Circle {
                x: x + 6.0,
                y: y0 + 17.0,
                r: 5.5,
                fill: Paint::Radial(col.lighten(0.4), col),
                stroke: None,
                shadow: 0.0,
            });
            icon(&mut cv.sc, Icon::Star, x + 22.0, y0 + 17.0, 6.0, th.gold);
            cv.sc
                .text(x + 32.0, y0 + 17.5, v, 12.5, p.ink, Align::Left, true);
            x += 52.0;
        }
        let who = if mover_one { "J1" } else { "J2" };
        let col = unit_colors(th, mover_one);
        let lab = format!("la mutare: {who}");
        let lw = tw(&lab, 11.5) + 26.0;
        if x + lw < x0 + w {
            cv.sc.rect_s(
                x0 + w - lw - 6.0,
                y0 + 5.0,
                lw,
                24.0,
                12.0,
                Paint::Solid(col.a(40)),
                Stroke {
                    color: col.a(190),
                    w: 1.2,
                },
                0.0,
            );
            cv.sc.circle(
                x0 + w - lw + 6.0,
                y0 + 17.0,
                5.0,
                Paint::Radial(col.lighten(0.4), col),
            );
            cv.sc.text(
                x0 + w - lw + 15.0,
                y0 + 17.5,
                &lab,
                11.5,
                p.ink,
                Align::Left,
                true,
            );
        }
        cv.y = y0 + 42.0;
    }
    // unități
    let after: Vec<&str> = lines.iter().skip(g.last_line + 1).cloned().collect();
    let (mut infos, ranges) = parse_units(&after);
    // grila
    let rows = g.rows();
    let cols = g.cols();
    let ragged = g.ragged;
    let lab_w = if g.row_labels.iter().any(|l| !l.is_empty()) {
        14.0
    } else {
        0.0
    };
    let hdr_h = if g.col_labels.is_empty() { 0.0 } else { 14.0 };
    let avail = cv.w - 2.0 * M - 2.0 * lab_w - 20.0;
    let units_w = cols as f32 + if ragged { 0.5 } else { 0.0 };
    let cs = (avail / units_w).clamp(14.0, 56.0);
    let ry = if ragged { cs * 0.866 } else { cs };
    let bw = units_w * cs + 20.0;
    let bh = (rows as f32 - 1.0) * ry + cs + 20.0;
    let ox = (cv.w - bw) / 2.0;
    let oy = cv.y + hdr_h;
    cv.sc.push(Prim::Rect {
        x: ox,
        y: oy,
        w: bw,
        h: bh,
        r: 12.0,
        fill: Paint::VGrad(p.frame.lighten(0.12), p.frame),
        stroke: None,
        shadow: 10.0,
    });
    cv.sc.rect(
        ox + 5.0,
        oy + 5.0,
        bw - 10.0,
        bh - 10.0,
        8.0,
        Paint::VGrad(p.sq_a.lighten(0.05), p.sq_a.darken(0.05)),
    );
    let cell_xy = |r: usize, c: usize| -> (f32, f32) {
        let rowlen = g.cells[r].len();
        let shift = if ragged {
            (cols - rowlen) as f32 * 0.5 * cs
        } else {
            0.0
        };
        (
            ox + 10.0 + shift + c as f32 * cs + cs / 2.0 + if ragged { cs * 0.25 } else { 0.0 },
            oy + 10.0 + r as f32 * ry + cs / 2.0,
        )
    };
    let name_of = |r: usize, c: usize| -> String {
        let n = &g.names[r][c];
        if n.is_empty() {
            format!("{c},{r}")
        } else {
            n.clone()
        }
    };
    for (c, l) in g.col_labels.iter().enumerate() {
        let (x, _) = cell_xy(0, c.min(cols - 1));
        cv.sc
            .text(x, cv.y + 7.0, l, 10.0, p.dim, Align::Center, false);
    }
    for (r, l) in g.row_labels.iter().enumerate() {
        if !l.is_empty() {
            let (_, y) = cell_xy(r, 0);
            cv.sc
                .text(ox - 8.0, y, l, 10.0, p.dim, Align::Center, false);
        }
    }
    // fundal + teren
    let mut cells_t: Vec<Vec<Terr>> = vec![];
    for r in 0..rows {
        let mut row = vec![];
        for c in 0..g.cells[r].len() {
            let raw = g.cells[r][c].as_str();
            let mut t = terrain(raw);
            // „fC4”: pădure cu unitate
            let mut under = None;
            if let Terr::Unit(s, _) = &t {
                if s.len() > 1
                    && s.starts_with('f')
                    && s.chars().nth(1).map(|x| x.is_uppercase()).unwrap_or(false)
                {
                    under = Some(s[1..].to_string());
                }
            }
            if let Some(u) = under {
                let j1 = u.chars().next().map(|c| c.is_uppercase()).unwrap_or(true);
                let (x, y) = cell_xy(r, c);
                let col = if (r + c) % 2 == 0 {
                    p.sq_a
                } else {
                    p.sq_b.mix(p.sq_a, 0.5)
                };
                cv.sc.rect(
                    x - cs / 2.0,
                    y - cs / 2.0,
                    cs,
                    cs,
                    3.0,
                    Paint::VGrad(col.lighten(0.04), col.darken(0.05)),
                );
                cv.mini_terrain(&Terr::Forest, x, y, cs, 0);
                t = Terr::Unit(u, j1);
                row.push(t);
                continue;
            }
            let (x, y) = cell_xy(r, c);
            let col = if (r + c) % 2 == 0 {
                p.sq_a
            } else {
                p.sq_b.mix(p.sq_a, 0.5)
            };
            if ragged {
                let pts: Vec<(f32, f32)> = (0..6)
                    .map(|k| {
                        let a = std::f32::consts::PI / 180.0 * (60.0 * k as f32 - 30.0);
                        (x + a.cos() * cs * 0.55, y + a.sin() * cs * 0.55)
                    })
                    .collect();
                cv.sc.push(Prim::Poly {
                    pts,
                    fill: Paint::VGrad(col.lighten(0.08), col.darken(0.04)),
                    stroke: Some(Stroke {
                        color: p.frame.a(110),
                        w: 1.0,
                    }),
                    shadow: 0.0,
                });
            } else {
                cv.sc.rect_s(
                    x - cs / 2.0 + 0.5,
                    y - cs / 2.0 + 0.5,
                    cs - 1.0,
                    cs - 1.0,
                    3.0,
                    Paint::VGrad(col.lighten(0.05), col.darken(0.05)),
                    Stroke {
                        color: p.frame.a(70),
                        w: 0.8,
                    },
                    0.0,
                );
            }
            if !matches!(t, Terr::Unit(..) | Terr::Plain) {
                cv.mini_terrain(&t, x, y, cs, r * 7 + c);
            }
            row.push(t);
        }
        cells_t.push(row);
    }
    // legătura celulă → informații de unitate
    let find_info = |infos: &mut Vec<Info>, tag: &str, name: &str, j1: bool| -> Option<usize> {
        if let Some(i) = infos
            .iter()
            .position(|u| !u.pos.is_empty() && u.pos == name)
        {
            return Some(i);
        }
        let t0: String = tag.chars().take(1).collect();
        infos
            .iter()
            .position(|u| !u.tag.is_empty() && u.tag == t0 && u.j1.map(|x| x == j1).unwrap_or(true))
    };
    // selecție curentă → rază
    let mut range_marks: Vec<(f32, f32, f32)> = vec![];
    let mut placed: Vec<(usize, usize, usize)> = vec![]; // r, c, info idx
    let mut unit_cells: Vec<(usize, usize, String, bool)> = vec![];
    for r in 0..rows {
        for c in 0..g.cells[r].len() {
            if let Terr::Unit(tag, j1) = &cells_t[r][c] {
                unit_cells.push((r, c, tag.clone(), *j1));
            }
        }
    }
    for (r, c, tag, j1) in &unit_cells {
        if let Some(i) = find_info(&mut infos, tag, &name_of(*r, *c), *j1) {
            placed.push((*r, *c, i));
        }
    }
    // jetoane
    let union = cv.cx.union.clone();
    for (r, c, tag, j1) in &unit_cells {
        let (x, y) = cell_xy(*r, *c);
        let nm = name_of(*r, *c);
        let info = placed
            .iter()
            .find(|(rr, cc, _)| rr == r && cc == c)
            .map(|(_, _, i)| infos[*i].clone());
        let owner = info.as_ref().and_then(|u| u.j1).unwrap_or(*j1);
        let col = unit_colors(th, owner);
        // jeton de selecție: id unitate, etichetă, nume de celulă
        let mut cands: Vec<String> = vec![];
        if let Some(u) = &info {
            if !u.id.is_empty() {
                cands.push(u.id.clone());
            }
        }
        cands.push(nm.clone());
        let lt: String = tag.chars().take(1).collect();
        if lt.chars().all(|ch| ch.is_alphabetic()) {
            cands.push(lt.to_uppercase());
            cands.push(lt.clone());
        }
        let tok = cands
            .iter()
            .find(|t| union.contains(*t))
            .cloned()
            .unwrap_or_default();
        let st = if tok.is_empty() {
            State::Normal
        } else {
            cv.state_of(&tok)
        };
        let glyph: String = match &info {
            Some(u) if !u.tag.is_empty() => u.tag.to_uppercase(),
            Some(u) => u
                .name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default(),
            None => tag
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default(),
        };
        let rr = cs * 0.4;
        cv.sc.push(Prim::Circle {
            x,
            y: y + rr * 0.18,
            r: rr * 1.02,
            fill: Paint::Solid(Color(0, 0, 0, 45)),
            stroke: None,
            shadow: 0.0,
        });
        cv.sc.push(Prim::Token {
            x,
            y,
            r: rr,
            shape: TokenShape::Piece,
            color: col,
            glyph,
            state: st,
        });
        if let Some(u) = &info {
            if let (Some(a), Some(b)) = (u.hp, u.hpmax) {
                cv.sc.push(Prim::Gauge {
                    x: x - cs * 0.36,
                    y: y + cs * 0.38,
                    w: cs * 0.72,
                    h: 3.5,
                    value: a as f32,
                    max: b.max(1) as f32,
                    color: if a * 3 <= b { th.tint(0) } else { th.good },
                    label: String::new(),
                });
            }
            if u.done {
                cv.sc.push(Prim::Circle {
                    x: x + cs * 0.34,
                    y: y - cs * 0.34,
                    r: cs * 0.1,
                    fill: Paint::Solid(p.dim),
                    stroke: None,
                    shadow: 0.0,
                });
            }
            if st == State::Selected {
                let rg = u.range.or_else(|| {
                    ranges
                        .get(&tag.chars().take(1).collect::<String>().to_lowercase())
                        .copied()
                });
                if let Some(rg) = rg {
                    range_marks.push((x, y, rg as f32 * cs));
                }
            }
        }
        if !tok.is_empty() {
            cv.add_hit_live(Shape::Circle(x, y, cs * 0.5), &tok, &nm);
        }
    }
    for (x, y, rad) in range_marks {
        cv.sc.push(Prim::Circle {
            x,
            y,
            r: rad + cs * 0.5,
            fill: Paint::Solid(th.hint.a(26)),
            stroke: Some(Stroke {
                color: th.hint.a(150),
                w: 1.4,
            }),
            shadow: 0.0,
        });
    }
    // celule libere clicabile
    for r in 0..rows {
        for c in 0..g.cells[r].len() {
            if matches!(cells_t[r][c], Terr::Unit(..)) {
                continue;
            }
            let (x, y) = cell_xy(r, c);
            let nm = name_of(r, c);
            let st = cv.state_of(&nm);
            if st == State::Hint {
                cv.sc.circle(x, y, cs * 0.14, Paint::Solid(th.hint.a(230)));
                cv.sc.circle_s(
                    x,
                    y,
                    cs * 0.3,
                    Paint::None,
                    Stroke {
                        color: th.hint.a(130),
                        w: 1.5,
                    },
                    0.0,
                );
            } else if st == State::Last {
                cv.sc.rect(
                    x - cs / 2.0,
                    y - cs / 2.0,
                    cs,
                    cs,
                    3.0,
                    Paint::Solid(th.last.a(90)),
                );
            }
            cv.add_hit_live(Shape::Rect(x - cs / 2.0, y - cs / 2.0, cs, cs), &nm, &nm);
        }
    }
    cv.y = oy + bh + 12.0;
    // panouri de armată
    if !infos.is_empty() {
        let w = cv.w - 2.0 * M;
        let two = w >= 640.0;
        let colw = if two { (w - 10.0) / 2.0 } else { w };
        let mut ys = [cv.y, cv.y];
        for (side, j1) in [(0usize, false), (1usize, true)] {
            let list: Vec<&Info> = infos
                .iter()
                .filter(|u| u.j1.unwrap_or(true) == j1)
                .collect();
            if list.is_empty() {
                continue;
            }
            let (x, y0) = if two {
                (M + side as f32 * (colw + 10.0), cv.y)
            } else {
                (M, if side == 0 { cv.y } else { ys[0] })
            };
            let col = unit_colors(th, j1);
            let tot_hp: i32 = list.iter().filter_map(|u| u.hp).sum();
            let tot_max: i32 = list.iter().filter_map(|u| u.hpmax).sum();
            cv.sc.push(Prim::Circle {
                x: x + 12.0,
                y: y0 + 11.0,
                r: 6.0,
                fill: Paint::Radial(col.lighten(0.4), col),
                stroke: None,
                shadow: 0.0,
            });
            cv.sc.text(
                x + 24.0,
                y0 + 11.0,
                &format!("{} — {} unități", if j1 { "J1" } else { "J2" }, list.len()),
                12.5,
                p.ink,
                Align::Left,
                true,
            );
            if tot_max > 0 {
                cv.sc.push(Prim::Gauge {
                    x: x + colw - 90.0,
                    y: y0 + 8.0,
                    w: 80.0,
                    h: 6.0,
                    value: tot_hp as f32,
                    max: tot_max as f32,
                    color: col,
                    label: String::new(),
                });
            }
            let mut y = y0 + 24.0;
            for u in list {
                let tok_cands = [u.id.clone(), u.pos.clone(), u.tag.to_uppercase()];
                let tok = tok_cands
                    .iter()
                    .find(|t| !t.is_empty() && union.contains(*t))
                    .cloned()
                    .unwrap_or_default();
                cv.mini_row(x, y, colw, u, &tok);
                y += 36.0;
            }
            ys[side] = y;
        }
        cv.y = if two {
            ys[0].max(ys[1])
        } else {
            ys[1].max(ys[0])
        } + 6.0;
    }
    // note (legendă, tipuri, ultima mutare)
    for l in after.iter() {
        let t = l.trim();
        if t.is_empty()
            || t.starts_with("Mutări")
            || t.starts_with("Mutari")
            || t.starts_with("La mutare")
            || parse_skip(t)
        {
            continue;
        }
        for ln in wrap(t, 11.0, cv.w - 2.0 * M - 14.0).iter().take(3) {
            cv.sc
                .text(M + 7.0, cv.y + 7.0, ln, 11.0, p.dim, Align::Left, false);
            cv.y += 14.0;
        }
    }
    cv.y += 4.0;
    true
}

fn parse_skip(t: &str) -> bool {
    let w: Vec<&str> = t.split_whitespace().collect();
    if w.len() < 3 {
        return false;
    }
    (w[0].starts_with('u') && w[0].len() > 1 && w[0][1..].chars().all(|c| c.is_ascii_digit()))
        || (w.len() > 2 && w[1] == "=")
        || ((w[0] == "J1:" || w[0] == "J2:") && t.contains('@'))
        || (w[0].chars().count() == 1
            && w[0].chars().all(|c| c.is_ascii_alphabetic())
            && (owner_of(w[1]).is_some() || w.iter().any(|x| is_pos(x))))
        || t.starts_with("Tipuri")
}

/// Textul conține o hartă pe care o putem desena?
pub fn has_map(render: &str) -> bool {
    let lines: Vec<&str> = render.lines().collect();
    own_grid(&lines).is_some()
        || doc::parse(render, true)
            .iter()
            .any(|b| matches!(b, doc::Block::Grid(g) if g.rows() >= 4 && g.cols() >= 4))
}
