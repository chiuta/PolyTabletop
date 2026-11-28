//! Elemente grafice comune familiilor tcg / miniaturi / strategie: pictograme desenate din
//! primitive (siluete originale), motive de „artă” pentru cărți și mici utilitare de text.
use crate::layout::tw;
use crate::scene::*;
use std::f32::consts::PI;

/// Hash stabil pentru a alege motive / culori din nume.
pub fn hash(s: &str) -> usize {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h as usize
}

/// Taie textul cu „…” ca să încapă în `maxw`.
pub fn fit(s: &str, size: f32, maxw: f32) -> String {
    if tw(s, size) <= maxw {
        return s.to_string();
    }
    let maxc = ((maxw / (size * 0.56)) as usize).max(2);
    let mut o: String = s.chars().take(maxc - 1).collect();
    o.push('…');
    o
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Heart,
    Drop,
    Coin,
    Star,
    Deck,
    Grave,
    Hand,
    Sword,
    Shield,
    Crown,
    Wood,
    Stone,
    Wheat,
    Gem,
    Flag,
    Clock,
    Bolt,
    Boot,
    Scroll,
    Ship,
    Flame,
    Leaf,
    Book,
    Dot,
}

/// Pictograma potrivită unei etichete de statistică (română / engleză).
pub fn icon_for_key(key: &str) -> Icon {
    let k = key.to_lowercase();
    let has = |a: &[&str]| a.iter().any(|x| k.contains(x));
    if has(&[
        "viață",
        "viata",
        "pv",
        "sănătate",
        "scuturi",
        "premii",
        "pază",
        "paza",
    ]) {
        Icon::Heart
    } else if has(&[
        "energie", "mană", "mana", "ecou", "sudoare", "cerneal", "sigil", "pitch", "putere",
        "memorie",
    ]) {
        Icon::Drop
    } else if has(&[
        "monede", "monez", "bani", "ban ", "aur", "argint", "florin", "ducat", "taler", "bănuț",
    ]) {
        Icon::Coin
    } else if has(&[
        "faim", "glorie", "prestigi", "victor", "puncte", "pv ", "scor", "onoare", "renume", "vp",
    ]) {
        Icon::Star
    } else if has(&["pachet", "teanc"]) {
        Icon::Deck
    } else if has(&["cimitir", "aruncate", "discard", "pierderi"]) {
        Icon::Grave
    } else if has(&["mână", "mana ", "mâna", "carti", "cărți"]) {
        Icon::Hand
    } else if has(&["lemn", "pădure", "padure", "buștean", "busten", "cherestea"]) {
        Icon::Wood
    } else if has(&[
        "piatr",
        "stânc",
        "stanc",
        "minereu",
        "fier",
        "oțel",
        "otel",
        "cărbune",
        "carbune",
        "cariera",
        "cărămid",
        "caramid",
    ]) {
        Icon::Stone
    } else if has(&[
        "grâu", "grau", "hrană", "hrana", "mâncare", "mancare", "recolt", "cereal", "pâine",
        "paine", "lan ", "vită", "lapte", "oi ",
    ]) {
        Icon::Wheat
    } else if has(&[
        "cristal",
        "gem",
        "safir",
        "rubin",
        "perl",
        "bijut",
        "esen",
        "mirodenii",
        "mătase",
        "matase",
    ]) {
        Icon::Gem
    } else if has(&["tur", "rund", "timp", "zi ", "epoc", "anotimp", "ceas"]) {
        Icon::Clock
    } else if has(&["acțiun", "actiun", "mutări", "mutari", "activ"]) {
        Icon::Bolt
    } else if has(&["navă", "nave", "flot", "corab", "port"]) {
        Icon::Ship
    } else if has(&["foc", "flăc", "flac", "căldur", "caldur", "forj"]) {
        Icon::Flame
    } else if has(&["frunz", "natur", "plant", "verd", "livad"]) {
        Icon::Leaf
    } else if has(&["carte", "tehnolog", "știin", "stiin", "cunoa", "cultur"]) {
        Icon::Book
    } else if has(&[
        "steag", "teritor", "regiun", "zone", "zonă", "provinc", "orașe", "orase", "colonii",
    ]) {
        Icon::Flag
    } else if has(&["armat", "trupe", "legiun", "soldat", "oști", "osti"]) {
        Icon::Sword
    } else {
        Icon::Dot
    }
}

