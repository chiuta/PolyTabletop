//! Aspect dedicat pentru familiile RPG, cooperative, party, copii și familie.
//!
//! Strategie: textul `render()` este citit euristic; liniile recunoscute (piste de amenințare,
//! fișe de erou, locuri la masă, rol secret, curse de pioni, tablou de scor) devin widgeturi
//! originale desenate din primitive; restul liniilor merge mai departe prin motorul generic.
//! Toate zonele clicabile folosesc jetoane care apar în mutările legale.
use crate::layout::{tw, Cv, M};
use crate::scene::*;

pub fn handles(fam: &str) -> bool {
    matches!(fam, "rpg" | "coop" | "party" | "kids" | "family")
}

// ───────────────────────── utilitare de text ─────────────────────────

fn fit(s: &str, size: f32, max_w: f32) -> String {
    if tw(s, size) <= max_w {
        return s.to_string();
    }
    let n = ((max_w / (size * 0.56)) as usize).saturating_sub(1).max(1);
    s.chars().take(n).chain("…".chars()).collect()
}

fn strip_dia(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ă' | 'â' | 'Ă' | 'Â' => 'a',
            'î' | 'Î' => 'i',
            'ș' | 'ş' | 'Ș' => 's',
            'ț' | 'ţ' | 'Ț' => 't',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

fn hash(s: &str) -> usize {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h as usize
}

fn is_num(t: &str) -> bool {
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

/// `a/b` cu a,b numere.
fn frac(t: &str) -> Option<(f32, f32)> {
    let t = t.trim_matches(|c: char| matches!(c, ',' | ';' | '.' | ')' | '(' | ':' | '|'));
    let (a, b) = t.split_once('/')?;
    if is_num(a) && is_num(b) {
        Some((a.parse().ok()?, b.parse().ok()?))
    } else {
        None
    }
}

fn clean(t: &str) -> &str {
    t.trim_matches(|c: char| matches!(c, ',' | ';' | '.' | ')' | '(' | ':' | '|'))
}

const STOP: &[&str] = &[
    "la", "de", "cu", "si", "și", "în", "din", "pe", "al", "a", "—", "-", "–", "/", "|", "=",
];

/// Perechi (etichetă, valoare) dintr-un șir: fiecare număr / fracție își ia ultimele ≤2 cuvinte ca etichetă.
fn kvs(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut pend: Vec<String> = Vec::new();
    let mut clear_next = false;
    for raw in s.split_whitespace() {
        if matches!(raw, "—" | "–" | "-" | "|") || clear_next {
            pend.clear();
            clear_next = false;
        }
        let t = clean(raw);
        if raw.ends_with(',') || raw.ends_with(';') || raw.ends_with(':') || raw.ends_with('|') {
            clear_next = !(is_num(t) || frac(t).is_some());
        }
        let numeric = is_num(t) || frac(t).is_some() || (t.starts_with('-') && is_num(&t[1..]));
        if numeric {
            let label: Vec<&String> = pend
                .iter()
                .rev()
                .filter(|w| !STOP.contains(&w.as_str()))
                .take(2)
                .collect();
            let label: String = label
                .into_iter()
                .rev()
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            if !label.is_empty() {
                out.push((label, t.to_string()));
            }
            pend.clear();
        } else if t.chars().any(|c| c.is_alphabetic()) {
            if raw.starts_with('«')
                || raw.starts_with('„')
                || raw.ends_with('»')
                || raw.ends_with('”')
            {
                pend.clear();
                continue;
            }
            pend.push(t.to_string());
            if pend.len() > 4 {
                pend.remove(0);
            }
        } else if raw.contains(',') || raw.contains(';') || raw.contains('|') {
            pend.clear();
        }
    }
    out
}

// ───────────────────────── culori ─────────────────────────

fn named_color(name: &str, i: usize, th: &Theme) -> Color {
    let n = strip_dia(name);
    let t = |h: u32| Color::hex(h);
    if n.contains("verde") {
        t(0x3fae5a)
    } else if n.contains("galben") || n.contains("auri") {
        t(0xf2c230)
    } else if n.contains("ros") || n.contains("carmin") {
        t(0xe0453a)
    } else if n.contains("albastr") || n.contains("azur") {
        t(0x3b82d6)
    } else if n.contains("mov") || n.contains("violet") {
        t(0x8e5bd0)
    } else if n.contains("portocal") {
        t(0xf08a2c)
    } else if n.contains("roz") {
        t(0xee6fa8)
    } else if n.contains("turcoaz") {
        t(0x25b3a8)
    } else if n.contains("negru") {
        t(0x3a3a46)
    } else if n.contains("alb") {
        t(0xf1eee6)
    } else if n.contains("maro") {
        t(0x8b5a2b)
    } else if n.contains("gri") {
        t(0x8a8f99)
    } else {
        th.tint(i % 8)
    }
}

fn family_accent(fam: &str, th: &Theme) -> Color {
    let c = |h: u32| Color::hex(h);
    match fam {
        "rpg" => c(0x7a2e1d),
        "coop" => c(0x1f6f5c),
        "party" => c(0x7a3fc4),
        "kids" => c(0xe0457b),
        _ => c(0xb8742a),
    }
    .mix(
        if th.dark {
            Color::hex(0xffffff)
        } else {
            Color::hex(0x000000)
        },
        if th.dark { 0.12 } else { 0.0 },
    )
}

// ───────────────────────── glife originale ─────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    Sword,
    Shield,
    Staff,
    Bow,
    Dagger,
    Heart,
    Mask,
    Eye,
    Lighthouse,
    Flag,
    Cat,
    Bunny,
    Bear,
    Monster,
    Crown,
    Star,
    Lock,
    D20,
    Buoy,
    Balloon,
    House,
}

fn poly(
    sc: &mut Scene,
    c: (f32, f32),
    r: f32,
    pts: &[(f32, f32)],
    fill: Color,
    stroke: Option<Color>,
) {
    let p: Vec<(f32, f32)> = pts
        .iter()
        .map(|(x, y)| (c.0 + x * r, c.1 + y * r))
        .collect();
    sc.push(Prim::Poly {
        pts: p,
        fill: Paint::VGrad(fill.lighten(0.25), fill),
        stroke: stroke.map(|s| Stroke { color: s, w: 1.0 }),
        shadow: 0.0,
    });
}

fn dot(sc: &mut Scene, c: (f32, f32), r: f32, x: f32, y: f32, rr: f32, fill: Color) {
    sc.push(Prim::Circle {
        x: c.0 + x * r,
        y: c.1 + y * r,
        r: rr * r,
        fill: Paint::Radial(fill.lighten(0.3), fill),
        stroke: Some(Stroke {
            color: Color(0, 0, 0, 70),
            w: 0.8,
        }),
        shadow: 0.0,
    });
}

fn ln(sc: &mut Scene, c: (f32, f32), r: f32, a: (f32, f32), b: (f32, f32), w: f32, col: Color) {
    sc.push(Prim::Line {
        x1: c.0 + a.0 * r,
        y1: c.1 + a.1 * r,
        x2: c.0 + b.0 * r,
        y2: c.1 + b.1 * r,
        w,
        color: col,
        dash: false,
    });
}

/// Desenează un glif original (siluetă) cu centrul `c` și raza `r`.
pub fn glyph(sc: &mut Scene, g: Glyph, x: f32, y: f32, r: f32, col: Color) {
    let c = (x, y);
    let edge = Some(Color(0, 0, 0, 90));
    let dark = Color::hex(0x2a2118);
    let steel = Color::hex(0xc9d1da);
    let white = Color::hex(0xfffdf6);
    match g {
        Glyph::Sword => {
            poly(
                sc,
                c,
                r,
                &[
                    (0.0, -1.0),
                    (0.16, -0.72),
                    (0.16, 0.3),
                    (-0.16, 0.3),
                    (-0.16, -0.72),
                ],
                steel,
                edge,
            );
            ln(
                sc,
                c,
                r,
                (0.0, -0.8),
                (0.0, 0.25),
                1.0,
                Color(255, 255, 255, 150),
            );
            poly(
                sc,
                c,
                r,
                &[(-0.5, 0.3), (0.5, 0.3), (0.5, 0.44), (-0.5, 0.44)],
                col,
                edge,
            );
            poly(
                sc,
                c,
                r,
                &[(-0.08, 0.44), (0.08, 0.44), (0.08, 0.84), (-0.08, 0.84)],
                dark.lighten(0.2),
                edge,
            );
            dot(sc, c, r, 0.0, 0.92, 0.13, col);
        }
        Glyph::Dagger => {
            poly(
                sc,
                c,
                r,
                &[
                    (0.0, -0.95),
                    (0.18, -0.4),
                    (0.12, 0.2),
                    (-0.12, 0.2),
                    (-0.18, -0.4),
                ],
                steel,
                edge,
            );
            poly(
                sc,
                c,
                r,
                &[(-0.4, 0.2), (0.4, 0.2), (0.4, 0.32), (-0.4, 0.32)],
                col,
                edge,
            );
            poly(
                sc,
                c,
                r,
                &[(-0.08, 0.32), (0.08, 0.32), (0.08, 0.8), (-0.08, 0.8)],
                dark.lighten(0.2),
                edge,
            );
        }
        Glyph::Shield => {
            poly(
                sc,
                c,
                r,
                &[
                    (-0.8, -0.8),
                    (0.0, -0.95),
                    (0.8, -0.8),
                    (0.8, 0.05),
                    (0.5, 0.6),
                    (0.0, 0.98),
                    (-0.5, 0.6),
                    (-0.8, 0.05),
                ],
                col,
                edge,
            );
            ln(
                sc,
                c,
                r,
                (0.0, -0.85),
                (0.0, 0.88),
                2.0,
                Color(255, 255, 255, 190),
            );
            ln(
                sc,
                c,
                r,
                (-0.7, -0.15),
                (0.7, -0.15),
                2.0,
                Color(255, 255, 255, 190),
            );
        }
        Glyph::Staff => {
            ln(
                sc,
                c,
                r,
                (-0.55, 0.95),
                (0.35, -0.5),
                3.0,
                Color::hex(0x8a5a2b),
            );
            dot(sc, c, r, 0.42, -0.62, 0.34, col);
            dot(sc, c, r, 0.36, -0.7, 0.1, Color(255, 255, 255, 255));
            ln(sc, c, r, (0.9, -1.0), (0.9, -0.7), 1.5, col);
            ln(sc, c, r, (0.75, -0.85), (1.05, -0.85), 1.5, col);
        }
        Glyph::Bow => {
            let mut prev = (0.0f32, 0.0f32);
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let a = -1.2 + t * 2.4;
                let p = (-0.55 + 0.9 * (a.cos() - 0.36), a.sin() * 0.95);
                if i > 0 {
                    ln(sc, c, r, prev, p, 3.0, Color::hex(0x8a5a2b));
                }
                prev = p;
            }
            ln(sc, c, r, (-0.17 + 0.0, -0.9), (-0.17, 0.9), 1.0, white);
            ln(sc, c, r, (-0.6, 0.0), (0.9, 0.0), 1.6, steel);
            poly(
                sc,
                c,
                r,
                &[(0.9, 0.0), (0.68, -0.14), (0.68, 0.14)],
                col,
                edge,
            );
        }
        Glyph::Heart => {
            dot(sc, c, r, -0.38, -0.3, 0.46, col);
            dot(sc, c, r, 0.38, -0.3, 0.46, col);
            poly(
                sc,
                c,
                r,
                &[(-0.8, -0.1), (0.8, -0.1), (0.0, 0.95)],
                col,
                None,
            );
        }
        Glyph::Mask => {
            poly(
                sc,
                c,
                r,
                &[
                    (-0.9, -0.6),
                    (0.0, -0.8),
                    (0.9, -0.6),
                    (0.8, 0.2),
                    (0.4, 0.8),
                    (0.0, 0.95),
                    (-0.4, 0.8),
                    (-0.8, 0.2),
                ],
                col,
                edge,
            );
            poly(
                sc,
                c,
                r,
                &[(-0.65, -0.2), (-0.15, -0.3), (-0.2, 0.05), (-0.6, 0.05)],
                dark,
                None,
            );
            poly(
                sc,
                c,
                r,
                &[(0.65, -0.2), (0.15, -0.3), (0.2, 0.05), (0.6, 0.05)],
                dark,
                None,
            );
            ln(sc, c, r, (-0.3, 0.5), (0.0, 0.62), 1.5, dark);
            ln(sc, c, r, (0.0, 0.62), (0.3, 0.5), 1.5, dark);
        }
        Glyph::Eye => {
            poly(
                sc,
                c,
                r,
                &[
                    (-1.0, 0.0),
                    (-0.5, -0.5),
                    (0.0, -0.62),
                    (0.5, -0.5),
                    (1.0, 0.0),
                    (0.5, 0.5),
                    (0.0, 0.62),
                    (-0.5, 0.5),
                ],
                white,
                edge,
            );
            dot(sc, c, r, 0.0, 0.0, 0.42, col);
            dot(sc, c, r, 0.0, 0.0, 0.18, dark);
        }
        Glyph::Lighthouse => {
            poly(
                sc,
                c,
                r,
                &[(-0.3, -0.4), (0.3, -0.4), (0.5, 0.95), (-0.5, 0.95)],
                white,
                edge,
            );
            poly(
                sc,
                c,
                r,
                &[(-0.4, 0.0), (0.4, 0.0), (0.44, 0.3), (-0.44, 0.3)],
                col,
                None,
            );
            poly(
                sc,
                c,
                r,
                &[(-0.34, -0.4), (0.34, -0.4), (0.0, -0.9)],
                col,
                edge,
            );
            dot(sc, c, r, 0.0, -0.52, 0.17, Color::hex(0xffe27a));
            ln(
                sc,
                c,
                r,
                (-0.4, -0.55),
                (-0.95, -0.7),
                1.5,
                Color::hex(0xffe27a).a(200),
            );
            ln(
                sc,
                c,
                r,
                (0.4, -0.55),
                (0.95, -0.7),
                1.5,
                Color::hex(0xffe27a).a(200),
            );
        }
        Glyph::Flag => {
            ln(
                sc,
                c,
                r,
                (-0.5, 0.95),
                (-0.5, -0.9),
                2.5,
                dark.lighten(0.25),
            );
            poly(
                sc,
                c,
                r,
                &[(-0.5, -0.9), (0.8, -0.5), (-0.5, -0.1)],
                col,
                edge,
            );
        }
        Glyph::Cat | Glyph::Bunny | Glyph::Bear => {
            match g {
                Glyph::Cat => {
                    poly(
                        sc,
                        c,
                        r,
                        &[(-0.8, -0.2), (-0.7, -0.95), (-0.2, -0.55)],
                        col,
                        edge,
                    );
                    poly(
                        sc,
                        c,
                        r,
                        &[(0.8, -0.2), (0.7, -0.95), (0.2, -0.55)],
                        col,
                        edge,
                    );
                }
                Glyph::Bunny => {
                    sc.push(Prim::Rect {
                        x: x - 0.6 * r,
                        y: y - 1.1 * r,
                        w: 0.4 * r,
                        h: 0.9 * r,
                        r: 0.2 * r,
                        fill: Paint::VGrad(col.lighten(0.3), col),
                        stroke: Some(Stroke {
                            color: Color(0, 0, 0, 90),
                            w: 1.0,
                        }),
                        shadow: 0.0,
                    });
                    sc.push(Prim::Rect {
                        x: x + 0.2 * r,
                        y: y - 1.1 * r,
                        w: 0.4 * r,
                        h: 0.9 * r,
                        r: 0.2 * r,
                        fill: Paint::VGrad(col.lighten(0.3), col),
                        stroke: Some(Stroke {
                            color: Color(0, 0, 0, 90),
                            w: 1.0,
                        }),
                        shadow: 0.0,
                    });
                }
                _ => {
                    dot(sc, c, r, -0.62, -0.62, 0.32, col);
                    dot(sc, c, r, 0.62, -0.62, 0.32, col);
                }
            }
            dot(sc, c, r, 0.0, 0.1, 0.78, col);
            dot(sc, c, r, -0.28, -0.02, 0.1, dark);
            dot(sc, c, r, 0.28, -0.02, 0.1, dark);
            dot(sc, c, r, 0.0, 0.22, 0.09, Color::hex(0xe0457b));
            if g == Glyph::Cat {
                ln(sc, c, r, (-0.2, 0.3), (-0.75, 0.22), 1.0, dark);
                ln(sc, c, r, (0.2, 0.3), (0.75, 0.22), 1.0, dark);
            }
            if g == Glyph::Bear {
                dot(sc, c, r, 0.0, 0.35, 0.28, col.lighten(0.45));
                dot(sc, c, r, 0.0, 0.28, 0.08, dark);
            }
        }
        Glyph::Monster => {
            poly(
                sc,
                c,
                r,
                &[(-0.7, -0.5), (-0.5, -1.0), (-0.25, -0.55)],
                Color::hex(0xfff0c8),
                edge,
            );
            poly(
                sc,
                c,
                r,
                &[(0.7, -0.5), (0.5, -1.0), (0.25, -0.55)],
                Color::hex(0xfff0c8),
                edge,
            );
            dot(sc, c, r, 0.0, 0.05, 0.85, col);
            dot(sc, c, r, -0.32, -0.12, 0.2, white);
            dot(sc, c, r, 0.32, -0.12, 0.2, white);
            dot(sc, c, r, -0.28, -0.1, 0.09, dark);
            dot(sc, c, r, 0.36, -0.1, 0.09, dark);
            poly(
                sc,
                c,
                r,
                &[
                    (-0.5, 0.35),
                    (-0.3, 0.55),
                    (-0.1, 0.35),
                    (0.1, 0.55),
                    (0.3, 0.35),
                    (0.5, 0.55),
                    (0.5, 0.65),
                    (-0.5, 0.65),
                ],
                white,
                edge,
            );
        }
        Glyph::Crown => {
            poly(
                sc,
                c,
                r,
                &[
                    (-0.9, 0.6),
                    (-0.9, -0.5),
                    (-0.45, 0.0),
                    (0.0, -0.8),
                    (0.45, 0.0),
                    (0.9, -0.5),
                    (0.9, 0.6),
                ],
                col,
                edge,
            );
            dot(sc, c, r, 0.0, -0.8, 0.12, white);
        }
        Glyph::Star => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let rr = if i % 2 == 0 { 1.0 } else { 0.42 };
                pts.push((a.cos() * rr, a.sin() * rr));
            }
            poly(sc, c, r, &pts, col, edge);
        }
        Glyph::Lock => {
            sc.push(Prim::Circle {
                x,
                y: y - 0.35 * r,
                r: 0.5 * r,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: col,
                    w: (r * 0.2).max(2.0),
                }),
                shadow: 0.0,
            });
            sc.push(Prim::Rect {
                x: x - 0.75 * r,
                y: y - 0.1 * r,
                w: 1.5 * r,
                h: 1.0 * r,
                r: 0.2 * r,
                fill: Paint::VGrad(col.lighten(0.25), col),
                stroke: Some(Stroke {
                    color: Color(0, 0, 0, 90),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            dot(sc, c, r, 0.0, 0.35, 0.14, dark);
        }
        Glyph::D20 => {
            let mut pts = Vec::new();
            for i in 0..6 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 3.0;
                pts.push((a.cos(), a.sin()));
            }
            poly(sc, c, r, &pts, col, edge);
            for k in [0usize, 2, 4] {
                ln(sc, c, r, pts[k], (0.0, 0.0), 1.0, Color(255, 255, 255, 120));
            }
            ln(sc, c, r, pts[0], pts[2], 1.0, Color(255, 255, 255, 120));
            ln(sc, c, r, pts[2], pts[4], 1.0, Color(255, 255, 255, 120));
            ln(sc, c, r, pts[4], pts[0], 1.0, Color(255, 255, 255, 120));
        }
        Glyph::Buoy => {
            sc.push(Prim::Circle {
                x,
                y,
                r: 0.85 * r,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: Color::hex(0xe8523f),
                    w: r * 0.5,
                }),
                shadow: 0.0,
            });
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.78;
                sc.push(Prim::Line {
                    x1: x + a.cos() * 0.62 * r,
                    y1: y + a.sin() * 0.62 * r,
                    x2: x + a.cos() * 1.08 * r,
                    y2: y + a.sin() * 1.08 * r,
                    w: r * 0.5,
                    color: Color::hex(0xfffdf6),
                    dash: false,
                });
            }
        }
        Glyph::Balloon => {
            dot(sc, c, r, 0.0, -0.3, 0.7, col);
            poly(
                sc,
                c,
                r,
                &[(-0.1, 0.38), (0.1, 0.38), (0.0, 0.48)],
                col,
                None,
            );
            ln(sc, c, r, (0.0, 0.48), (0.15, 0.75), 1.0, dark);
            ln(sc, c, r, (0.15, 0.75), (-0.1, 1.0), 1.0, dark);
            dot(sc, c, r, -0.25, -0.5, 0.14, Color(255, 255, 255, 255));
        }
        Glyph::House => {
            poly(
                sc,
                c,
                r,
                &[
                    (-0.8, -0.1),
                    (0.0, -0.9),
                    (0.8, -0.1),
                    (0.8, 0.9),
                    (-0.8, 0.9),
                ],
                col,
                edge,
            );
            poly(
                sc,
                c,
                r,
                &[(-0.2, 0.9), (-0.2, 0.3), (0.2, 0.3), (0.2, 0.9)],
                white,
                None,
            );
        }
    }
}

