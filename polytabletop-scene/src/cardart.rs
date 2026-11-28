//! Artă originală de cărți compusă din primitive (poligoane, cercuri, linii, text): fețe franceze,
//! italiene, spaniole și de tarot, spatele cărților (patru modele) și simboluri de culoare.
//! Totul se desenează identic în ambele backenduri, fără să adauge primitive noi.
use crate::cards::{Card, Deck, Rank, Suit};
use crate::scene::*;

pub const RED: Color = Color::hex(0xbd2f26);
pub const INK: Color = Color::hex(0x1f2430);
pub const GOLD: Color = Color::hex(0xc8872f);
pub const CREAM_TOP: Color = Color::hex(0xfffbf1);
pub const CREAM_BOT: Color = Color::hex(0xf1e7d2);
const SKIN: Color = Color::hex(0xf0cfa4);
const STEEL: Color = Color::hex(0x56677c);
const WOOD: Color = Color::hex(0x7a4e1d);

/// Transformare (u, v) în [-1, 1] → coordonate scenei.
#[derive(Clone, Copy)]
struct T {
    cx: f32,
    cy: f32,
    s: f32,
    flip: bool,
}
impl T {
    fn p(&self, u: f32, v: f32) -> (f32, f32) {
        (
            self.cx + u * self.s,
            self.cy + if self.flip { -v } else { v } * self.s,
        )
    }
    fn pts(&self, v: &[(f32, f32)]) -> Vec<(f32, f32)> {
        v.iter().map(|&(a, b)| self.p(a, b)).collect()
    }
}

fn poly(sc: &mut Scene, pts: Vec<(f32, f32)>, fill: Paint, stroke: Option<Stroke>) {
    sc.push(Prim::Poly {
        pts,
        fill,
        stroke,
        shadow: 0.0,
    });
}

fn heart_pts(n: usize) -> Vec<(f32, f32)> {
    let mut v: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let t = std::f32::consts::TAU * i as f32 / n as f32;
            let x = 16.0 * t.sin().powi(3);
            let y =
                13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
            (x, -y)
        })
        .collect();
    let (x0, x1) = v
        .iter()
        .fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (y0, y1) = v
        .iter()
        .fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let k = ((x1 - x0).max(y1 - y0)) / 2.0;
    let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    for p in v.iter_mut() {
        *p = ((p.0 - mx) / k, (p.1 - my) / k);
    }
    v
}

fn star_pts(r: f32, n: usize, inner: f32) -> Vec<(f32, f32)> {
    (0..n * 2)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / n as f32;
            let rr = if i % 2 == 1 { r * inner } else { r };
            (a.cos() * rr, a.sin() * rr)
        })
        .collect()
}

fn arc_pts(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, n: usize) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            (cx + a.cos() * rx, cy + a.sin() * ry)
        })
        .collect()
}

fn rot(v: &[(f32, f32)], deg: f32) -> Vec<(f32, f32)> {
    let (s, c) = deg.to_radians().sin_cos();
    v.iter()
        .map(|&(x, y)| (x * c - y * s, x * s + y * c))
        .collect()
}

pub fn is_red(s: Suit) -> bool {
    matches!(s, Suit::Hearts | Suit::Diamonds | Suit::Cups)
}