fn poly(sc: &mut Scene, pts: Vec<(f32, f32)>, fill: Color, stroke: Option<Color>) {
    sc.push(Prim::Poly {
        pts,
        fill: Paint::Solid(fill),
        stroke: stroke.map(|c| Stroke { color: c, w: 1.0 }),
        shadow: 0.0,
    });
}

/// Desenează o pictogramă centrată în `(x, y)` cu raza/„jumătate de latură” `s`.
pub fn icon(sc: &mut Scene, ic: Icon, x: f32, y: f32, s: f32, c: Color) {
    let edge = c.darken(0.35);
    let hi = c.lighten(0.45);
    match ic {
        Icon::Heart => {
            sc.push(Prim::Circle {
                x: x - s * 0.34,
                y: y - s * 0.18,
                r: s * 0.46,
                fill: Paint::Radial(hi, c),
                stroke: None,
                shadow: 0.0,
            });
            sc.push(Prim::Circle {
                x: x + s * 0.34,
                y: y - s * 0.18,
                r: s * 0.46,
                fill: Paint::Radial(hi, c),
                stroke: None,
                shadow: 0.0,
            });
            poly(
                sc,
                vec![
                    (x - s * 0.78, y - s * 0.0),
                    (x + s * 0.78, y - s * 0.0),
                    (x, y + s * 0.88),
                ],
                c,
                None,
            );
            sc.circle(
                x - s * 0.42,
                y - s * 0.34,
                s * 0.14,
                Paint::Solid(Color(255, 255, 255, 110)),
            );
        }
        Icon::Drop => {
            poly(
                sc,
                vec![
                    (x, y - s * 0.95),
                    (x + s * 0.62, y + s * 0.1),
                    (x, y + s * 0.2),
                    (x - s * 0.62, y + s * 0.1),
                ],
                c,
                Some(edge),
            );
            sc.push(Prim::Circle {
                x,
                y: y + s * 0.2,
                r: s * 0.62,
                fill: Paint::Radial(hi, c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            sc.circle(
                x - s * 0.2,
                y + s * 0.02,
                s * 0.14,
                Paint::Solid(Color(255, 255, 255, 140)),
            );
        }
        Icon::Coin => {
            sc.push(Prim::Circle {
                x,
                y,
                r: s * 0.88,
                fill: Paint::Radial(hi, c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.2,
                }),
                shadow: 0.0,
            });
            sc.push(Prim::Circle {
                x,
                y,
                r: s * 0.58,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: edge.a(170),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            sc.line(x, y - s * 0.3, x, y + s * 0.3, 1.4, edge.a(190));
        }
        Icon::Star => {
            let pts: Vec<(f32, f32)> = (0..10)
                .map(|k| {
                    let a = -PI / 2.0 + k as f32 * PI / 5.0;
                    let r = if k % 2 == 0 { s * 0.98 } else { s * 0.42 };
                    (x + a.cos() * r, y + a.sin() * r)
                })
                .collect();
            sc.push(Prim::Poly {
                pts,
                fill: Paint::VGrad(hi, c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
        }
        Icon::Deck => {
            for k in 0..3 {
                let o = k as f32 * s * 0.16;
                sc.push(Prim::Rect {
                    x: x - s * 0.55 + o,
                    y: y - s * 0.8 - o + s * 0.3,
                    w: s * 1.1,
                    h: s * 1.4,
                    r: s * 0.14,
                    fill: Paint::VGrad(c.lighten(0.15), c.darken(0.1)),
                    stroke: Some(Stroke {
                        color: edge,
                        w: 1.0,
                    }),
                    shadow: 0.0,
                });
            }
        }
        Icon::Grave => {
            sc.push(Prim::Rect {
                x: x - s * 0.55,
                y: y - s * 0.2,
                w: s * 1.1,
                h: s * 1.05,
                r: s * 0.1,
                fill: Paint::VGrad(c.lighten(0.2), c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            sc.push(Prim::Circle {
                x,
                y: y - s * 0.2,
                r: s * 0.55,
                fill: Paint::VGrad(c.lighten(0.2), c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            sc.line(x, y - s * 0.55, x, y + s * 0.3, 1.6, edge);
            sc.line(
                x - s * 0.28,
                y - s * 0.2,
                x + s * 0.28,
                y - s * 0.2,
                1.6,
                edge,
            );
        }
        Icon::Hand => {
            for k in 0..3 {
                let o = (k as f32 - 1.0) * s * 0.42;
                poly(
                    sc,
                    vec![
                        (x + o - s * 0.34, y - s * 0.7 + o.abs() * 0.5),
                        (x + o + s * 0.34, y - s * 0.7 + o.abs() * 0.5),
                        (x + o + s * 0.34, y + s * 0.7 + o.abs() * 0.5),
                        (x + o - s * 0.34, y + s * 0.7 + o.abs() * 0.5),
                    ],
                    c.lighten(0.1 * k as f32),
                    Some(edge),
                );
            }
        }
        Icon::Sword => {
            poly(
                sc,
                vec![
                    (x, y - s),
                    (x + s * 0.2, y + s * 0.25),
                    (x - s * 0.2, y + s * 0.25),
                ],
                c.lighten(0.5),
                Some(edge),
            );
            sc.line(
                x - s * 0.5,
                y + s * 0.3,
                x + s * 0.5,
                y + s * 0.3,
                2.4,
                edge,
            );
            sc.line(x, y + s * 0.3, x, y + s * 0.85, 2.4, edge);
        }
        Icon::Shield => {
            poly(
                sc,
                vec![
                    (x - s * 0.8, y - s * 0.7),
                    (x + s * 0.8, y - s * 0.7),
                    (x + s * 0.8, y + s * 0.1),
                    (x, y + s * 0.95),
                    (x - s * 0.8, y + s * 0.1),
                ],
                c,
                Some(edge),
            );
            sc.line(x, y - s * 0.6, x, y + s * 0.7, 1.4, hi);
        }
        Icon::Crown => {
            poly(
                sc,
                vec![
                    (x - s * 0.85, y + s * 0.6),
                    (x - s * 0.85, y - s * 0.5),
                    (x - s * 0.4, y + s * 0.05),
                    (x, y - s * 0.7),
                    (x + s * 0.4, y + s * 0.05),
                    (x + s * 0.85, y - s * 0.5),
                    (x + s * 0.85, y + s * 0.6),
                ],
                c,
                Some(edge),
            );
            sc.line(
                x - s * 0.8,
                y + s * 0.38,
                x + s * 0.8,
                y + s * 0.38,
                1.2,
                edge.a(160),
            );
        }
        Icon::Wood => {
            sc.push(Prim::Rect {
                x: x - s * 0.9,
                y: y - s * 0.5,
                w: s * 1.8,
                h: s * 0.5,
                r: s * 0.25,
                fill: Paint::VGrad(c.lighten(0.2), c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            sc.push(Prim::Rect {
                x: x - s * 0.9,
                y: y + s * 0.05,
                w: s * 1.8,
                h: s * 0.5,
                r: s * 0.25,
                fill: Paint::VGrad(c.lighten(0.1), c.darken(0.1)),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            sc.circle_s(
                x + s * 0.6,
                y - s * 0.25,
                s * 0.14,
                Paint::None,
                Stroke {
                    color: edge,
                    w: 1.0,
                },
                0.0,
            );
            sc.circle_s(
                x + s * 0.6,
                y + s * 0.3,
                s * 0.14,
                Paint::None,
                Stroke {
                    color: edge,
                    w: 1.0,
                },
                0.0,
            );
        }
        Icon::Stone => {
            poly(
                sc,
                vec![
                    (x - s * 0.9, y + s * 0.6),
                    (x - s * 0.55, y - s * 0.35),
                    (x - s * 0.05, y - s * 0.8),
                    (x + s * 0.6, y - s * 0.3),
                    (x + s * 0.9, y + s * 0.6),
                ],
                c,
                Some(edge),
            );
            poly(
                sc,
                vec![
                    (x - s * 0.05, y - s * 0.8),
                    (x + s * 0.6, y - s * 0.3),
                    (x + s * 0.9, y + s * 0.6),
                    (x + s * 0.1, y + s * 0.6),
                ],
                c.darken(0.15),
                None,
            );
        }
        Icon::Wheat => {
            sc.line(x, y + s * 0.9, x, y - s * 0.7, 1.6, edge);
            for k in 0..3 {
                let yy = y - s * 0.55 + k as f32 * s * 0.42;
                poly(
                    sc,
                    vec![
                        (x, yy),
                        (x - s * 0.5, yy - s * 0.3),
                        (x - s * 0.15, yy + s * 0.12),
                    ],
                    c,
                    Some(edge),
                );
                poly(
                    sc,
                    vec![
                        (x, yy),
                        (x + s * 0.5, yy - s * 0.3),
                        (x + s * 0.15, yy + s * 0.12),
                    ],
                    c,
                    Some(edge),
                );
            }
        }
        Icon::Gem => {
            poly(
                sc,
                vec![
                    (x - s * 0.8, y - s * 0.2),
                    (x - s * 0.4, y - s * 0.8),
                    (x + s * 0.4, y - s * 0.8),
                    (x + s * 0.8, y - s * 0.2),
                    (x, y + s * 0.9),
                ],
                c,
                Some(edge),
            );
            poly(
                sc,
                vec![
                    (x - s * 0.4, y - s * 0.8),
                    (x + s * 0.4, y - s * 0.8),
                    (x + s * 0.2, y - s * 0.2),
                    (x - s * 0.2, y - s * 0.2),
                ],
                hi,
                None,
            );
            sc.line(
                x - s * 0.8,
                y - s * 0.2,
                x + s * 0.8,
                y - s * 0.2,
                1.0,
                edge.a(160),
            );
        }
        Icon::Flag => {
            sc.line(
                x - s * 0.6,
                y - s * 0.9,
                x - s * 0.6,
                y + s * 0.9,
                1.8,
                edge,
            );
            poly(
                sc,
                vec![
                    (x - s * 0.6, y - s * 0.85),
                    (x + s * 0.85, y - s * 0.45),
                    (x - s * 0.6, y + s * 0.05),
                ],
                c,
                Some(edge),
            );
        }
        Icon::Clock => {
            sc.push(Prim::Circle {
                x,
                y,
                r: s * 0.9,
                fill: Paint::Radial(hi, c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.2,
                }),
                shadow: 0.0,
            });
            sc.line(x, y, x, y - s * 0.6, 1.6, edge);
            sc.line(x, y, x + s * 0.4, y + s * 0.2, 1.6, edge);
        }
        Icon::Bolt => {
            poly(
                sc,
                vec![
                    (x + s * 0.2, y - s),
                    (x - s * 0.6, y + s * 0.15),
                    (x - s * 0.05, y + s * 0.15),
                    (x - s * 0.25, y + s),
                    (x + s * 0.65, y - s * 0.2),
                    (x + s * 0.05, y - s * 0.2),
                ],
                c,
                Some(edge),
            );
        }
        Icon::Boot => {
            poly(
                sc,
                vec![
                    (x - s * 0.5, y - s * 0.8),
                    (x + s * 0.1, y - s * 0.8),
                    (x + s * 0.1, y + s * 0.1),
                    (x + s * 0.85, y + s * 0.4),
                    (x + s * 0.85, y + s * 0.8),
                    (x - s * 0.5, y + s * 0.8),
                ],
                c,
                Some(edge),
            );
        }
        Icon::Scroll => {
            sc.push(Prim::Rect {
                x: x - s * 0.7,
                y: y - s * 0.8,
                w: s * 1.4,
                h: s * 1.6,
                r: s * 0.2,
                fill: Paint::VGrad(c.lighten(0.3), c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            for k in 0..3 {
                sc.line(
                    x - s * 0.4,
                    y - s * 0.4 + k as f32 * s * 0.4,
                    x + s * 0.4,
                    y - s * 0.4 + k as f32 * s * 0.4,
                    1.0,
                    edge.a(170),
                );
            }
        }
        Icon::Ship => {
            poly(
                sc,
                vec![
                    (x - s * 0.9, y + s * 0.15),
                    (x + s * 0.9, y + s * 0.15),
                    (x + s * 0.55, y + s * 0.75),
                    (x - s * 0.55, y + s * 0.75),
                ],
                c,
                Some(edge),
            );
            sc.line(x, y + s * 0.15, x, y - s * 0.85, 1.6, edge);
            poly(
                sc,
                vec![
                    (x + s * 0.08, y - s * 0.8),
                    (x + s * 0.75, y - s * 0.05),
                    (x + s * 0.08, y - s * 0.05),
                ],
                hi,
                Some(edge),
            );
        }
        Icon::Flame => {
            poly(
                sc,
                vec![
                    (x, y - s),
                    (x + s * 0.35, y - s * 0.4),
                    (x + s * 0.7, y + s * 0.1),
                    (x + s * 0.4, y + s * 0.8),
                    (x, y + s * 0.9),
                    (x - s * 0.4, y + s * 0.8),
                    (x - s * 0.7, y + s * 0.1),
                    (x - s * 0.25, y - s * 0.25),
                ],
                c,
                Some(edge),
            );
            poly(
                sc,
                vec![
                    (x, y - s * 0.1),
                    (x + s * 0.28, y + s * 0.35),
                    (x, y + s * 0.8),
                    (x - s * 0.28, y + s * 0.35),
                ],
                hi,
                None,
            );
        }
        Icon::Leaf => {
            poly(
                sc,
                vec![
                    (x - s * 0.8, y + s * 0.7),
                    (x - s * 0.55, y - s * 0.3),
                    (x, y - s * 0.85),
                    (x + s * 0.7, y - s * 0.7),
                    (x + s * 0.5, y + s * 0.1),
                    (x - s * 0.1, y + s * 0.65),
                ],
                c,
                Some(edge),
            );
            sc.line(
                x - s * 0.7,
                y + s * 0.7,
                x + s * 0.4,
                y - s * 0.5,
                1.2,
                edge.a(190),
            );
        }
        Icon::Book => {
            sc.push(Prim::Rect {
                x: x - s * 0.85,
                y: y - s * 0.7,
                w: s * 0.85,
                h: s * 1.4,
                r: s * 0.1,
                fill: Paint::VGrad(c.lighten(0.2), c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            sc.push(Prim::Rect {
                x,
                y: y - s * 0.7,
                w: s * 0.85,
                h: s * 1.4,
                r: s * 0.1,
                fill: Paint::VGrad(c.lighten(0.1), c.darken(0.1)),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
        }
        Icon::Dot => {
            sc.push(Prim::Circle {
                x,
                y,
                r: s * 0.6,
                fill: Paint::Radial(hi, c),
                stroke: Some(Stroke {
                    color: edge,
                    w: 1.0,
                }),
                shadow: 0.0,
            });
        }
    }
}

/// Pastilă mică: pictogramă + text (valoare). Întoarce lățimea.
pub fn pill_w(text: &str, size: f32) -> f32 {
    tw(text, size) + size * 1.9 + 12.0
}

pub fn pill(
    sc: &mut Scene,
    x: f32,
    y: f32,
    h: f32,
    ic: Icon,
    text: &str,
    col: Color,
    ink: Color,
    bg: Color,
) -> f32 {
    let size = (h * 0.52).max(10.0);
    let w = pill_w(text, size);
    sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r: h / 2.0,
        fill: Paint::VGrad(bg.mix(col, 0.1), bg.mix(col, 0.24)),
        stroke: Some(Stroke {
            color: col.a(150),
            w: 1.0,
        }),
        shadow: 0.0,
    });
    icon(sc, ic, x + h * 0.5, y + h * 0.5, h * 0.3, col);
    sc.text(
        x + h * 0.95,
        y + h / 2.0,
        text,
        size,
        ink,
        Align::Left,
        true,
    );
    w
}

/// Contur luminos după starea obiectului.
pub fn ring(sc: &mut Scene, th: &Theme, x: f32, y: f32, w: f32, h: f32, r: f32, st: State) {
    let (col, sw) = match st {
        State::Hint => (th.hint, 2.5),
        State::Selected => (th.last, 3.2),
        State::Last => (th.gold, 2.4),
        _ => return,
    };
    if st == State::Hint || st == State::Selected {
        sc.push(Prim::Rect {
            x: x - 3.0,
            y: y - 3.0,
            w: w + 6.0,
            h: h + 6.0,
            r: r + 3.0,
            fill: Paint::Solid(col.a(46)),
            stroke: None,
            shadow: 0.0,
        });
    }
    sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r,
        fill: Paint::None,
        stroke: Some(Stroke { color: col, w: sw }),
        shadow: 0.0,
    });
}

/// Motiv abstract (siluetă originală) pentru „arta” unei cărți / jeton, ales după `seed`.
pub fn motif(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, seed: usize, c: Color, dark: bool) {
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let s = w.min(h) * 0.5;
    let sky_top = c.mix(
        if dark {
            Color::hex(0x10141c)
        } else {
            Color::hex(0xfff6dc)
        },
        0.55,
    );
    let sky_bot = c.mix(
        if dark {
            Color::hex(0x1c2230)
        } else {
            Color::hex(0xe6d6b0)
        },
        0.35,
    );
    sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r: 5.0,
        fill: Paint::VGrad(sky_top, sky_bot),
        stroke: Some(Stroke {
            color: c.darken(0.3).a(160),
            w: 1.0,
        }),
        shadow: 0.0,
    });
    let fg = c.darken(0.12);
    let fg2 = c.darken(0.38);
    match seed % 9 {
        0 => {
            // soare și dealuri
            sc.circle(
                cx,
                cy - s * 0.15,
                s * 0.5,
                Paint::Radial(Color::hex(0xfff0b0), Color::hex(0xe8a73a)),
            );
            for k in 0..8 {
                let a = k as f32 * PI / 4.0;
                sc.line(
                    cx + a.cos() * s * 0.6,
                    cy - s * 0.15 + a.sin() * s * 0.6,
                    cx + a.cos() * s * 0.82,
                    cy - s * 0.15 + a.sin() * s * 0.82,
                    1.4,
                    Color::hex(0xe8a73a),
                );
            }
            poly(
                sc,
                vec![
                    (x, y + h),
                    (x, cy + s * 0.3),
                    (cx - s * 0.2, cy + s * 0.05),
                    (cx + s * 0.4, cy + s * 0.4),
                    (x + w, cy + s * 0.15),
                    (x + w, y + h),
                ],
                fg,
                None,
            );
        }
        1 => {
            // munți
            poly(
                sc,
                vec![
                    (x, y + h),
                    (x + w * 0.3, cy - s * 0.6),
                    (x + w * 0.55, y + h),
                ],
                fg2,
                None,
            );
            poly(
                sc,
                vec![
                    (x + w * 0.3, y + h),
                    (x + w * 0.65, cy - s * 0.85),
                    (x + w, y + h),
                ],
                fg,
                None,
            );
            poly(
                sc,
                vec![
                    (x + w * 0.65, cy - s * 0.85),
                    (x + w * 0.58, cy - s * 0.5),
                    (x + w * 0.65, cy - s * 0.42),
                    (x + w * 0.73, cy - s * 0.5),
                ],
                Color(255, 255, 255, 220),
                None,
            );
        }
        2 => {
            // lună și stele
            sc.circle(
                cx - s * 0.1,
                cy,
                s * 0.55,
                Paint::Radial(Color::hex(0xfffbe6), Color::hex(0xcdd3e2)),
            );
            sc.circle(cx + s * 0.18, cy - s * 0.12, s * 0.5, Paint::Solid(sky_top));
            for k in 0..4 {
                let (px, py) = (
                    x + w * (0.15 + 0.22 * k as f32),
                    y + h * (0.2 + 0.18 * ((k * 3) % 4) as f32 / 3.0),
                );
                sc.circle(px, py, 1.6, Paint::Solid(Color::hex(0xfff3c4)));
            }
        }
        3 => {
            // flacără
            poly(
                sc,
                vec![
                    (cx, cy - s * 0.85),
                    (cx + s * 0.3, cy - s * 0.3),
                    (cx + s * 0.6, cy + s * 0.1),
                    (cx + s * 0.35, cy + s * 0.75),
                    (cx, cy + s * 0.85),
                    (cx - s * 0.35, cy + s * 0.75),
                    (cx - s * 0.6, cy + s * 0.1),
                    (cx - s * 0.2, cy - s * 0.25),
                ],
                Color::hex(0xd9532a),
                None,
            );
            poly(
                sc,
                vec![
                    (cx, cy - s * 0.1),
                    (cx + s * 0.25, cy + s * 0.35),
                    (cx, cy + s * 0.7),
                    (cx - s * 0.25, cy + s * 0.35),
                ],
                Color::hex(0xf5c04a),
                None,
            );
        }
        4 => {
            // cristal
            poly(
                sc,
                vec![
                    (cx, cy - s * 0.85),
                    (cx + s * 0.5, cy - s * 0.1),
                    (cx, cy + s * 0.85),
                    (cx - s * 0.5, cy - s * 0.1),
                ],
                fg,
                Some(fg2),
            );
            poly(
                sc,
                vec![
                    (cx, cy - s * 0.85),
                    (cx + s * 0.5, cy - s * 0.1),
                    (cx, cy - s * 0.1),
                ],
                c.lighten(0.5),
                None,
            );
            poly(
                sc,
                vec![
                    (cx - s * 0.5, cy - s * 0.1),
                    (cx, cy - s * 0.1),
                    (cx, cy + s * 0.85),
                ],
                fg2.a(150),
                None,
            );
        }
        5 => {
            // val
            for k in 0..3 {
                let yy = y + h * (0.45 + 0.17 * k as f32);
                let mut pts = vec![(x, y + h)];
                for i in 0..=10 {
                    let t = i as f32 / 10.0;
                    pts.push((x + w * t, yy + (t * 14.0 + k as f32).sin() * h * 0.06));
                }
                pts.push((x + w, y + h));
                poly(sc, pts, c.darken(0.08 + 0.12 * k as f32), None);
            }
        }
        6 => {
            // pădure
            for k in 0..4 {
                let tx = x + w * (0.15 + 0.23 * k as f32);
                let th_ = h * (0.45 + 0.12 * ((k * 5) % 3) as f32);
                poly(
                    sc,
                    vec![
                        (tx - w * 0.14, y + h),
                        (tx, y + h - th_),
                        (tx + w * 0.14, y + h),
                    ],
                    if k % 2 == 0 { fg } else { fg2 },
                    None,
                );
            }
        }
        7 => {
            // ochi
            poly(
                sc,
                vec![
                    (cx - s * 0.85, cy),
                    (cx, cy - s * 0.5),
                    (cx + s * 0.85, cy),
                    (cx, cy + s * 0.5),
                ],
                Color::hex(0xfaf3df),
                Some(fg2),
            );
            sc.circle(cx, cy, s * 0.3, Paint::Radial(c.lighten(0.3), fg2));
            sc.circle(
                cx - s * 0.08,
                cy - s * 0.08,
                s * 0.08,
                Paint::Solid(Color(255, 255, 255, 220)),
            );
        }
        _ => {
            // spirală de stele / rune
            sc.circle_s(
                cx,
                cy,
                s * 0.62,
                Paint::None,
                Stroke { color: fg2, w: 1.6 },
                0.0,
            );
            let pts: Vec<(f32, f32)> = (0..10)
                .map(|k| {
                    let a = -PI / 2.0 + k as f32 * PI / 5.0;
                    let r = if k % 2 == 0 { s * 0.6 } else { s * 0.26 };
                    (cx + a.cos() * r, cy + a.sin() * r)
                })
                .collect();
            sc.push(Prim::Poly {
                pts,
                fill: Paint::Solid(Color::hex(0xe8b43a)),
                stroke: Some(Stroke { color: fg2, w: 1.0 }),
                shadow: 0.0,
            });
        }
    }
}

/// Insignă cu număr (atac / viață / cost): disc, sau capsulă dacă numărul e lung.
pub fn badge(sc: &mut Scene, x: f32, y: f32, r: f32, col: Color, text: &str, ic: Option<Icon>) {
    let _ = ic;
    let n = text.chars().count();
    if n <= 2 {
        sc.push(Prim::Circle {
            x,
            y,
            r,
            fill: Paint::Radial(col.lighten(0.4), col),
            stroke: Some(Stroke {
                color: col.darken(0.4),
                w: 1.4,
            }),
            shadow: 2.0,
        });
        sc.text(
            x,
            y + 0.5,
            text,
            (r * 1.15).clamp(9.0, 17.0),
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
    } else {
        let size = (r * 0.95).clamp(8.0, 14.0);
        let w = n as f32 * size * 0.62 + 8.0;
        sc.push(Prim::Rect {
            x: x - w / 2.0,
            y: y - r,
            w,
            h: r * 2.0,
            r,
            fill: Paint::VGrad(col.lighten(0.35), col),
            stroke: Some(Stroke {
                color: col.darken(0.4),
                w: 1.4,
            }),
            shadow: 2.0,
        });
        sc.text(
            x,
            y + 0.5,
            text,
            size,
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
    }
}