// ───────────────────────── titlu pe familie ─────────────────────────

fn fam_glyph(fam: &str) -> Glyph {
    match fam {
        "rpg" => Glyph::D20,
        "coop" => Glyph::Buoy,
        "party" => Glyph::Mask,
        "kids" => Glyph::Balloon,
        _ => Glyph::House,
    }
}

/// Banner de titlu cu motiv de familie.
pub fn title(cv: &mut Cv, fam: &str, t: &str) {
    let th = cv.cx.th;
    let acc = family_accent(fam, th);
    let (x, w) = (M, cv.w - 2.0 * M);
    let mut y = cv.y;
    if fam == "kids" {
        // ghirlandă de steguleţe
        let n = ((w / 26.0) as usize).max(4);
        for i in 0..n {
            let px = x + 8.0 + i as f32 * (w - 16.0) / (n - 1) as f32;
            let col = th.tint(i % 8).lighten(0.1);
            cv.sc.push(Prim::Poly {
                pts: vec![(px - 8.0, y), (px + 8.0, y), (px, y + 14.0)],
                fill: Paint::VGrad(col.lighten(0.2), col),
                stroke: None,
                shadow: 0.0,
            });
        }
        cv.sc
            .line(x + 4.0, y + 0.5, x + w - 4.0, y + 0.5, 1.5, th.dim);
        y += 12.0;
    }
    let h = 50.0;
    let (top, bot) = match fam {
        "rpg" => (acc.lighten(0.1), acc.darken(0.42)),
        "kids" => (acc.lighten(0.3), acc.darken(0.12)),
        _ => (acc.lighten(0.14), acc.darken(0.3)),
    };
    let r = if fam == "kids" {
        25.0
    } else if fam == "rpg" {
        6.0
    } else {
        14.0
    };
    cv.sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r,
        fill: Paint::VGrad(top, bot),
        stroke: Some(Stroke {
            color: if fam == "rpg" {
                Color::hex(0xd9b55a)
            } else {
                Color(255, 255, 255, 70)
            },
            w: if fam == "rpg" { 2.0 } else { 1.0 },
        }),
        shadow: 6.0,
    });
    if fam == "rpg" {
        for (cx, cy) in [
            (x + 6.0, y + 6.0),
            (x + w - 6.0, y + 6.0),
            (x + 6.0, y + h - 6.0),
            (x + w - 6.0, y + h - 6.0),
        ] {
            cv.sc.push(Prim::Poly {
                pts: vec![
                    (cx, cy - 4.0),
                    (cx + 4.0, cy),
                    (cx, cy + 4.0),
                    (cx - 4.0, cy),
                ],
                fill: Paint::Solid(Color::hex(0xd9b55a)),
                stroke: None,
                shadow: 0.0,
            });
        }
    }
    cv.sc.circle_s(
        x + 28.0,
        y + h / 2.0,
        19.0,
        Paint::Solid(Color(255, 255, 255, 46)),
        Stroke {
            color: Color(255, 255, 255, 150),
            w: 1.5,
        },
        0.0,
    );
    glyph(
        &mut cv.sc,
        fam_glyph(fam),
        x + 28.0,
        y + h / 2.0,
        12.5,
        Color::hex(0xf4d27a),
    );
    let size = if tw(t, 20.0) > w - 84.0 { 15.0 } else { 20.0 };
    let tt = fit(t, size, w - 84.0);
    cv.sc.text(
        x + 56.0,
        y + h / 2.0,
        &tt,
        size,
        Color(255, 255, 255, 255),
        Align::Left,
        true,
    );
    cv.y = y + h + 10.0;
}