/// Simbol de culoare de rază `s` centrat în (cx, cy). `flip` = răsturnat (jumătatea de jos a cărții).
pub fn glyph(sc: &mut Scene, suit: Suit, cx: f32, cy: f32, s: f32, flip: bool) {
    let t = T { cx, cy, s, flip };
    match suit {
        Suit::Hearts => {
            let h = t.pts(&heart_pts(40));
            poly(
                sc,
                h,
                Paint::VGrad(RED.lighten(0.18), RED.darken(0.1)),
                None,
            );
        }
        Suit::Diamonds => {
            let d = t.pts(&[
                (0.0, -1.0),
                (0.14, -0.38),
                (0.66, 0.0),
                (0.14, 0.38),
                (0.0, 1.0),
                (-0.14, 0.38),
                (-0.66, 0.0),
                (-0.14, -0.38),
            ]);
            poly(
                sc,
                d,
                Paint::VGrad(RED.lighten(0.18), RED.darken(0.1)),
                None,
            );
        }
        Suit::Spades => {
            // inimă răsturnată (vârf sus) + picior
            let body: Vec<(f32, f32)> = heart_pts(40)
                .into_iter()
                .map(|(x, y)| (x * 0.95, -y * 0.88 - 0.1))
                .collect();
            poly(sc, t.pts(&body), Paint::VGrad(INK.lighten(0.2), INK), None);
            poly(
                sc,
                t.pts(&[(-0.1, 0.25), (0.1, 0.25), (0.34, 0.98), (-0.34, 0.98)]),
                Paint::Solid(INK),
                None,
            );
        }
        Suit::Clubs => {
            for (u, v) in [(0.0, -0.46), (-0.47, 0.1), (0.47, 0.1)] {
                let (x, y) = t.p(u, v);
                sc.circle(x, y, s * 0.4, Paint::Radial(INK.lighten(0.25), INK));
            }
            let (x, y) = t.p(0.0, 0.0);
            sc.circle(x, y, s * 0.3, Paint::Solid(INK));
            poly(
                sc,
                t.pts(&[(-0.1, 0.1), (0.1, 0.1), (0.3, 0.98), (-0.3, 0.98)]),
                Paint::Solid(INK),
                None,
            );
        }
        Suit::Coins => {
            let (x, y) = (cx, cy);
            sc.circle_s(
                x,
                y,
                s * 0.92,
                Paint::Radial(Color::hex(0xf6d985), Color::hex(0xb4721c)),
                Stroke {
                    color: Color::hex(0x6b3d0c),
                    w: (s * 0.08).max(0.8),
                },
                0.0,
            );
            sc.push(Prim::Circle {
                x,
                y,
                r: s * 0.64,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: Color::hex(0x7a4710).a(200),
                    w: (s * 0.07).max(0.7),
                }),
                shadow: 0.0,
            });
            let st: Vec<(f32, f32)> = star_pts(s * 0.42, 5, 0.46)
                .into_iter()
                .map(|(a, b)| (x + a, y + b))
                .collect();
            poly(sc, st, Paint::Solid(Color::hex(0x7a4710)), None);
        }
        Suit::Cups => {
            let col = Color::hex(0xa42b34);
            let bowl = arc_pts(0.0, -0.78, 0.86, 1.18, 0.0, std::f32::consts::PI, 16);
            poly(
                sc,
                t.pts(&bowl),
                Paint::VGrad(col.lighten(0.22), col.darken(0.15)),
                Some(Stroke {
                    color: col.darken(0.4),
                    w: 0.8,
                }),
            );
            poly(
                sc,
                t.pts(&[(-0.1, 0.3), (0.1, 0.3), (0.14, 0.72), (-0.14, 0.72)]),
                Paint::Solid(GOLD),
                None,
            );
            poly(
                sc,
                t.pts(&[(-0.55, 0.98), (-0.4, 0.72), (0.4, 0.72), (0.55, 0.98)]),
                Paint::VGrad(GOLD.lighten(0.15), GOLD.darken(0.15)),
                None,
            );
            let (x, y) = t.p(0.0, -0.45);
            sc.circle(x, y, s * 0.16, Paint::Solid(GOLD.a(220)));
        }
        Suit::Swords => {
            let blade = t.pts(&[
                (0.0, -1.0),
                (0.17, -0.78),
                (0.15, 0.3),
                (-0.15, 0.3),
                (-0.17, -0.78),
            ]);
            poly(
                sc,
                blade,
                Paint::VGrad(Color::hex(0xdfe6ee), STEEL),
                Some(Stroke {
                    color: STEEL.darken(0.3),
                    w: 0.7,
                }),
            );
            poly(
                sc,
                t.pts(&[(-0.62, 0.3), (0.62, 0.3), (0.5, 0.46), (-0.5, 0.46)]),
                Paint::VGrad(GOLD.lighten(0.2), GOLD.darken(0.2)),
                None,
            );
            poly(
                sc,
                t.pts(&[(-0.08, 0.46), (0.08, 0.46), (0.08, 0.84), (-0.08, 0.84)]),
                Paint::Solid(WOOD),
                None,
            );
            let (x, y) = t.p(0.0, 0.9);
            sc.circle(x, y, s * 0.12, Paint::Solid(GOLD));
        }
        Suit::Batons => {
            let bar = rot(
                &[
                    (-0.17, 0.95),
                    (0.17, 0.95),
                    (0.24, -0.5),
                    (0.13, -0.9),
                    (-0.13, -0.9),
                    (-0.24, -0.5),
                ],
                if flip { -32.0 } else { 32.0 },
            );
            poly(
                sc,
                t.pts(&bar),
                Paint::VGrad(WOOD.lighten(0.3), WOOD.darken(0.1)),
                Some(Stroke {
                    color: WOOD.darken(0.45),
                    w: 0.8,
                }),
            );
            for v in [-0.2, 0.3] {
                let q = rot(&[(0.0, v)], if flip { -32.0 } else { 32.0 })[0];
                let (x, y) = t.p(q.0, q.1);
                sc.circle(x, y, s * 0.07, Paint::Solid(WOOD.darken(0.4)));
            }
            let lf = rot(
                &[(0.0, -0.85), (0.5, -0.6), (0.0, -0.35)],
                if flip { -32.0 } else { 32.0 },
            );
            poly(sc, t.pts(&lf), Paint::Solid(Color::hex(0x2f7a4a)), None);
        }
    }
}