// ───────────────────────── fundal decorativ ─────────────────────────

/// Primitive de fundal (se inserează la începutul scenei, sub tot restul).
pub fn decor(fam: &str, w: f32, h: f32, th: &Theme) -> Vec<Prim> {
    let mut v: Vec<Prim> = Vec::new();
    let acc = family_accent(fam, th);
    let a = |c: Color, k: u8| c.a(k);
    let dark = th.dark;
    match fam {
        "rpg" => {
            let g = Color::hex(0xc8a24a);
            v.push(Prim::Rect {
                x: 4.0,
                y: 4.0,
                w: w - 8.0,
                h: h - 8.0,
                r: 10.0,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: a(g, 120),
                    w: 2.0,
                }),
                shadow: 0.0,
            });
            v.push(Prim::Rect {
                x: 8.0,
                y: 8.0,
                w: w - 16.0,
                h: h - 16.0,
                r: 7.0,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: a(g, 60),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            let (cx, cy, r) = (w - 70.0, h - 90.0, 54.0);
            let pts: Vec<(f32, f32)> = (0..6)
                .map(|i| {
                    (
                        cx + (-1.5708 + i as f32 * 1.0472f32).cos() * r,
                        cy + (-1.5708 + i as f32 * 1.0472f32).sin() * r,
                    )
                })
                .collect();
            v.push(Prim::Poly {
                pts,
                fill: Paint::Solid(a(acc, if dark { 30 } else { 22 })),
                stroke: Some(Stroke {
                    color: a(acc, 50),
                    w: 1.5,
                }),
                shadow: 0.0,
            });
            for k in 0..3 {
                v.push(Prim::Circle {
                    x: 30.0,
                    y: 120.0 + k as f32 * 170.0,
                    r: 14.0,
                    fill: Paint::None,
                    stroke: Some(Stroke {
                        color: a(g, 45),
                        w: 1.5,
                    }),
                    shadow: 0.0,
                });
            }
        }
        "coop" => {
            for k in 0..5 {
                v.push(Prim::Circle {
                    x: w - 30.0,
                    y: 80.0,
                    r: 40.0 + k as f32 * 34.0,
                    fill: Paint::None,
                    stroke: Some(Stroke {
                        color: a(acc, 30 - k as u8 * 4),
                        w: 1.5,
                    }),
                    shadow: 0.0,
                });
            }
            for k in 0..4 {
                v.push(Prim::Circle {
                    x: 20.0,
                    y: h - 60.0,
                    r: 30.0 + k as f32 * 28.0,
                    fill: Paint::None,
                    stroke: Some(Stroke {
                        color: a(acc, 26 - k as u8 * 4),
                        w: 1.5,
                    }),
                    shadow: 0.0,
                });
            }
        }
        "party" => {
            for i in 0..34 {
                let hsh = hash(&format!("p{i}"));
                let x = (hsh % 1000) as f32 / 1000.0 * w;
                let y = ((hsh / 1000) % 1000) as f32 / 1000.0 * h;
                let c = th.tint(i % 8).a(if dark { 70 } else { 85 });
                let s = 4.0 + (hsh % 5) as f32;
                match i % 3 {
                    0 => v.push(Prim::Circle {
                        x,
                        y,
                        r: s,
                        fill: Paint::Solid(c),
                        stroke: None,
                        shadow: 0.0,
                    }),
                    1 => v.push(Prim::Poly {
                        pts: vec![(x - s, y + s), (x + s, y + s), (x, y - s)],
                        fill: Paint::Solid(c),
                        stroke: None,
                        shadow: 0.0,
                    }),
                    _ => v.push(Prim::Poly {
                        pts: vec![
                            (x - s, y - s * 0.4),
                            (x + s * 0.6, y - s),
                            (x + s, y + s * 0.4),
                            (x - s * 0.6, y + s),
                        ],
                        fill: Paint::Solid(c),
                        stroke: None,
                        shadow: 0.0,
                    }),
                }
            }
        }
        "kids" => {
            let sun = Color::hex(0xf7c948);
            v.push(Prim::Circle {
                x: w - 46.0,
                y: 44.0,
                r: 30.0,
                fill: Paint::Radial(sun.lighten(0.4), sun),
                stroke: None,
                shadow: 0.0,
            });
            for (cx, cy) in [(60.0, 90.0), (w * 0.55, 150.0)] {
                for (dx, dy, r) in [
                    (-18.0, 4.0, 14.0),
                    (0.0, -6.0, 18.0),
                    (20.0, 2.0, 15.0),
                    (6.0, 8.0, 14.0),
                ] {
                    v.push(Prim::Circle {
                        x: cx + dx,
                        y: cy + dy,
                        r,
                        fill: Paint::Solid(Color(255, 255, 255, if dark { 22 } else { 120 })),
                        stroke: None,
                        shadow: 0.0,
                    });
                }
            }
            let grass = Color::hex(0x6cc070);
            v.push(Prim::Circle {
                x: w * 0.2,
                y: h + 40.0,
                r: 120.0,
                fill: Paint::Solid(a(grass, if dark { 36 } else { 60 })),
                stroke: None,
                shadow: 0.0,
            });
            v.push(Prim::Circle {
                x: w * 0.75,
                y: h + 70.0,
                r: 150.0,
                fill: Paint::Solid(a(grass, if dark { 30 } else { 48 })),
                stroke: None,
                shadow: 0.0,
            });
        }
        _ => {
            let wood = Color::hex(0xb8742a);
            let mut y = 40.0;
            while y < h {
                v.push(Prim::Line {
                    x1: 10.0,
                    y1: y,
                    x2: w - 10.0,
                    y2: y,
                    w: 1.0,
                    color: a(wood, if dark { 22 } else { 26 }),
                    dash: true,
                });
                y += 46.0;
            }
            for i in 0..5 {
                v.push(Prim::Circle {
                    x: w - 24.0,
                    y: 60.0 + i as f32 * 90.0,
                    r: 7.0,
                    fill: Paint::Solid(a(wood, 36)),
                    stroke: None,
                    shadow: 0.0,
                });
            }
        }
    }
    v
}

// ───────────────────────── piste (fracții din antet) ─────────────────────────

#[derive(Clone, Debug)]
struct Track {
    label: String,
    v: f32,
    max: f32,
}

fn tracks_of(line: &str) -> Vec<Track> {
    let mut out = Vec::new();
    for (k, v) in kvs(line) {
        if let Some((a, b)) = frac(&v) {
            if b >= 2.0 && b <= 400.0 {
                out.push(Track {
                    label: k,
                    v: a,
                    max: b,
                });
            }
        }
    }
    out
}

fn is_round_label(l: &str) -> bool {
    let n = strip_dia(l);
    [
        "runda", "tura", "etapa", "misiun", "ziua", "mutarea", "nivel", "scenariu", "capitol",
        "pas", "luna", "an ",
    ]
    .iter()
    .any(|k| n.contains(k))
}

fn is_danger_label(l: &str) -> bool {
    let n = strip_dia(l);
    [
        "amenint",
        "timp",
        "respinger",
        "alarm",
        "infest",
        "destin",
        "ceas",
        "foam",
        "presiune",
        "pericol",
        "dezastr",
        "focar",
        "epidem",
        "boala",
        "raz",
        "stricaci",
        "cutremur",
        "furtun",
        "insta",
        "nivelul apei",
        "apa",
        "flacar",
        "cenus",
        "ger",
        "cutit",
        "mizerie",
        "pierd",
        "sabot",
        "intunec",
        "umbr",
    ]
    .iter()
    .any(|k| n.contains(k))
}

fn track_panel(cv: &mut Cv, fam: &str, tr: &[Track]) {
    if tr.is_empty() {
        return;
    }
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let w = cv.w - 2.0 * M;
    let row_h = 32.0;
    let h = tr.len() as f32 * row_h + 14.0;
    let acc = family_accent(fam, th);
    cv.sc.push(Prim::Rect {
        x: M,
        y: cv.y,
        w,
        h,
        r: 12.0,
        fill: Paint::VGrad(p.panel, p.panel.mix(acc, 0.1)),
        stroke: Some(Stroke {
            color: p.panel_edge,
            w: 1.0,
        }),
        shadow: 4.0,
    });
    let lab_w = (w * 0.3).clamp(78.0, 130.0);
    for (i, t) in tr.iter().enumerate() {
        let y = cv.y + 7.0 + i as f32 * row_h + row_h / 2.0;
        let round = is_round_label(&t.label);
        let danger = !round && is_danger_label(&t.label);
        let col = if round {
            th.accent2
        } else if danger {
            th.bad
        } else {
            th.good
        };
        let lab = format!("{}", t.label);
        cv.sc.text(
            M + 12.0,
            y,
            &fit(&lab, 13.0, lab_w - 8.0),
            13.0,
            p.ink,
            Align::Left,
            true,
        );
        let x0 = M + 12.0 + lab_w;
        let avail = w - lab_w - 24.0 - 44.0;
        if t.max <= 18.0 && avail / t.max >= 11.0 {
            let n = t.max as usize;
            let cell = (avail / t.max).min(30.0);
            let gap = 3.0;
            for k in 0..n {
                let cx = x0 + k as f32 * cell;
                let filled = (k as f32) < t.v;
                let cur = round && (k as f32 + 1.0 == t.v);
                let c = if filled {
                    col.mix(
                        if danger {
                            Color::hex(0xff9a3c)
                        } else {
                            Color::hex(0xffffff)
                        },
                        (k as f32 / t.max) * if danger { 0.7 } else { 0.0 },
                    )
                } else {
                    p.panel.mix(p.dim, 0.18)
                };
                cv.sc.push(Prim::Rect {
                    x: cx,
                    y: y - 9.0,
                    w: cell - gap,
                    h: 18.0,
                    r: if round { 9.0 } else { 5.0 },
                    fill: Paint::VGrad(c.lighten(if filled { 0.2 } else { 0.0 }), c),
                    stroke: Some(Stroke {
                        color: if cur { th.gold } else { Color(0, 0, 0, 40) },
                        w: if cur { 2.2 } else { 1.0 },
                    }),
                    shadow: 0.0,
                });
            }
            if danger {
                glyph(
                    &mut cv.sc,
                    Glyph::Monster,
                    x0 + n as f32 * cell + 8.0,
                    y,
                    8.0,
                    th.bad,
                );
            }
        } else {
            cv.sc.push(Prim::Gauge {
                x: x0,
                y: y - 7.0,
                w: avail,
                h: 14.0,
                value: t.v,
                max: t.max,
                color: col,
                label: String::new(),
            });
        }
        cv.sc.text(
            M + w - 12.0,
            y,
            &format!("{}/{}", t.v as i64, t.max as i64),
            13.0,
            p.ink,
            Align::Right,
            true,
        );
    }
    cv.y += h + 10.0;
}

// ───────────────────────── fișe de erou ─────────────────────────

#[derive(Clone, Debug)]
struct Ent {
    n: String,
    name: String,
    stats: Vec<(String, String)>,
    tags: Vec<String>,
}

fn class_glyph(name: &str, idx: usize) -> Glyph {
    let n = strip_dia(name);
    let has = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    if has(&[
        "mag",
        "vraci",
        "alchim",
        "vrajit",
        "preot",
        "predic",
        "tolmaci",
        "talmaci",
        "druid",
        "cunoasc",
        "arhivist",
        "sfatuit",
        "ghicit",
        "oculta",
        "iscoditor",
        "trubadur",
    ]) {
        Glyph::Staff
    } else if has(&[
        "arc",
        "tragator",
        "pusca",
        "vanator",
        "cercet",
        "pandar",
        "caraus",
        "pastor",
        "cartograf",
    ]) {
        Glyph::Bow
    } else if has(&[
        "pavaz", "paladin", "strajer", "capitan", "gardian", "garda", "strajă", "cavaler", "armur",
        "paznic", "medic", "doctor", "legist", "scutier",
    ]) {
        Glyph::Shield
    } else if has(&[
        "hot",
        "iscoada",
        "talhar",
        "umbra",
        "contrabandist",
        "spion",
        "culise",
        "seducator",
        "pumnal",
        "ucigas",
    ]) {
        Glyph::Dagger
    } else if has(&[
        "spadasin",
        "ciomag",
        "mercenar",
        "luptator",
        "soldat",
        "gladiator",
        "calaret",
        "ucenic",
    ]) {
        Glyph::Sword
    } else {
        [
            Glyph::Sword,
            Glyph::Shield,
            Glyph::Staff,
            Glyph::Bow,
            Glyph::Dagger,
        ][idx % 5]
    }
}

fn parse_ent(line: &str) -> Option<Ent> {
    let t = line.trim();
    if t.is_empty() || line.len() > 600 {
        return None;
    }
    // „erou 0: Nume (PV 13, ...)”
    if let Some((head, rest)) = t.split_once(':') {
        let mut hw = head.split_whitespace();
        if let (Some(w0), Some(w1), None) = (hw.next(), hw.next(), hw.next()) {
            if w0.chars().all(|c| c.is_lowercase()) && is_num(w1) && w0.chars().count() >= 3 {
                let rest = rest.trim();
                if let (Some(a), true) = (rest.find('('), rest.ends_with(')')) {
                    let name = rest[..a].trim().to_string();
                    let inner = &rest[a + 1..rest.len() - 1];
                    let (stats, tags) = split_stats(inner);
                    if !name.is_empty() && stats.len() >= 2 {
                        return Some(Ent {
                            n: w1.to_string(),
                            name,
                            stats,
                            tags,
                        });
                    }
                }
            }
        }
    }
    // „1. Nume — PV 16, Luptă 4/6, …”
    let (num, rest) = t.split_once(|c: char| c == '.' || c == ')')?;
    if !is_num(num.trim()) {
        return None;
    }
    let (name, stats_s) = rest.split_once(" — ")?;
    let (stats, tags) = split_stats(stats_s);
    if stats.len() >= 2
        && stats
            .iter()
            .any(|(k, _)| strip_dia(k).starts_with("pv") || strip_dia(k).contains("viata"))
    {
        Some(Ent {
            n: num.trim().to_string(),
            name: name.trim().to_string(),
            stats,
            tags,
        })
    } else {
        None
    }
}

fn split_stats(s: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut stats = Vec::new();
    let mut tags = Vec::new();
    let mut rest = s.to_string();
    // «special „X” (…)»
    if let Some(i) = rest.find("special") {
        tags.push(rest[i..].trim().trim_end_matches(')').to_string());
        rest.truncate(i);
    }
    for part in rest.split(',') {
        let kv = kvs(part);
        if kv.is_empty() {
            let p = part.trim();
            if !p.is_empty() {
                tags.push(p.to_string());
            }
        } else {
            stats.extend(kv);
        }
    }
    (stats, tags)
}

fn hero_cards(cv: &mut Cv, ents: &[Ent]) {
    if ents.is_empty() {
        return;
    }
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let avail = cv.w - 2.0 * M;
    let gap = 10.0;
    let cols = (((avail + gap) / (176.0 + gap)) as usize)
        .clamp(1, 4)
        .min(ents.len());
    let cw = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
    let pickable = ents.iter().any(|e| cv.cx.union.contains(&e.n));
    if !pickable {
        let cols = (((avail + gap) / (170.0 + gap)) as usize)
            .clamp(1, 4)
            .min(ents.len());
        let cw = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
        let mut y = cv.y;
        for chunk in ents.chunks(cols) {
            for (j, e) in chunk.iter().enumerate() {
                let x = M + j as f32 * (cw + gap);
                let idx: usize = e.n.parse().unwrap_or(j);
                let base = th.tint(idx % 8);
                cv.sc.push(Prim::Rect {
                    x,
                    y,
                    w: cw,
                    h: 44.0,
                    r: 22.0,
                    fill: Paint::VGrad(p.panel, p.panel.mix(base, 0.16)),
                    stroke: Some(Stroke {
                        color: base.a(160),
                        w: 1.2,
                    }),
                    shadow: 3.0,
                });
                cv.sc.circle_s(
                    x + 23.0,
                    y + 22.0,
                    16.0,
                    Paint::VGrad(base.lighten(0.15), base.darken(0.3)),
                    Stroke {
                        color: Color(255, 255, 255, 120),
                        w: 1.0,
                    },
                    0.0,
                );
                glyph(
                    &mut cv.sc,
                    class_glyph(&e.name, idx),
                    x + 23.0,
                    y + 22.0,
                    10.0,
                    Color::hex(0xf4d27a),
                );
                cv.sc.text(
                    x + 46.0,
                    y + 16.0,
                    &fit(&e.name, 12.5, cw - 100.0),
                    12.5,
                    p.ink,
                    Align::Left,
                    true,
                );
                let sub: Vec<String> = e
                    .stats
                    .iter()
                    .skip(1)
                    .take(3)
                    .map(|(k, v)| format!("{} {}", k.chars().take(3).collect::<String>(), v))
                    .collect();
                cv.sc.text(
                    x + 46.0,
                    y + 32.0,
                    &fit(&sub.join(" · "), 10.5, cw - 100.0),
                    10.5,
                    p.dim,
                    Align::Left,
                    false,
                );
                if let Some((k, v)) = e.stats.first() {
                    glyph(
                        &mut cv.sc,
                        Glyph::Heart,
                        x + cw - 40.0,
                        y + 22.0,
                        6.0,
                        th.tint(0),
                    );
                    cv.sc
                        .text(x + cw - 14.0, y + 22.0, v, 14.0, p.ink, Align::Right, true);
                    let _ = k;
                }
            }
            y += 54.0;
        }
        cv.y = y;
        return;
    }
    let max_rows = ents.iter().map(|e| e.stats.len().min(5)).max().unwrap_or(3);
    let tag_h = if ents.iter().any(|e| !e.tags.is_empty()) {
        30.0
    } else {
        0.0
    };
    let ch = 62.0 + max_rows as f32 * 17.0 + tag_h + 8.0;
    let mut y = cv.y;
    for (row, chunk) in ents.chunks(cols).enumerate() {
        let _ = row;
        for (j, e) in chunk.iter().enumerate() {
            let x = M + j as f32 * (cw + gap);
            let idx: usize = e.n.parse().unwrap_or(j);
            let base = th.tint(idx % 8);
            let st = if cv.cx.pick.iter().any(|q| *q == e.n) {
                State::Selected
            } else if cv.cx.union.contains(&e.n) {
                State::Hint
            } else {
                State::Normal
            };
            let (sc_col, sc_w) = match st {
                State::Selected => (th.gold, 3.0),
                State::Hint => (th.hint, 2.2),
                _ => (p.panel_edge, 1.2),
            };
            cv.sc.push(Prim::Rect {
                x,
                y,
                w: cw,
                h: ch,
                r: 12.0,
                fill: Paint::VGrad(p.panel.lighten(0.02), p.panel.mix(base, 0.1)),
                stroke: Some(Stroke {
                    color: sc_col,
                    w: sc_w,
                }),
                shadow: 6.0,
            });
            // antet colorat
            cv.sc.push(Prim::Rect {
                x: x + 1.0,
                y: y + 1.0,
                w: cw - 2.0,
                h: 44.0,
                r: 11.0,
                fill: Paint::VGrad(base.lighten(0.15), base.darken(0.3)),
                stroke: None,
                shadow: 0.0,
            });
            cv.sc.circle_s(
                x + 28.0,
                y + 24.0,
                19.0,
                Paint::Solid(Color(255, 255, 255, 48)),
                Stroke {
                    color: Color(255, 255, 255, 150),
                    w: 1.3,
                },
                0.0,
            );
            glyph(
                &mut cv.sc,
                class_glyph(&e.name, idx),
                x + 28.0,
                y + 24.0,
                12.0,
                Color::hex(0xf4d27a),
            );
            cv.sc.text(
                x + 54.0,
                y + 24.0,
                &fit(&e.name, 14.0, cw - 62.0),
                14.0,
                Color(255, 255, 255, 255),
                Align::Left,
                true,
            );
            // statistici
            let mut sy = y + 56.0;
            for (k, v) in e.stats.iter().take(5) {
                let low = strip_dia(k);
                let is_hp = low.starts_with("pv") || low.contains("viata");
                if is_hp {
                    glyph(&mut cv.sc, Glyph::Heart, x + 16.0, sy, 6.5, th.tint(0));
                    cv.sc.text(
                        x + 28.0,
                        sy,
                        &fit(&format!("{k}"), 12.0, 60.0),
                        12.0,
                        p.dim,
                        Align::Left,
                        false,
                    );
                    cv.sc
                        .text(x + cw - 12.0, sy, v, 14.0, p.ink, Align::Right, true);
                } else {
                    cv.sc.text(
                        x + 12.0,
                        sy,
                        &fit(k, 12.0, cw * 0.5),
                        12.0,
                        p.dim,
                        Align::Left,
                        false,
                    );
                    if let Some((a, b)) = frac(v) {
                        let n = (b as usize).min(8).max(1);
                        let ps = 8.0;
                        let x1 = x + cw - 12.0 - n as f32 * (ps * 2.0 + 3.0);
                        for q in 0..n {
                            let on = (q as f32) < a;
                            cv.sc.push(Prim::Circle {
                                x: x1 + ps + q as f32 * (ps * 2.0 + 3.0),
                                y: sy,
                                r: ps - 1.5,
                                fill: Paint::Radial(
                                    if on { base.lighten(0.5) } else { p.panel },
                                    if on { base } else { p.panel.mix(p.dim, 0.25) },
                                ),
                                stroke: Some(Stroke {
                                    color: Color(0, 0, 0, 60),
                                    w: 0.8,
                                }),
                                shadow: 0.0,
                            });
                        }
                    } else {
                        cv.sc
                            .text(x + cw - 12.0, sy, v, 14.0, p.ink, Align::Right, true);
                    }
                }
                sy += 17.0;
            }
            if let Some(t) = e.tags.first() {
                cv.sc.line(
                    x + 12.0,
                    y + ch - 28.0,
                    x + cw - 12.0,
                    y + ch - 28.0,
                    1.0,
                    p.panel_edge,
                );
                glyph(
                    &mut cv.sc,
                    Glyph::Star,
                    x + 17.0,
                    y + ch - 15.0,
                    6.0,
                    th.gold,
                );
                cv.sc.text(
                    x + 28.0,
                    y + ch - 15.0,
                    &fit(t, 11.5, cw - 40.0),
                    11.5,
                    p.ink.mix(p.dim, 0.3),
                    Align::Left,
                    false,
                );
            }
            if cv.cx.union.contains(&e.n) {
                cv.claimed.insert(e.n.clone());
                cv.sc
                    .hit(Shape::Rect(x, y, cw, ch), e.n.clone(), None, e.name.clone());
            }
        }
        y += ch + 10.0;
    }
    cv.y = y;
}