const PIPS: [&[(f32, f32)]; 11] = [
    &[],
    &[(0.5, 0.5)],
    &[(0.5, 0.0), (0.5, 1.0)],
    &[(0.5, 0.0), (0.5, 0.5), (0.5, 1.0)],
    &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
    &[(0.0, 0.0), (1.0, 0.0), (0.5, 0.5), (0.0, 1.0), (1.0, 1.0)],
    &[
        (0.0, 0.0),
        (1.0, 0.0),
        (0.0, 0.5),
        (1.0, 0.5),
        (0.0, 1.0),
        (1.0, 1.0),
    ],
    &[
        (0.0, 0.0),
        (1.0, 0.0),
        (0.5, 0.25),
        (0.0, 0.5),
        (1.0, 0.5),
        (0.0, 1.0),
        (1.0, 1.0),
    ],
    &[
        (0.0, 0.0),
        (1.0, 0.0),
        (0.5, 0.25),
        (0.0, 0.5),
        (1.0, 0.5),
        (0.5, 0.75),
        (0.0, 1.0),
        (1.0, 1.0),
    ],
    &[
        (0.0, 0.0),
        (1.0, 0.0),
        (0.0, 0.333),
        (1.0, 0.333),
        (0.5, 0.5),
        (0.0, 0.667),
        (1.0, 0.667),
        (0.0, 1.0),
        (1.0, 1.0),
    ],
    &[
        (0.0, 0.0),
        (1.0, 0.0),
        (0.5, 0.167),
        (0.0, 0.333),
        (1.0, 0.333),
        (0.0, 0.667),
        (1.0, 0.667),
        (0.5, 0.833),
        (0.0, 1.0),
        (1.0, 1.0),
    ],
];

pub fn rank_label(c: &Card) -> String {
    match (c.rank, c.deck) {
        (Rank::Ace, Deck::Italian | Deck::Spanish | Deck::Tarot) => "1".into(),
        (Rank::Trump(n), _) => roman(n),
        _ => c.label(),
    }
}

fn roman(n: u8) -> String {
    let mut n = n as u32;
    let mut s = String::new();
    for (v, r) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

pub fn ring(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, r: f32, st: State, th: &Theme) {
    let (c, lw, e) = match st {
        State::Hint => (th.hint, 2.6, 1.5),
        State::Selected => (th.last, 3.4, 2.0),
        State::Last => (th.gold, 2.6, 1.5),
        _ => return,
    };
    sc.push(Prim::Rect {
        x: x - e,
        y: y - e,
        w: w + 2.0 * e,
        h: h + 2.0 * e,
        r: r + e,
        fill: Paint::None,
        stroke: Some(Stroke { color: c, w: lw }),
        shadow: 0.0,
    });
}

fn base(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, shadow: f32) -> f32 {
    let r = (w * 0.1).max(2.0);
    sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r,
        fill: Paint::VGrad(CREAM_TOP, CREAM_BOT),
        stroke: Some(Stroke {
            color: Color::hex(0xb7a583),
            w: 1.0,
        }),
        shadow,
    });
    r
}

/// Fața unei cărți (pachet francez / italian / spaniol / tarot).
pub fn face(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, c: &Card, st: State, th: &Theme) {
    let r = base(sc, x, y, w, h, if w >= 30.0 { 3.5 } else { 0.0 });
    if st == State::Dim {
        // estompat: voal peste carte
    }
    let suit = c.suit;
    let red = suit.map(is_red).unwrap_or(false);
    let ink = if red { RED } else { INK };
    let tarot_trump = matches!(c.rank, Rank::Trump(_) | Rank::Excuse);
    let ink = if tarot_trump {
        Color::hex(0x43306f)
    } else {
        ink
    };
    let inset = w * 0.045;
    sc.push(Prim::Rect {
        x: x + inset,
        y: y + inset,
        w: w - 2.0 * inset,
        h: h - 2.0 * inset,
        r: (r - inset * 0.5).max(1.0),
        fill: Paint::None,
        stroke: Some(Stroke {
            color: GOLD.a(70),
            w: 0.8,
        }),
        shadow: 0.0,
    });
    let lab = if c.rank == Rank::Excuse {
        "0".to_string()
    } else {
        rank_label(c)
    };
    let fs = (w * if lab.chars().count() > 2 { 0.2 } else { 0.27 }).max(8.0);
    let ix = x + w * 0.15;
    sc.push(Prim::Text {
        x: ix,
        y: y + h * 0.085,
        s: lab.clone(),
        size: fs,
        color: ink,
        align: Align::Center,
        bold: true,
        mono: false,
    });
    if let Some(s) = suit {
        glyph(sc, s, ix, y + h * 0.085 + fs * 0.95, w * 0.075, false);
    }
    if w >= 40.0 {
        sc.push(Prim::Text {
            x: x + w - w * 0.15,
            y: y + h - h * 0.085,
            s: lab.clone(),
            size: fs,
            color: ink,
            align: Align::Center,
            bold: true,
            mono: false,
        });
        if let Some(s) = suit {
            glyph(
                sc,
                s,
                x + w - w * 0.15,
                y + h - h * 0.085 - fs * 0.95,
                w * 0.075,
                true,
            );
        }
    }
    // zona centrală
    let (ax, ay, aw, ah) = (x + w * 0.27, y + h * 0.15, w * 0.46, h * 0.7);
    match (c.rank, suit) {
        (Rank::Ace, Some(s)) => {
            let big = w * 0.3;
            if c.deck == Deck::French && s == Suit::Spades {
                glyph(sc, s, x + w / 2.0, y + h / 2.0, big * 1.15, false);
            } else {
                glyph(sc, s, x + w / 2.0, y + h / 2.0, big, false);
            }
            if c.deck != Deck::French {
                sc.push(Prim::Circle {
                    x: x + w / 2.0,
                    y: y + h / 2.0,
                    r: big * 1.45,
                    fill: Paint::None,
                    stroke: Some(Stroke {
                        color: GOLD.a(110),
                        w: 1.0,
                    }),
                    shadow: 0.0,
                });
            }
        }
        (Rank::Num(n), Some(s)) if (2..=10).contains(&n) => {
            let ps = PIPS[n as usize];
            let pr = (w * if n >= 7 { 0.085 } else { 0.1 }).min(aw * 0.28);
            for &(u, v) in ps {
                let px = ax + u * aw;
                let py = ay + pr + v * (ah - 2.0 * pr);
                glyph(sc, s, px, py, pr, v > 0.55 && c.deck == Deck::French);
            }
        }
        (Rank::Jack | Rank::Queen | Rank::King | Rank::Knight, s) => {
            court(sc, x, y, w, h, c, s, th)
        }
        (Rank::Joker, _) => joker(sc, x, y, w, h),
        (Rank::Trump(n), _) => trump(sc, x, y, w, h, n),
        (Rank::Excuse, _) => joker(sc, x, y, w, h),
        _ => {}
    }
    ring(sc, x, y, w, h, r, st, th);
    if st == State::Dim {
        sc.push(Prim::Rect {
            x,
            y,
            w,
            h,
            r,
            fill: Paint::Solid(th.bg.a(120)),
            stroke: None,
            shadow: 0.0,
        });
    }
}

fn court(
    sc: &mut Scene,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    c: &Card,
    suit: Option<Suit>,
    _th: &Theme,
) {
    let col = match suit {
        Some(Suit::Hearts) | Some(Suit::Diamonds) => RED,
        Some(Suit::Cups) => Color::hex(0xa42b34),
        Some(Suit::Coins) => Color::hex(0xa8651a),
        Some(Suit::Swords) => STEEL,
        Some(Suit::Batons) => Color::hex(0x2f6d46),
        _ => INK,
    };
    let (px, py, pw, ph) = (x + w * 0.25, y + h * 0.16, w * 0.5, h * 0.68);
    sc.push(Prim::Rect {
        x: px,
        y: py,
        w: pw,
        h: ph,
        r: 4.0,
        fill: Paint::VGrad(
            col.mix(Color::hex(0xfff6df), 0.86),
            col.mix(Color::hex(0xfff6df), 0.7),
        ),
        stroke: Some(Stroke {
            color: col.a(150),
            w: 1.0,
        }),
        shadow: 0.0,
    });
    // linie diagonală mediană
    sc.line(
        px + 1.0,
        py + ph - 1.0,
        px + pw - 1.0,
        py + 1.0,
        0.8,
        col.a(90),
    );
    for flip in [false, true] {
        let t = T {
            cx: px + pw / 2.0,
            cy: if flip { py + ph * 0.75 } else { py + ph * 0.25 },
            s: pw * 0.5,
            flip,
        };
        bust(sc, &t, c.rank, col, suit);
    }
}