// ───────────────────────── jucători / locuri ─────────────────────────

#[derive(Clone, Debug)]
struct Seat {
    id: String,
    idx: usize,
    name: String,
    stats: Vec<(String, String)>,
}

fn seat_id(t: &str) -> Option<(String, usize, &str)> {
    // „J1 …” / „J1: …” / „Jucător 1 (X): …” / „Jucătorul 2 …”
    let low: Vec<char> = t.chars().collect();
    if low.first() == Some(&'J') && low.get(1).is_some_and(|c| c.is_ascii_digit()) {
        let n = low[1].to_digit(10)? as usize;
        let rest: String = low[2..].iter().collect();
        let leak: &str = &t[2..];
        let _ = rest;
        return Some((
            format!("J{n}"),
            n,
            leak.trim_start_matches(|c: char| c == ':' || c == ' '),
        ));
    }
    for pre in ["Jucătorul ", "Jucător ", "Jucatorul ", "Jucator "] {
        if let Some(r) = t.strip_prefix(pre) {
            let d = r.chars().next()?;
            if d.is_ascii_digit() {
                let n = d.to_digit(10)? as usize;
                let mut r = &r[1..];
                if let Some(i) = r.find(')') {
                    if r.trim_start().starts_with('(') {
                        r = &r[i + 1..];
                    }
                }
                return Some((
                    format!("J{n}"),
                    n,
                    r.trim_start_matches(|c: char| c == ':' || c == ' '),
                ));
            }
        }
    }
    None
}

fn parse_seat(line: &str) -> Option<Seat> {
    let t = line.trim();
    if line.len() > 220 || t.contains("în mână") {
        return None;
    }
    let (id, n, rest) = seat_id(t)?;
    let (name, stats_s) = match rest.split_once(" — ") {
        Some((a, b)) if a.chars().count() <= 40 => (a.trim().to_string(), b),
        _ => (String::new(), rest),
    };
    let stats: Vec<(String, String)> = kvs(stats_s);
    if stats.is_empty() {
        return None;
    }
    Some(Seat {
        id,
        idx: n.saturating_sub(1),
        name,
        stats,
    })
}

fn seat_cards(cv: &mut Cv, seats: &[Seat], mover: Option<usize>) {
    if seats.is_empty() {
        return;
    }
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let avail = cv.w - 2.0 * M;
    let gap = 10.0;
    let compact = seats
        .iter()
        .all(|s| s.stats.len() <= 2 && s.stats.iter().all(|(_, v)| frac(v).is_none()));
    let cols = (((avail + gap) / ((if compact { 150.0 } else { 210.0 }) + gap)) as usize)
        .clamp(1, 4)
        .min(seats.len());
    let cw = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
    let mut y = cv.y;
    for chunk in seats.chunks(cols) {
        if compact {
            for (j, s) in chunk.iter().enumerate() {
                let x = M + j as f32 * (cw + gap);
                let col = pcol(th, s.idx);
                let is_mv = mover == Some(s.idx);
                cv.sc.push(Prim::Rect {
                    x,
                    y,
                    w: cw,
                    h: 46.0,
                    r: 23.0,
                    fill: Paint::VGrad(p.panel, p.panel.mix(col, 0.14)),
                    stroke: Some(Stroke {
                        color: if is_mv { th.gold } else { p.panel_edge },
                        w: if is_mv { 2.5 } else { 1.1 },
                    }),
                    shadow: 4.0,
                });
                avatar(&mut cv.sc, x + 25.0, y + 23.0, 16.0, col, &s.id, th);
                let nm = if s.name.is_empty() {
                    s.id.clone()
                } else {
                    s.name.clone()
                };
                let vals: Vec<String> = s.stats.iter().map(|(_, v)| v.clone()).collect();
                let vtxt = vals.join(" · ");
                let vw = tw(&vtxt, 18.0) + 10.0;
                cv.sc.text(
                    x + 48.0,
                    y + 16.0,
                    &fit(&nm, 13.0, cw - 60.0 - vw),
                    13.0,
                    p.ink,
                    Align::Left,
                    true,
                );
                cv.sc.text(
                    x + 48.0,
                    y + 33.0,
                    &fit(
                        &s.stats
                            .iter()
                            .map(|(k, _)| k.clone())
                            .collect::<Vec<_>>()
                            .join(" · "),
                        10.5,
                        cw - 60.0 - vw,
                    ),
                    10.5,
                    p.dim,
                    Align::Left,
                    false,
                );
                cv.sc.text(
                    x + cw - 16.0,
                    y + 23.0,
                    &vtxt,
                    18.0,
                    p.ink,
                    Align::Right,
                    true,
                );
            }
            y += 56.0;
            continue;
        }
        let mut ch_max: f32 = 0.0;
        for (j, s) in chunk.iter().enumerate() {
            let x = M + j as f32 * (cw + gap);
            let col = pcol(th, s.idx);
            let hp = s
                .stats
                .iter()
                .find_map(|(k, v)| frac(v).map(|f| (k.clone(), f)));
            let others: Vec<&(String, String)> = s
                .stats
                .iter()
                .filter(|(_, v)| frac(v).is_none())
                .take(4)
                .collect();
            let rows = (others.len() + 1) / 2;
            let h = 52.0 + if hp.is_some() { 20.0 } else { 0.0 } + rows as f32 * 22.0;
            ch_max = ch_max.max(h);
            let is_mv = mover == Some(s.idx);
            cv.sc.push(Prim::Rect {
                x,
                y,
                w: cw,
                h,
                r: 12.0,
                fill: Paint::VGrad(p.panel, p.panel.mix(col, 0.12)),
                stroke: Some(Stroke {
                    color: if is_mv { th.gold } else { p.panel_edge },
                    w: if is_mv { 2.5 } else { 1.1 },
                }),
                shadow: 4.0,
            });
            avatar(&mut cv.sc, x + 28.0, y + 28.0, 17.0, col, &s.id, th);
            let nm = if s.name.is_empty() {
                s.id.clone()
            } else {
                format!("{}", s.name)
            };
            cv.sc.text(
                x + 54.0,
                y + if s.name.is_empty() { 28.0 } else { 20.0 },
                &fit(&nm, 14.0, cw - 62.0),
                14.0,
                p.ink,
                Align::Left,
                true,
            );
            if !s.name.is_empty() {
                cv.sc
                    .text(x + 54.0, y + 38.0, &s.id, 11.0, p.dim, Align::Left, false);
            }
            let mut sy = y + 52.0;
            if let Some((k, (a, b))) = hp {
                glyph(
                    &mut cv.sc,
                    Glyph::Heart,
                    x + 16.0,
                    sy + 8.0,
                    6.0,
                    th.tint(0),
                );
                cv.sc.push(Prim::Gauge {
                    x: x + 28.0,
                    y: sy + 3.0,
                    w: cw - 28.0 - 60.0,
                    h: 10.0,
                    value: a,
                    max: b.max(1.0),
                    color: th.bad.mix(th.good, (a / b.max(1.0)).clamp(0.0, 1.0)),
                    label: String::new(),
                });
                cv.sc.text(
                    x + cw - 12.0,
                    sy + 8.0,
                    &format!("{}/{}", a as i64, b as i64),
                    12.0,
                    p.ink,
                    Align::Right,
                    true,
                );
                let _ = k;
                sy += 20.0;
            }
            for (i, (k, v)) in others.iter().enumerate() {
                let cx = x + 12.0 + (i % 2) as f32 * (cw - 12.0) / 2.0;
                let yy = sy + (i / 2) as f32 * 22.0 + 10.0;
                cv.sc.text(
                    cx,
                    yy,
                    &fit(k, 11.0, (cw - 12.0) / 2.0 - 34.0),
                    11.0,
                    p.dim,
                    Align::Left,
                    false,
                );
                cv.sc.text(
                    cx + (cw - 12.0) / 2.0 - 12.0,
                    yy,
                    v,
                    13.5,
                    p.ink,
                    Align::Right,
                    true,
                );
            }
        }
        y += ch_max + 10.0;
    }
    cv.y = y;
}

fn pcol(th: &Theme, idx: usize) -> Color {
    match idx {
        0 => th.tint(0),
        1 => th.tint(3),
        i => th.tint((i + 3) % 8),
    }
}