/// Bust simetric (original): umeri, cap, acoperământ după rang.
fn bust(sc: &mut Scene, t: &T, rank: Rank, col: Color, suit: Option<Suit>) {
    // umeri
    let sh = vec![
        (-0.92, 0.82),
        (-0.72, 0.38),
        (-0.3, 0.26),
        (0.3, 0.26),
        (0.72, 0.38),
        (0.92, 0.82),
    ];
    poly(
        sc,
        t.pts(&sh),
        Paint::VGrad(col.lighten(0.15), col.darken(0.2)),
        Some(Stroke {
            color: col.darken(0.45),
            w: 0.8,
        }),
    );
    poly(
        sc,
        t.pts(&[
            (-0.3, 0.26),
            (0.0, 0.62),
            (0.3, 0.26),
            (0.18, 0.2),
            (-0.18, 0.2),
        ]),
        Paint::Solid(Color::hex(0xfff3d6)),
        None,
    );
    // gât + cap
    poly(
        sc,
        t.pts(&[(-0.12, 0.16), (0.12, 0.16), (0.14, 0.3), (-0.14, 0.3)]),
        Paint::Solid(SKIN.darken(0.08)),
        None,
    );
    let (hx, hy) = t.p(0.0, -0.1);
    sc.circle_s(
        hx,
        hy,
        t.s * 0.3,
        Paint::Radial(SKIN.lighten(0.25), SKIN),
        Stroke {
            color: SKIN.darken(0.45),
            w: 0.7,
        },
        0.0,
    );
    // ochi
    for dx in [-0.11, 0.11] {
        let (ex, ey) = t.p(dx, -0.12);
        sc.circle(ex, ey, t.s * 0.032, Paint::Solid(INK));
    }
    match rank {
        Rank::King => {
            // barbă + coroană cu trei vârfuri
            poly(
                sc,
                t.pts(&[
                    (-0.24, -0.02),
                    (0.24, -0.02),
                    (0.18, 0.2),
                    (0.0, 0.3),
                    (-0.18, 0.2),
                ]),
                Paint::Solid(Color::hex(0xd8d2c4)),
                None,
            );
            poly(
                sc,
                t.pts(&[
                    (-0.3, -0.3),
                    (-0.34, -0.74),
                    (-0.14, -0.5),
                    (0.0, -0.8),
                    (0.14, -0.5),
                    (0.34, -0.74),
                    (0.3, -0.3),
                ]),
                Paint::VGrad(GOLD.lighten(0.3), GOLD.darken(0.1)),
                Some(Stroke {
                    color: GOLD.darken(0.45),
                    w: 0.7,
                }),
            );
        }
        Rank::Queen => {
            // păr lung + coroană joasă cu cinci puncte
            poly(
                sc,
                t.pts(&[(-0.32, -0.2), (-0.38, 0.3), (-0.22, 0.3), (-0.26, -0.1)]),
                Paint::Solid(Color::hex(0x6a4528)),
                None,
            );
            poly(
                sc,
                t.pts(&[(0.32, -0.2), (0.38, 0.3), (0.22, 0.3), (0.26, -0.1)]),
                Paint::Solid(Color::hex(0x6a4528)),
                None,
            );
            poly(
                sc,
                t.pts(&[
                    (-0.28, -0.32),
                    (-0.3, -0.6),
                    (-0.15, -0.46),
                    (-0.07, -0.66),
                    (0.0, -0.48),
                    (0.07, -0.66),
                    (0.15, -0.46),
                    (0.3, -0.6),
                    (0.28, -0.32),
                ]),
                Paint::VGrad(GOLD.lighten(0.3), GOLD.darken(0.1)),
                Some(Stroke {
                    color: GOLD.darken(0.45),
                    w: 0.7,
                }),
            );
        }
        Rank::Jack => {
            // beretă cu pană
            poly(
                sc,
                t.pts(&[
                    (-0.32, -0.28),
                    (-0.2, -0.56),
                    (0.18, -0.6),
                    (0.38, -0.34),
                    (0.3, -0.26),
                ]),
                Paint::VGrad(col.lighten(0.1), col.darken(0.2)),
                Some(Stroke {
                    color: col.darken(0.45),
                    w: 0.7,
                }),
            );
            poly(
                sc,
                t.pts(&[(0.2, -0.56), (0.62, -0.84), (0.48, -0.5), (0.3, -0.44)]),
                Paint::Solid(GOLD),
                None,
            );
        }
        _ => {
            // cavaler: coif cu panaș
            poly(
                sc,
                t.pts(&[
                    (-0.32, -0.12),
                    (-0.3, -0.5),
                    (-0.1, -0.64),
                    (0.1, -0.64),
                    (0.3, -0.5),
                    (0.32, -0.12),
                    (0.2, -0.2),
                    (-0.2, -0.2),
                ]),
                Paint::VGrad(Color::hex(0xcfd6df), STEEL),
                Some(Stroke {
                    color: STEEL.darken(0.4),
                    w: 0.7,
                }),
            );
            poly(
                sc,
                t.pts(&[(0.0, -0.64), (0.3, -0.9), (0.55, -0.7), (0.2, -0.56)]),
                Paint::Solid(col),
                None,
            );
        }
    }
    if let Some(s) = suit {
        let (gx, gy) = t.p(0.0, 0.58);
        glyph(sc, s, gx, gy, t.s * 0.16, t.flip);
    }
}