fn avatar(sc: &mut Scene, x: f32, y: f32, r: f32, col: Color, label: &str, th: &Theme) {
    sc.push(Prim::Circle {
        x,
        y,
        r,
        fill: Paint::Radial(col.lighten(0.45), col.darken(0.1)),
        stroke: Some(Stroke {
            color: Color(0, 0, 0, 90),
            w: 1.2,
        }),
        shadow: 3.0,
    });
    // cap + umeri
    sc.push(Prim::Circle {
        x,
        y: y - r * 0.22,
        r: r * 0.32,
        fill: Paint::Solid(Color(255, 255, 255, 235)),
        stroke: None,
        shadow: 0.0,
    });
    let mut pts = Vec::new();
    for i in 0..=8 {
        let a = std::f32::consts::PI + i as f32 * std::f32::consts::PI / 8.0;
        pts.push((x + a.cos() * r * 0.62, y + r * 0.62 + a.sin() * r * 0.5));
    }
    sc.push(Prim::Poly {
        pts,
        fill: Paint::Solid(Color(255, 255, 255, 235)),
        stroke: None,
        shadow: 0.0,
    });
    let _ = (label, th);
}

// ───────────────────────── masa rotundă (party) ─────────────────────────

fn mover_of(render: &str) -> Option<usize> {
    let i = render.find("La mutare")?;
    let tail = &render[i..];
    let d = tail.chars().find(|c| c.is_ascii_digit())?;
    Some((d.to_digit(10)? as usize).saturating_sub(1))
}

fn scores_of(line: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let toks: Vec<&str> = line.split_whitespace().collect();
    let sc_ctx = strip_dia(line);
    if !(sc_ctx.contains("scor")
        || sc_ctx.contains("punct")
        || sc_ctx.contains("victori")
        || sc_ctx.contains("plac")
        || sc_ctx.contains("bani")
        || sc_ctx.contains("monede"))
    {
        return out;
    }
    for (i, t) in toks.iter().enumerate() {
        let tt = clean(t);
        let mut ch = tt.chars();
        if ch.next() == Some('J') {
            if let Some(d) = ch.next().and_then(|c| c.to_digit(10)) {
                if ch.next().is_none() {
                    // J1 17   |   J1 = 17 | 17 J1 (formă „0 – 0 J2”)
                    if let Some(nx) = toks.get(i + 1) {
                        let nv = clean(nx);
                        if is_num(nv) && !out.iter().any(|(k, _)| *k == d as usize - 1) {
                            out.push((d as usize - 1, nv.to_string()));
                        }
                    }
                }
            }
        }
    }
    if out.len() < 2 {
        out.clear();
        // „Scor: J1 0 – 0 J2”
        if let Some(i) = toks.iter().position(|t| *t == "–" || *t == "-") {
            if i >= 1
                && i + 1 < toks.len()
                && is_num(clean(toks[i - 1]))
                && is_num(clean(toks[i + 1]))
                && toks.iter().any(|t| clean(t) == "J1")
                && toks.iter().any(|t| clean(t) == "J2")
            {
                out.push((0, clean(toks[i - 1]).to_string()));
                out.push((1, clean(toks[i + 1]).to_string()));
            }
        }
    }
    out.sort_by_key(|(k, _)| *k);
    out
}

fn seats_count(render: &str) -> usize {
    let mut n = 0;
    for k in 1..=8usize {
        if render.contains(&format!("J{k}"))
            || render.contains(&format!("Jucătorul {k}"))
            || render.contains(&format!("Jucător {k}"))
        {
            n = k;
        }
    }
    // „(4 locuri)”, „locul 4”, „Locuri: 1 2 3 4 5”
    for l in render.lines().take(6) {
        if let Some(i) = l.find(" locuri") {
            let pre: String = l[..i]
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            if let Ok(v) = pre.parse::<usize>() {
                n = n.max(v);
            }
        }
        if let Some(rest) = l.strip_prefix("Locuri:") {
            n = n.max(rest.split_whitespace().filter(|t| is_num(t)).count());
        }
    }
    let robots: std::collections::BTreeSet<&str> = render
        .split("Robot ")
        .skip(1)
        .filter_map(|s| s.split(|c: char| !c.is_alphanumeric()).next())
        .filter(|s| !s.is_empty())
        .collect();
    n = n.max(2 + robots.len().min(6));
    n.clamp(2, 8)
}

fn round_table(
    cv: &mut Cv,
    n: usize,
    scores: &[(usize, String)],
    mover: Option<usize>,
    robots: &[String],
) {
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let w = cv.w - 2.0 * M;
    let h = if n <= 2 {
        150.0
    } else if n <= 4 {
        190.0
    } else {
        210.0
    };
    cv.sc.push(Prim::Rect {
        x: M,
        y: cv.y,
        w,
        h,
        r: 14.0,
        fill: Paint::VGrad(p.panel, p.panel.mix(p.accent, 0.1)),
        stroke: Some(Stroke {
            color: p.panel_edge,
            w: 1.0,
        }),
        shadow: 4.0,
    });
    let (cx, cy) = (M + w / 2.0, cv.y + h / 2.0);
    let rx = (w * 0.3).min(210.0);
    let ry = h * 0.2;
    let wood = if th.dark {
        Color::hex(0x5b3d1f)
    } else {
        Color::hex(0xb98649)
    };
    cv.sc.push(Prim::Poly {
        pts: ellipse(cx, cy, rx + 8.0, ry + 8.0, 48),
        fill: Paint::VGrad(wood.lighten(0.2), wood.darken(0.2)),
        stroke: Some(Stroke {
            color: Color(0, 0, 0, 90),
            w: 1.2,
        }),
        shadow: 6.0,
    });
    let felt = if th.dark {
        Color::hex(0x24543f)
    } else {
        Color::hex(0x3b8663)
    };
    cv.sc.push(Prim::Poly {
        pts: ellipse(cx, cy, rx - 4.0, ry - 4.0, 48),
        fill: Paint::VGrad(felt.lighten(0.15), felt.darken(0.1)),
        stroke: None,
        shadow: 0.0,
    });
    glyph(
        &mut cv.sc,
        Glyph::Star,
        cx,
        cy,
        11.0,
        Color::hex(0xf4d27a).a(170),
    );
    for i in 0..n {
        let a0 = if n == 2 {
            std::f32::consts::PI
        } else {
            -std::f32::consts::FRAC_PI_2
        };
        let a = a0 + i as f32 * std::f32::consts::TAU / n as f32;
        let (sx, sy) = (cx + a.cos() * (rx + 34.0), cy + a.sin() * (ry + 22.0));
        let is_robot = i >= 2 && i - 2 < robots.len();
        let col = pcol(th, i);
        let is_mv = mover == Some(i);
        if is_mv {
            cv.sc.push(Prim::Circle {
                x: sx,
                y: sy,
                r: 23.0,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: th.gold,
                    w: 3.0,
                }),
                shadow: 0.0,
            });
        }
        if is_robot {
            cv.sc.push(Prim::Rect {
                x: sx - 15.0,
                y: sy - 15.0,
                w: 30.0,
                h: 30.0,
                r: 8.0,
                fill: Paint::VGrad(col.lighten(0.4), col),
                stroke: Some(Stroke {
                    color: Color(0, 0, 0, 90),
                    w: 1.2,
                }),
                shadow: 3.0,
            });
            cv.sc.circle(
                sx - 5.5,
                sy - 3.0,
                3.0,
                Paint::Solid(Color(255, 255, 255, 255)),
            );
            cv.sc.circle(
                sx + 5.5,
                sy - 3.0,
                3.0,
                Paint::Solid(Color(255, 255, 255, 255)),
            );
            cv.sc.line(
                sx - 6.0,
                sy + 6.0,
                sx + 6.0,
                sy + 6.0,
                2.0,
                Color(255, 255, 255, 255),
            );
            cv.sc.line(sx, sy - 15.0, sx, sy - 21.0, 1.5, p.dim);
        } else {
            avatar(&mut cv.sc, sx, sy, 16.0, col, "", th);
        }
        let name = if is_robot {
            format!("Robot {}", robots[i - 2])
        } else {
            format!("J{}", i + 1)
        };
        let sc = scores.iter().find(|(k, _)| *k == i).map(|(_, v)| v.clone());
        let ly = if sy > cy + ry * 0.6 {
            sy - 28.0
        } else {
            sy + 28.0
        };
        let lbl = match &sc {
            Some(v) => format!("{name}  {v}"),
            None => name,
        };
        let lw = tw(&lbl, 12.0) + 14.0;
        let lx = (sx - lw / 2.0).clamp(M + 4.0, M + w - lw - 4.0);
        cv.sc.rect_s(
            lx,
            ly - 10.0,
            lw,
            20.0,
            10.0,
            Paint::Solid(p.panel),
            Stroke {
                color: if is_mv { th.gold } else { p.panel_edge },
                w: 1.0,
            },
            0.0,
        );
        cv.sc
            .text(lx + lw / 2.0, ly, &lbl, 12.0, p.ink, Align::Center, true);
    }
    cv.y += h + 10.0;
}

fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, n: usize) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            (cx + a.cos() * rx, cy + a.sin() * ry)
        })
        .collect()
}

fn role_card(cv: &mut Cv, role: &str) {
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let w = (cv.w - 2.0 * M).min(420.0);
    let h = 66.0;
    let n = strip_dia(role);
    let evil = [
        "impostor",
        "sabotor",
        "lup",
        "mafi",
        "spion",
        "vampir",
        "tradator",
        "ucigas",
        "vrajitoare",
        "strigoi",
        "infiltrat",
    ]
    .iter()
    .any(|k| n.contains(k));
    let col = if evil { th.bad } else { th.good };
    let x = M;
    cv.sc.push(Prim::Rect {
        x,
        y: cv.y,
        w,
        h,
        r: 14.0,
        fill: Paint::VGrad(
            col.lighten(0.15)
                .mix(p.panel, if th.dark { 0.7 } else { 0.78 }),
            p.panel.mix(col, 0.25),
        ),
        stroke: Some(Stroke { color: col, w: 2.0 }),
        shadow: 5.0,
    });
    cv.sc.circle_s(
        x + 36.0,
        cv.y + h / 2.0,
        25.0,
        Paint::Solid(col.a(40)),
        Stroke {
            color: col.a(160),
            w: 1.5,
        },
        0.0,
    );
    glyph(
        &mut cv.sc,
        if evil { Glyph::Mask } else { Glyph::Eye },
        x + 36.0,
        cv.y + h / 2.0,
        15.0,
        col,
    );
    cv.sc.text(
        x + 74.0,
        cv.y + 21.0,
        "ROLUL TĂU — SECRET",
        10.5,
        p.dim,
        Align::Left,
        true,
    );
    cv.sc.text(
        x + 74.0,
        cv.y + 43.0,
        &fit(role, 19.0, w - 120.0),
        19.0,
        p.ink,
        Align::Left,
        true,
    );
    glyph(
        &mut cv.sc,
        Glyph::Lock,
        x + w - 24.0,
        cv.y + h / 2.0,
        9.0,
        p.dim,
    );
    cv.y += h + 10.0;
}

// ───────────────────────── curse / piste de pioni ─────────────────────────

#[derive(Clone, Debug)]
struct Lane {
    n: String,
    name: String,
    note: String,
    pos: f32,
    max: Option<f32>,
}