fn joker(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32) {
    let t = T {
        cx: x + w / 2.0,
        cy: y + h * 0.5,
        s: w * 0.3,
        flip: false,
    };
    let cols = [RED, Color::hex(0x1f6f5c), Color::hex(0x3b5f9e)];
    // pălărie cu trei coarne și zurgălăi
    poly(
        sc,
        t.pts(&[
            (-0.9, -0.2),
            (-1.0, -0.9),
            (-0.45, -0.5),
            (0.0, -1.1),
            (0.45, -0.5),
            (1.0, -0.9),
            (0.9, -0.2),
        ]),
        Paint::VGrad(cols[0].lighten(0.1), cols[2]),
        Some(Stroke {
            color: INK.a(150),
            w: 0.8,
        }),
    );
    for (u, v, k) in [(-1.0, -0.92, 0), (0.0, -1.12, 1), (1.0, -0.92, 2)] {
        let (bx, by) = t.p(u, v);
        sc.circle_s(
            bx,
            by,
            t.s * 0.14,
            Paint::Radial(GOLD.lighten(0.4), GOLD),
            Stroke {
                color: GOLD.darken(0.4),
                w: 0.7,
            },
            0.0,
        );
        let _ = k;
    }
    let (hx, hy) = t.p(0.0, 0.15);
    sc.circle_s(
        hx,
        hy,
        t.s * 0.46,
        Paint::Radial(SKIN.lighten(0.25), SKIN),
        Stroke {
            color: SKIN.darken(0.45),
            w: 0.7,
        },
        0.0,
    );
    for dx in [-0.18, 0.18] {
        let (ex, ey) = t.p(dx, 0.08);
        sc.circle(ex, ey, t.s * 0.05, Paint::Solid(INK));
    }
    let sm = arc_pts(
        hx,
        hy + t.s * 0.08,
        t.s * 0.22,
        t.s * 0.16,
        0.2,
        std::f32::consts::PI - 0.2,
        8,
    );
    for p in sm.windows(2) {
        sc.line(p[0].0, p[0].1, p[1].0, p[1].1, 1.0, INK);
    }
    poly(
        sc,
        t.pts(&[
            (-0.8, 0.62),
            (-0.5, 0.58),
            (0.0, 0.78),
            (0.5, 0.58),
            (0.8, 0.62),
            (0.9, 1.1),
            (-0.9, 1.1),
        ]),
        Paint::VGrad(cols[1], cols[1].darken(0.25)),
        None,
    );
}

fn trump(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, n: u8) {
    let col = Color::hex(0x43306f);
    let (px, py, pw, ph) = (x + w * 0.22, y + h * 0.17, w * 0.56, h * 0.66);
    sc.push(Prim::Rect {
        x: px,
        y: py,
        w: pw,
        h: ph,
        r: 6.0,
        fill: Paint::VGrad(Color::hex(0xefe6fa), Color::hex(0xd6c6ec)),
        stroke: Some(Stroke {
            color: col.a(170),
            w: 1.0,
        }),
        shadow: 0.0,
    });
    let (cx, cy, s) = (px + pw / 2.0, py + ph * 0.42, pw * 0.3);
    match n % 6 {
        0 => {
            // soare
            for k in 0..10 {
                let a = std::f32::consts::TAU * k as f32 / 10.0;
                sc.line(
                    cx + a.cos() * s * 0.7,
                    cy + a.sin() * s * 0.7,
                    cx + a.cos() * s * 1.2,
                    cy + a.sin() * s * 1.2,
                    1.4,
                    GOLD,
                );
            }
            sc.circle_s(
                cx,
                cy,
                s * 0.62,
                Paint::Radial(Color::hex(0xf8dc8a), GOLD),
                Stroke {
                    color: GOLD.darken(0.4),
                    w: 0.8,
                },
                0.0,
            );
        }
        1 => {
            // lună (semilună)
            sc.circle(
                cx,
                cy,
                s * 0.95,
                Paint::Radial(Color::hex(0xfff3c8), Color::hex(0xd9b85c)),
            );
            sc.circle(
                cx + s * 0.4,
                cy - s * 0.1,
                s * 0.82,
                Paint::Solid(Color::hex(0xe2d6f3)),
            );
        }
        2 => {
            // stea
            let st: Vec<(f32, f32)> = star_pts(s, 8, 0.4)
                .into_iter()
                .map(|(a, b)| (cx + a, cy + b))
                .collect();
            poly(
                sc,
                st,
                Paint::Radial(Color::hex(0xfff0b0), GOLD),
                Some(Stroke {
                    color: GOLD.darken(0.4),
                    w: 0.8,
                }),
            );
        }
        3 => {
            // turn
            poly(
                sc,
                vec![
                    (cx - s * 0.5, cy + s),
                    (cx - s * 0.4, cy - s * 0.4),
                    (cx + s * 0.4, cy - s * 0.4),
                    (cx + s * 0.5, cy + s),
                ],
                Paint::VGrad(Color::hex(0xa8a2b8), Color::hex(0x6b6480)),
                None,
            );
            poly(
                sc,
                vec![
                    (cx - s * 0.62, cy - s * 0.4),
                    (cx, cy - s * 1.2),
                    (cx + s * 0.62, cy - s * 0.4),
                ],
                Paint::Solid(RED),
                None,
            );
        }
        4 => {
            // roata
            sc.push(Prim::Circle {
                x: cx,
                y: cy,
                r: s,
                fill: Paint::None,
                stroke: Some(Stroke { color: col, w: 2.0 }),
                shadow: 0.0,
            });
            for k in 0..4 {
                let a = std::f32::consts::FRAC_PI_4 * k as f32;
                sc.line(
                    cx - a.cos() * s,
                    cy - a.sin() * s,
                    cx + a.cos() * s,
                    cy + a.sin() * s,
                    1.3,
                    col,
                );
            }
            sc.circle(cx, cy, s * 0.22, Paint::Solid(GOLD));
        }
        _ => {
            // cheie / pecete: romb dublu
            poly(
                sc,
                vec![
                    (cx, cy - s),
                    (cx + s * 0.7, cy),
                    (cx, cy + s),
                    (cx - s * 0.7, cy),
                ],
                Paint::VGrad(Color::hex(0xc9b6e8), col),
                Some(Stroke { color: col, w: 1.0 }),
            );
            sc.circle(cx, cy, s * 0.25, Paint::Solid(GOLD));
        }
    }
    sc.push(Prim::Text {
        x: px + pw / 2.0,
        y: py + ph * 0.82,
        s: roman(n),
        size: (w * 0.2).max(8.0),
        color: col,
        align: Align::Center,
        bold: true,
        mono: false,
    });
}

/// Fețe generice: text scurt + bandă colorată (jocuri cu pachete proprii).
pub fn generic(
    sc: &mut Scene,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    text: &str,
    tint: Color,
    st: State,
    th: &Theme,
) {
    let r = base(sc, x, y, w, h, if w >= 30.0 { 3.5 } else { 0.0 });
    sc.push(Prim::Rect {
        x: x + w * 0.08,
        y: y + w * 0.08,
        w: w * 0.84,
        h: h * 0.2,
        r: r * 0.6,
        fill: Paint::VGrad(tint.lighten(0.15), tint.darken(0.15)),
        stroke: None,
        shadow: 0.0,
    });
    let n = text.chars().count().max(1) as f32;
    let fs = (w * 0.62 / n.max(1.6)).clamp(8.0, w * 0.4);
    sc.push(Prim::Text {
        x: x + w / 2.0,
        y: y + h * 0.6,
        s: text.to_string(),
        size: fs,
        color: INK,
        align: Align::Center,
        bold: true,
        mono: false,
    });
    ring(sc, x, y, w, h, r, st, th);
}

/// Spatele cărții; `design` 0..=3 (zăbrele, rozetă, dungi aurii, stele).
pub fn back(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, design: u8, st: State, th: &Theme) {
    let r = (w * 0.1).max(2.0);
    let pal: [(Color, Color); 4] = [
        (Color::hex(0x8a2a22), Color::hex(0x4a1511)),
        (Color::hex(0x1f6f5c), Color::hex(0x0f3a30)),
        (Color::hex(0x2a3550), Color::hex(0x141a2b)),
        (Color::hex(0x5a3a7a), Color::hex(0x2c1a40)),
    ];
    let (a, b) = pal[(design % 4) as usize];
    sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r,
        fill: Paint::Solid(Color::hex(0xf6efdd)),
        stroke: Some(Stroke {
            color: Color::hex(0xb7a583),
            w: 1.0,
        }),
        shadow: if w >= 30.0 { 3.5 } else { 0.0 },
    });
    let m = (w * 0.07).max(2.0);
    let (ix, iy, iw, ih) = (x + m, y + m, w - 2.0 * m, h - 2.0 * m);
    sc.push(Prim::Rect {
        x: ix,
        y: iy,
        w: iw,
        h: ih,
        r: r * 0.7,
        fill: Paint::VGrad(a, b),
        stroke: Some(Stroke {
            color: GOLD,
            w: 1.0,
        }),
        shadow: 0.0,
    });
    let lc = Color::hex(0xf0c878).a(95);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    match design % 4 {
        0 => {
            // zăbrele în romb, linii tăiate la dreptunghiul interior
            let step = (w * 0.2).max(4.0);
            let mut c = -ih;
            while c < iw + ih {
                // linia (x - ix) - (y - iy) = c  și (x-ix)+(y-iy) = c + ih  (două familii)
                for fam in 0..2 {
                    let (mut p0, mut p1) = if fam == 0 {
                        ((c, 0.0), (c + ih, ih))
                    } else {
                        ((c + ih, 0.0), (c, ih))
                    };
                    let clip = |p: &mut (f32, f32), q: (f32, f32)| {
                        if p.0 < 0.0 {
                            let t = (0.0 - p.0) / (q.0 - p.0);
                            *p = (0.0, p.1 + (q.1 - p.1) * t);
                        }
                        if p.0 > iw {
                            let t = (iw - p.0) / (q.0 - p.0);
                            *p = (iw, p.1 + (q.1 - p.1) * t);
                        }
                    };
                    let (q0, q1) = (p0, p1);
                    clip(&mut p0, q1);
                    clip(&mut p1, q0);
                    if (p0.0 >= 0.0 && p0.0 <= iw)
                        && (p1.0 >= 0.0 && p1.0 <= iw)
                        && (p0.0 - p1.0).abs() + (p0.1 - p1.1).abs() > 1.0
                    {
                        sc.line(ix + p0.0, iy + p0.1, ix + p1.0, iy + p1.1, 0.8, lc);
                    }
                }
                c += step;
            }
            poly(
                sc,
                vec![
                    (cx, cy - w * 0.22),
                    (cx + w * 0.16, cy),
                    (cx, cy + w * 0.22),
                    (cx - w * 0.16, cy),
                ],
                Paint::Solid(Color::hex(0xf0c878)),
                None,
            );
        }
        1 => {
            let mut rr = w * 0.34;
            while rr > 2.0 {
                sc.push(Prim::Circle {
                    x: cx,
                    y: cy,
                    r: rr,
                    fill: Paint::None,
                    stroke: Some(Stroke { color: lc, w: 1.0 }),
                    shadow: 0.0,
                });
                rr -= w * 0.09;
            }
            for k in 0..8 {
                let an = std::f32::consts::TAU * k as f32 / 8.0;
                sc.circle(
                    cx + an.cos() * w * 0.26,
                    cy + an.sin() * w * 0.26,
                    w * 0.05,
                    Paint::Solid(Color::hex(0xf0c878)),
                );
            }
        }
        2 => {
            let n = ((ih / (w * 0.14)) as i32).max(3);
            for k in 1..n {
                let yy = iy + ih * k as f32 / n as f32;
                sc.line(ix + 2.0, yy, ix + iw - 2.0, yy, 1.0, lc);
            }
            sc.rect(
                cx - w * 0.2,
                cy - w * 0.2,
                w * 0.4,
                w * 0.4,
                3.0,
                Paint::Solid(b),
            );
            let st2: Vec<(f32, f32)> = star_pts(w * 0.18, 4, 0.4)
                .into_iter()
                .map(|(p, q)| (cx + p, cy + q))
                .collect();
            poly(sc, st2, Paint::Solid(Color::hex(0xf0c878)), None);
        }
        _ => {
            let cols = 3;
            let rows = ((ih / iw) * cols as f32).round().max(3.0) as i32;
            for i in 0..cols {
                for j in 0..rows {
                    let sx = ix + iw * (i as f32 + 0.5) / cols as f32;
                    let sy = iy + ih * (j as f32 + 0.5) / rows as f32;
                    let st2: Vec<(f32, f32)> = star_pts(w * 0.09, 5, 0.45)
                        .into_iter()
                        .map(|(p, q)| (sx + p, sy + q))
                        .collect();
                    poly(sc, st2, Paint::Solid(lc.a(150)), None);
                }
            }
        }
    }
    ring(sc, x, y, w, h, r, st, th);
}