fn parse_lane(line: &str) -> Option<Lane> {
    let t = line.trim();
    if t.len() > 90 {
        return None;
    }
    let (num, rest) = t.split_once(|c: char| c == '.' || c == ')')?;
    if !is_num(num.trim()) {
        return None;
    }
    let (left, right) = rest.rsplit_once(':')?;
    let right = right.trim();
    let (pos, max) = if let Some((a, b)) = frac(right) {
        (a, Some(b))
    } else if is_num(right) {
        (right.parse().ok()?, None)
    } else {
        return None;
    };
    let left = left.trim();
    let (name, note) = match left.split_once('(') {
        Some((a, b)) => (a.trim().to_string(), b.trim_end_matches(')').to_string()),
        None => (left.to_string(), String::new()),
    };
    if name.is_empty() {
        return None;
    }
    Some(Lane {
        n: num.trim().to_string(),
        name,
        note,
        pos,
        max,
    })
}

fn race_lanes(cv: &mut Cv, lanes: &[Lane], finish_hint: Option<f32>, fam: &str) {
    if lanes.is_empty() {
        return;
    }
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let w = cv.w - 2.0 * M;
    let lane_h = 38.0;
    let h = lanes.len() as f32 * lane_h + 14.0;
    let monsters = lanes.iter().all(|l| l.max.is_some());
    cv.sc.push(Prim::Rect {
        x: M,
        y: cv.y,
        w,
        h,
        r: 14.0,
        fill: Paint::VGrad(p.panel, p.panel.mix(th.good, 0.1)),
        stroke: Some(Stroke {
            color: p.panel_edge,
            w: 1.0,
        }),
        shadow: 4.0,
    });
    let name_w = (w * 0.36).clamp(84.0, 170.0);
    for (i, l) in lanes.iter().enumerate() {
        let cy = cv.y + 7.0 + i as f32 * lane_h + lane_h / 2.0;
        let col = named_color(&l.name, i, th);
        let finish = l
            .max
            .or(finish_hint)
            .unwrap_or_else(|| lanes.iter().map(|q| q.pos).fold(10.0, f32::max))
            .max(1.0);
        // insignă
        let st = if cv.cx.pick.iter().any(|q| *q == l.n) {
            State::Selected
        } else if cv.cx.union.contains(&l.n) {
            State::Hint
        } else {
            State::Normal
        };
        cv.sc.circle_s(
            M + 22.0,
            cy,
            14.0,
            Paint::Radial(col.lighten(0.4), col),
            Stroke {
                color: if st == State::Hint {
                    th.hint
                } else if st == State::Selected {
                    th.gold
                } else {
                    Color(0, 0, 0, 80)
                },
                w: if st == State::Normal { 1.2 } else { 3.0 },
            },
            2.0,
        );
        cv.sc.text(
            M + 22.0,
            cy,
            &l.n,
            13.0,
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
        cv.sc.text(
            M + 44.0,
            cy - if l.note.is_empty() { 0.0 } else { 7.0 },
            &fit(&l.name, 13.0, name_w - 10.0),
            13.0,
            p.ink,
            Align::Left,
            true,
        );
        if !l.note.is_empty() {
            cv.sc.text(
                M + 44.0,
                cy + 8.0,
                &fit(&l.note, 10.5, name_w - 10.0),
                10.5,
                p.dim,
                Align::Left,
                false,
            );
        }
        let x0 = M + 44.0 + name_w;
        let x1 = M + w - 34.0;
        let tw_ = (x1 - x0).max(40.0);
        cv.sc.push(Prim::Rect {
            x: x0,
            y: cy - 8.0,
            w: tw_,
            h: 16.0,
            r: 8.0,
            fill: Paint::VGrad(p.panel.mix(p.dim, 0.3), p.panel.mix(p.dim, 0.12)),
            stroke: Some(Stroke {
                color: Color(0, 0, 0, 40),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        let steps = finish.min(40.0) as usize;
        if finish <= 40.0 {
            for k in 1..steps {
                let tx = x0 + tw_ * k as f32 / finish;
                cv.sc.line(tx, cy - 3.0, tx, cy + 3.0, 1.0, p.dim.a(110));
            }
        }
        let frac_ = (l.pos / finish).clamp(0.0, 1.0);
        let px = x0 + 10.0 + (tw_ - 20.0) * frac_;
        if monsters {
            cv.sc.push(Prim::Rect {
                x: x0,
                y: cy - 8.0,
                w: (tw_ * frac_).max(8.0),
                h: 16.0,
                r: 8.0,
                fill: Paint::VGrad(col.lighten(0.25), col),
                stroke: None,
                shadow: 0.0,
            });
            glyph(&mut cv.sc, Glyph::Monster, x1 + 16.0, cy, 11.0, col);
            cv.sc.text(
                x0 + tw_ / 2.0,
                cy,
                &format!("{}/{}", l.pos as i64, finish as i64),
                11.0,
                Color(255, 255, 255, 255),
                Align::Center,
                true,
            );
        } else {
            glyph(&mut cv.sc, Glyph::Flag, x1 + 16.0, cy, 11.0, th.bad);
            cv.sc.push(Prim::Token {
                x: px,
                y: cy - 1.0,
                r: 11.0,
                shape: if fam == "kids" {
                    TokenShape::Meeple
                } else {
                    TokenShape::Disc
                },
                color: col,
                glyph: String::new(),
                state: st,
            });
        }
        if cv.cx.union.contains(&l.n) {
            cv.claimed.insert(l.n.clone());
            cv.sc.hit(
                Shape::Rect(M, cy - lane_h / 2.0, w, lane_h),
                l.n.clone(),
                None,
                l.name.clone(),
            );
        }
    }
    cv.y += h + 10.0;
}

// ───────────────────────── hartă de noduri (cooperative) ─────────────────────────

#[derive(Clone, Debug)]
struct Node {
    id: usize,
    thr: Option<(f32, f32)>,
    pawns: Vec<String>,
    object: bool,
    exit: bool,
    chaser: bool,
    adj: Vec<usize>,
}

fn parse_node(line: &str) -> Option<Node> {
    let t = line.trim();
    let r = t.strip_prefix("nod ")?.trim_start();
    let end = r.find(|c: char| !c.is_ascii_digit())?;
    let id: usize = r[..end].parse().ok()?;
    let rest = &r[end..];
    let (left, right) = match rest.split_once("->") {
        Some((a, b)) => (a, b),
        None => (rest, ""),
    };
    let adj: Vec<usize> = right
        .split(|c: char| !c.is_ascii_digit())
        .filter(|x| !x.is_empty())
        .filter_map(|x| x.parse().ok())
        .collect();
    let thr = left.split_whitespace().find_map(frac);
    let mut pawns = Vec::new();
    for w in left.split_whitespace() {
        if w.starts_with('<') && w.ends_with('>') && w.len() > 2 {
            pawns.push(w[1..w.len() - 1].to_string());
        }
    }
    Some(Node {
        id,
        thr,
        pawns,
        object: left.contains("[obiect]"),
        exit: left.contains("IEȘIRE") || left.contains("IESIRE"),
        chaser: left.contains('{'),
        adj,
    })
}

fn layout_nodes(nodes: &[Node]) -> Vec<(f32, f32)> {
    let n = nodes.len();
    let idx = |id: usize| nodes.iter().position(|x| x.id == id);
    let mut pos: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            (a.cos() + 0.01 * i as f32, a.sin())
        })
        .collect();
    for it in 0..260 {
        let cool = 1.0 - it as f32 / 260.0;
        let mut f = vec![(0.0f32, 0.0f32); n];
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let (dx, dy) = (pos[i].0 - pos[j].0, pos[i].1 - pos[j].1);
                let d2 = (dx * dx + dy * dy).max(0.0004);
                let k = 0.02 / d2;
                f[i].0 += dx * k;
                f[i].1 += dy * k;
            }
            for &a in &nodes[i].adj {
                if let Some(j) = idx(a) {
                    let (dx, dy) = (pos[j].0 - pos[i].0, pos[j].1 - pos[i].1);
                    let d = (dx * dx + dy * dy).sqrt().max(0.001);
                    let k = (d - 0.35) * 0.35;
                    f[i].0 += dx / d * k;
                    f[i].1 += dy / d * k;
                }
            }
        }
        for i in 0..n {
            let m = (f[i].0 * f[i].0 + f[i].1 * f[i].1).sqrt().max(1e-6);
            let step = m.min(0.08) * cool.max(0.05);
            pos[i].0 += f[i].0 / m * step;
            pos[i].1 += f[i].1 / m * step;
        }
    }
    pos
}

fn node_map(cv: &mut Cv, nodes: &[Node]) {
    if nodes.len() < 3 {
        return;
    }
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let w = cv.w - 2.0 * M;
    let h = (w * 0.5).clamp(210.0, 340.0);
    cv.sc.push(Prim::Rect {
        x: M,
        y: cv.y,
        w,
        h,
        r: 14.0,
        fill: Paint::VGrad(p.panel.mix(p.sq_a, 0.5), p.panel.mix(p.sq_b, 0.35)),
        stroke: Some(Stroke {
            color: p.panel_edge,
            w: 1.0,
        }),
        shadow: 4.0,
    });
    let pos = layout_nodes(nodes);
    // rotește pe axa principală (orizontal)
    let nn = pos.len() as f32;
    let (mx, my) = (
        pos.iter().map(|q| q.0).sum::<f32>() / nn,
        pos.iter().map(|q| q.1).sum::<f32>() / nn,
    );
    let (mut sxx, mut syy, mut sxy) = (0.0f32, 0.0f32, 0.0f32);
    for q in &pos {
        sxx += (q.0 - mx).powi(2);
        syy += (q.1 - my).powi(2);
        sxy += (q.0 - mx) * (q.1 - my);
    }
    let th_ = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let (cs, sn) = ((-th_).cos(), (-th_).sin());
    let pos: Vec<(f32, f32)> = pos
        .iter()
        .map(|q| {
            (
                (q.0 - mx) * cs - (q.1 - my) * sn,
                (q.0 - mx) * sn + (q.1 - my) * cs,
            )
        })
        .collect();
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for q in &pos {
        x0 = x0.min(q.0);
        x1 = x1.max(q.0);
        y0 = y0.min(q.1);
        y1 = y1.max(q.1);
    }
    let pad = 34.0;
    let (sw, sh) = ((x1 - x0).max(0.1), (y1 - y0).max(0.1));
    let sc_ = ((w - 2.0 * pad) / sw).min((h - 2.0 * pad) / sh);
    let (ox, oy) = (
        M + w / 2.0 - (x0 + sw / 2.0) * sc_,
        cv.y + h / 2.0 - (y0 + sh / 2.0) * sc_,
    );
    let at = |i: usize| (ox + pos[i].0 * sc_, oy + pos[i].1 * sc_);
    for (i, nd) in nodes.iter().enumerate() {
        for &a in &nd.adj {
            if let Some(j) = nodes.iter().position(|x| x.id == a) {
                if j > i || !nodes[j].adj.contains(&nd.id) {
                    let (a1, b1) = (at(i), at(j));
                    cv.sc.push(Prim::Line {
                        x1: a1.0,
                        y1: a1.1,
                        x2: b1.0,
                        y2: b1.1,
                        w: 5.0,
                        color: p.frame.a(70),
                        dash: false,
                    });
                    cv.sc.push(Prim::Line {
                        x1: a1.0,
                        y1: a1.1,
                        x2: b1.0,
                        y2: b1.1,
                        w: 2.0,
                        color: p.panel.a(230),
                        dash: false,
                    });
                }
            }
        }
    }
    for (i, nd) in nodes.iter().enumerate() {
        let (x, y) = at(i);
        let key = nd.id.to_string();
        let ratio = nd
            .thr
            .map(|(a, b)| if b > 0.0 { a / b } else { 0.0 })
            .unwrap_or(0.0);
        let col = th.good.mix(th.bad, ratio.clamp(0.0, 1.0));
        let st = if cv.cx.pick.iter().any(|q| *q == key) {
            State::Selected
        } else if cv.cx.union.contains(&key) {
            State::Hint
        } else {
            State::Normal
        };
        let r = 15.0;
        let ring = match st {
            State::Hint => (th.hint, 3.0),
            State::Selected => (th.gold, 3.5),
            _ => (Color(0, 0, 0, 90), 1.3),
        };
        cv.sc.push(Prim::Circle {
            x,
            y,
            r,
            fill: Paint::Radial(col.lighten(0.5), col),
            stroke: Some(Stroke {
                color: ring.0,
                w: ring.1,
            }),
            shadow: 3.0,
        });
        cv.sc.text(
            x,
            y,
            &key,
            12.5,
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
        if let Some((a, b)) = nd.thr {
            let n = (b as usize).min(5);
            for k in 0..n {
                let px = x - (n as f32 - 1.0) * 4.0 + k as f32 * 8.0;
                cv.sc.circle_s(
                    px,
                    y + r + 7.0,
                    3.0,
                    Paint::Solid(if (k as f32) < a { th.bad } else { p.panel }),
                    Stroke {
                        color: Color(0, 0, 0, 90),
                        w: 0.8,
                    },
                    0.0,
                );
            }
        }
        if nd.exit {
            glyph(
                &mut cv.sc,
                Glyph::Flag,
                x + r + 3.0,
                y - r + 2.0,
                9.0,
                th.gold,
            );
        }
        if nd.object {
            glyph(
                &mut cv.sc,
                Glyph::Star,
                x - r - 1.0,
                y - r + 3.0,
                7.5,
                th.gold,
            );
        }
        if nd.chaser {
            glyph(&mut cv.sc, Glyph::Monster, x + r, y + r - 2.0, 9.0, th.bad);
        }
        for (k, pw) in nd.pawns.iter().enumerate() {
            let idx: usize = pw
                .trim_start_matches('J')
                .parse::<usize>()
                .unwrap_or(1)
                .saturating_sub(1);
            cv.sc.push(Prim::Token {
                x: x - 6.0 + k as f32 * 12.0,
                y: y - r - 8.0,
                r: 8.0,
                shape: TokenShape::Meeple,
                color: pcol(th, idx),
                glyph: String::new(),
                state: State::Normal,
            });
        }
        if cv.cx.union.contains(&key) {
            cv.claimed.insert(key.clone());
            cv.sc.hit(
                Shape::Circle(x, y, 22.0),
                key,
                None,
                format!("nod {}", nd.id),
            );
        }
    }
    cv.y += h + 10.0;
}

// ───────────────────────── punctul de intrare ─────────────────────────

/// Desenează widgeturile familiei și întoarce textul rămas pentru motorul generic.
pub fn pre(cv: &mut Cv, fam: &str, render: &str) -> String {
    let lines: Vec<&str> = render.lines().collect();
    let mut consumed = vec![false; lines.len()];
    let first = lines.iter().position(|l| !l.trim().is_empty()).unwrap_or(0);
    // 1) antet: piste
    let mut tr: Vec<Track> = Vec::new();
    for l in lines.iter().skip(first).take(1) {
        tr.extend(tracks_of(l));
    }
    // linii scurte cu fracții și etichetă de pistă (nu liste, nu mutări)
    for (i, l) in lines.iter().enumerate().skip(first + 1).take(5) {
        let t = l.trim();
        if t.len() < 70
            && !t.starts_with("La mutare")
            && seat_id(t).is_none()
            && parse_lane(l).is_none()
            && parse_ent(l).is_none()
            && parse_node(l).is_none()
        {
            let k = tracks_of(t);
            if !k.is_empty()
                && k.iter()
                    .all(|x| is_danger_label(&x.label) || is_round_label(&x.label) || x.max <= 12.0)
            {
                tr.extend(k);
                consumed[i] = true;
            }
        }
    }
    let mut nodes: Vec<Node> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if let Some(nd) = parse_node(l) {
            nodes.push(nd);
            consumed[i] = true;
        }
    }
    if nodes.len() < 3 {
        for (i, l) in lines.iter().enumerate() {
            if parse_node(l).is_some() {
                consumed[i] = false;
            }
        }
        nodes.clear();
    }
    // 2) fișe de erou
    let mut ents: Vec<Ent> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if let Some(e) = parse_ent(l) {
            ents.push(e);
            consumed[i] = true;
        }
    }
    if ents.len() < 2 {
        for (i, l) in lines.iter().enumerate() {
            if parse_ent(l).is_some() {
                consumed[i] = false;
            }
        }
        ents.clear();
    }
    // 3) curse / piste de pioni
    let mut lanes: Vec<Lane> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if consumed[i] {
            continue;
        }
        if let Some(x) = parse_lane(l) {
            lanes.push(x);
            consumed[i] = true;
        }
    }
    if lanes.len() < 2 {
        for (i, l) in lines.iter().enumerate() {
            if parse_lane(l).is_some() {
                consumed[i] = false;
            }
        }
        lanes.clear();
    }
    let finish_hint = lines.iter().find_map(|l| {
        let n = strip_dia(l);
        let i = n.find("sosire la ")?;
        n[i + 10..]
            .split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse::<f32>()
            .ok()
    });
    // 4) locuri / jucători
    let mut seats: Vec<Seat> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if consumed[i] || i == first {
            continue;
        }
        if let Some(s) = parse_seat(l) {
            seats.push(s);
            consumed[i] = true;
        }
    }
    // 5) rol secret
    let mut role: Option<String> = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if let Some(r) = t.strip_prefix("Rolul tău:") {
            let r = r.trim().trim_end_matches('.').trim();
            let r = match r.find('(') {
                Some(k) => r[..k].trim(),
                None => r,
            };
            if !r.is_empty() && role.is_none() {
                role = Some(r.to_string());
            }
            consumed[i] = true;
        }
    }
    // scoruri
    let mut scores: Vec<(usize, String)> = Vec::new();
    for l in lines.iter().take(4) {
        let s = scores_of(l);
        if s.len() >= 2 {
            scores = s;
            break;
        }
    }
    let mover = mover_of(render);

    // ── desen
    if fam == "party" {
        let n = seats_count(render);
        let mut robots: Vec<String> = Vec::new();
        for s in render.split("Robot ").skip(1) {
            if let Some(nm) = s.split(|c: char| !c.is_alphanumeric()).next() {
                if !nm.is_empty() && !robots.iter().any(|r| r == nm) && robots.len() < 6 {
                    robots.push(nm.to_string());
                }
            }
        }
        round_table(cv, n, &scores, mover, &robots);
    }
    track_panel(cv, fam, &tr);
    node_map(cv, &nodes);
    if let Some(r) = &role {
        role_card(cv, r);
    }
    if !ents.is_empty() {
        hero_cards(cv, &ents);
    }
    if !lanes.is_empty() {
        race_lanes(cv, &lanes, finish_hint, fam);
    }
    if !seats.is_empty() {
        seat_cards(cv, &seats, mover);
    } else if fam != "party" && scores.len() >= 2 {
        let ss: Vec<Seat> = scores
            .iter()
            .map(|(k, v)| Seat {
                id: format!("J{}", k + 1),
                idx: *k,
                name: String::new(),
                stats: vec![("scor".into(), v.clone())],
            })
            .collect();
        seat_cards(cv, &ss, mover);
    }
    // text rămas; din prima linie scoatem fracțiile deja desenate ca piste
    let mut out: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if consumed[i] {
            continue;
        }
        let mut l = l.to_string();
        if i == first && !tr.is_empty() {
            for t in &tr {
                for pat in [
                    format!("{} {}/{}", t.label, t.v as i64, t.max as i64),
                    format!("{}/{}", t.v as i64, t.max as i64),
                ] {
                    if l.contains(&pat) {
                        l = l.replacen(&pat, "", 1);
                        break;
                    }
                }
            }
            l = l
                .replace(" |  ", " | ")
                .replace(", ,", ",")
                .replace(" — ,", " —")
                .replace(" ,", ",");
        }
        if i == first && scores.len() >= 2 {
            let low = l.to_lowercase();
            let cut = ["puncte:", "puncte ", "scor:", "scor "]
                .iter()
                .filter_map(|k| low.find(k))
                .min();
            if let Some(c) = cut {
                let c = (0..=c).rev().find(|k| l.is_char_boundary(*k)).unwrap_or(0);
                let tail = &l[c..];
                let end = tail
                    .find(" | ")
                    .or_else(|| tail.find(" — "))
                    .map(|e| e + c)
                    .unwrap_or(l.len());
                l = format!("{}{}", &l[..c], &l[end..]);
            }
        }
        if i == first {
            let t = l
                .trim_end_matches(|c: char| {
                    c == ' ' || c == ',' || c == '|' || c == ';' || c == '—'
                })
                .trim_start_matches(|c: char| {
                    c == ' ' || c == '.' || c == ',' || c == '|' || c == ';'
                })
                .to_string();
            l = t;
        }
        out.push(l);
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entities_and_nodes() {
        let e =
            parse_ent("  erou 0: Pavăzarul (PV 13, luptă 3, furiș 1, vorbă 1, obiect «Buzdugan»)")
                .unwrap();
        assert_eq!(e.n, "0");
        assert!(e.stats.iter().any(|(k, v)| k == "PV" && v == "13"));
        let e = parse_ent("  1. Paladin al Cununii — PV 16, Luptă 4/6, Iscusință 2/6, daune 3, special „Lovitura” (dublă)").unwrap();
        assert_eq!(e.n, "1");
        let n = parse_node("  nod  5 amenințare 0/2 <J1> [obiect] IEȘIRE -> [1, 4, 6]").unwrap();
        assert_eq!(
            (n.id, n.adj.len(), n.pawns.len(), n.object, n.exit),
            (5, 3, 1, true, true)
        );
        assert!(parse_node("nod fără număr").is_none());
    }

    #[test]
    fn parses_lanes_seats_scores() {
        let l = parse_lane("2. galbenă (liberă): 7").unwrap();
        assert_eq!((l.n.as_str(), l.pos as i32), ("2", 7));
        let s = parse_seat("J1 Paznicul de Far — viață 12/12 la b2").unwrap();
        assert_eq!(s.idx, 0);
        assert_eq!(frac(&s.stats[0].1), Some((12.0, 12.0)));
        assert_eq!(scores_of("Runda 1. Scor: J1 3 – 4 J2").len(), 2);
        assert_eq!(scores_of("x — puncte: J1 5, J2 7")[1].1, "7");
    }

    #[test]
    fn glyphs_and_decor_are_finite() {
        let th = Theme::light();
        for f in ["rpg", "coop", "party", "kids", "family"] {
            for p in decor(f, 360.0, 500.0, &th) {
                if let Prim::Circle { x, y, r, .. } = p {
                    assert!(x.is_finite() && y.is_finite() && r > 0.0);
                }
            }
        }
    }
}