/// Un teanc de cărți întoarse (talon / stoc) cu numărul în insignă.
pub fn stack(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, n: usize, design: u8, th: &Theme) {
    if n == 0 {
        sc.push(Prim::Rect {
            x,
            y,
            w,
            h,
            r: w * 0.1,
            fill: Paint::Solid(Color(0, 0, 0, 30)),
            stroke: Some(Stroke {
                color: Color(255, 255, 255, 90),
                w: 1.2,
            }),
            shadow: 0.0,
        });
        return;
    }
    let layers = n.clamp(1, 5);
    for i in 0..layers {
        let off = (layers - 1 - i) as f32 * 1.6;
        back(sc, x - off, y - off, w, h, design, State::Normal, th);
    }
    let bw = (w * 0.62).max(20.0);
    sc.rect_s(
        x + w / 2.0 - bw / 2.0,
        y + h - 10.0,
        bw,
        18.0,
        9.0,
        Paint::Solid(Color::hex(0x1f1a12).a(225)),
        Stroke {
            color: GOLD,
            w: 1.0,
        },
        0.0,
    );
    sc.text(
        x + w / 2.0,
        y + h - 1.0,
        &n.to_string(),
        12.0,
        Color::hex(0xfff1cc),
        Align::Center,
        true,
    );
}
