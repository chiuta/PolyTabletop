//! Siluete originale de piese (șah, makruk, shogi, xiangqi, janggi, dame, pietre) desenate
//! doar cu primitive `Poly` / `Circle`. Toate formele sunt proiectate aici (profiluri
//! simetrice netezite cu tăiere de colțuri), nu provin din niciun font sau set existent.
//!
//! Coordonate unitare: piesa încape în `[-0.5, 0.5]²` (y în jos), apoi se scalează cu `s`.
use crate::scene::*;

pub type P = (f32, f32);

/// Netezire prin tăierea colțurilor (Chaikin) pe o linie deschisă; capetele rămân fixe.
pub fn chaikin(open: &[P], iters: usize) -> Vec<P> {
    let mut cur: Vec<P> = open.to_vec();
    for _ in 0..iters {
        if cur.len() < 3 {
            break;
        }
        let mut out = Vec::with_capacity(cur.len() * 2);
        out.push(cur[0]);
        for w in cur.windows(2) {
            let (a, b) = (w[0], w[1]);
            out.push((a.0 * 0.75 + b.0 * 0.25, a.1 * 0.75 + b.1 * 0.25));
            out.push((a.0 * 0.25 + b.0 * 0.75, a.1 * 0.25 + b.1 * 0.75));
        }
        out.push(*cur.last().unwrap());
        cur = out;
    }
    cur
}

/// Arc de cerc (grade, y în jos) ca listă de puncte.
pub fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<P> {
    (0..=n)
        .map(|k| {
            let a = (a0 + (a1 - a0) * k as f32 / n as f32).to_radians();
            (cx + a.cos() * r, cy + a.sin() * r)
        })
        .collect()
}

/// Din jumătatea dreaptă a profilului (sus → jos, x ≥ 0) face conturul complet, simetric.
pub fn mirror(right: &[P]) -> Vec<P> {
    let mut v: Vec<P> = right.to_vec();
    for p in right.iter().rev() {
        if p.0.abs() > 1e-4 {
            v.push((-p.0, p.1));
        }
    }
    v
}

fn xf(pts: &[P], cx: f32, cy: f32, s: f32, flip: bool) -> Vec<P> {
    pts.iter()
        .map(|&(x, y)| (cx + (if flip { -x } else { x }) * s, cy + y * s))
        .collect()
}

/// Aspectul unei piese (culori).
#[derive(Clone, Copy)]
pub struct Look {
    pub top: Color,
    pub bot: Color,
    pub edge: Color,
    /// halou exterior (contrast pe pătrate închise)
    pub halo: Color,
}

pub const WHITE: Look = Look {
    top: Color::hex(0xfdf7e6),
    bot: Color::hex(0xd3c5a2),
    edge: Color::hex(0x3b3020),
    halo: Color(0, 0, 0, 0),
};
pub const BLACK: Look = Look {
    top: Color::hex(0x5c5346),
    bot: Color::hex(0x1c1811),
    edge: Color::hex(0x0a0805),
    halo: Color(240, 230, 205, 85),
};

fn body(sc: &mut Scene, pts: Vec<P>, look: Look, s: f32, shadow: f32) {
    if look.halo.3 > 0 {
        sc.push(Prim::Poly {
            pts: pts.clone(),
            fill: Paint::None,
            stroke: Some(Stroke {
                color: look.halo,
                w: (s * 0.075).max(2.4),
            }),
            shadow: 0.0,
        });
    }
    sc.push(Prim::Poly {
        pts,
        fill: Paint::VGrad(look.top, look.bot),
        stroke: Some(Stroke {
            color: look.edge,
            w: (s * 0.035).max(1.2),
        }),
        shadow,
    });
}

fn gloss(sc: &mut Scene, right: &[P], cx: f32, cy: f32, s: f32, flip: bool, dark: bool) {
    // dungă de lumină pe stânga + umbră pe dreapta (efect de piesă strunjită)
    let mut l: Vec<P> = right.iter().map(|&(x, y)| (-x * 0.82, y)).collect();
    let inner: Vec<P> = right.iter().rev().map(|&(x, y)| (-x * 0.5, y)).collect();
    l.extend(inner);
    let a = if dark { 46 } else { 105 };
    sc.push(Prim::Poly {
        pts: xf(&l, cx, cy, s, flip),
        fill: Paint::Solid(Color(255, 255, 255, a)),
        stroke: None,
        shadow: 0.0,
    });
    let mut r: Vec<P> = right.iter().map(|&(x, y)| (x * 0.97, y)).collect();
    let inner: Vec<P> = right.iter().rev().map(|&(x, y)| (x * 0.66, y)).collect();
    r.extend(inner);
    sc.push(Prim::Poly {
        pts: xf(&r, cx, cy, s, flip),
        fill: Paint::Solid(Color(0, 0, 0, if dark { 70 } else { 34 })),
        stroke: None,
        shadow: 0.0,
    });
}

// ───────── profiluri (jumătatea dreaptă, sus → jos) ─────────

fn base_tail() -> Vec<P> {
    vec![(0.26, 0.30), (0.33, 0.34), (0.33, 0.44), (0.0, 0.44)]
}

fn pawn_profile() -> Vec<P> {
    let mut v = arc_pts(0.0, -0.25, 0.135, -90.0, 50.0, 8);
    v.extend([
        (0.06, -0.11),
        (0.11, -0.075),
        (0.175, -0.06),
        (0.175, -0.015),
        (0.11, 0.0),
        (0.14, 0.10),
        (0.21, 0.24),
    ]);
    v.extend(base_tail());
    chaikin(&v, 2)
}

fn rook_profile() -> Vec<P> {
    vec![
        (0.0, -0.41),
        (0.075, -0.41),
        (0.075, -0.33),
        (0.145, -0.33),
        (0.145, -0.41),
        (0.225, -0.41),
        (0.225, -0.25),
        (0.175, -0.2),
        (0.175, 0.19),
        (0.245, 0.25),
        (0.245, 0.30),
        (0.33, 0.33),
        (0.33, 0.44),
        (0.0, 0.44),
    ]
}

fn bishop_profile() -> Vec<P> {
    let mut v = arc_pts(0.0, -0.405, 0.05, -90.0, 20.0, 5);
    v.extend([
        (0.06, -0.36),
        (0.13, -0.28),
        (0.16, -0.17),
        (0.13, -0.09),
        (0.075, -0.06),
        (0.16, -0.045),
        (0.16, -0.005),
        (0.09, 0.015),
        (0.12, 0.11),
        (0.2, 0.24),
    ]);
    v.extend(base_tail());
    chaikin(&v, 2)
}

fn queen_profile() -> Vec<P> {
    // coroană cu trei vârfuri pe jumătate (cel din mijloc e axa); pe vârfuri se adaugă bile
    let mut v = vec![(0.0, -0.44)];
    v.extend([
        (0.05, -0.43),
        (0.065, -0.31),
        (0.12, -0.42),
        (0.145, -0.40),
        (0.165, -0.28),
        (0.235, -0.35),
        (0.25, -0.31),
        (0.215, -0.16),
        (0.15, -0.10),
        (0.16, -0.05),
        (0.09, 0.0),
        (0.12, 0.11),
        (0.21, 0.24),
    ]);
    v.extend(base_tail());
    v
}

fn king_profile() -> Vec<P> {
    let mut v = vec![
        (0.0, -0.30),
        (0.10, -0.29),
        (0.17, -0.22),
        (0.19, -0.13),
        (0.13, -0.08),
        (0.17, -0.05),
        (0.17, -0.01),
        (0.09, 0.015),
        (0.12, 0.11),
        (0.21, 0.24),
    ];
    v.extend(base_tail());
    chaikin(&v, 2)
}

fn khon_profile() -> Vec<P> {
    // makruk: „Khon” — con trunchiat cu umăr lat
    let mut v = vec![
        (0.0, -0.40),
        (0.07, -0.36),
        (0.16, -0.22),
        (0.26, -0.02),
        (0.27, 0.10),
        (0.17, 0.17),
        (0.2, 0.24),
    ];
    v.extend(base_tail());
    chaikin(&v, 1)
}

fn met_profile() -> Vec<P> {
    // makruk: „Met” — dom scund cu inel
    let mut v = arc_pts(0.0, -0.10, 0.2, -90.0, -5.0, 8);
    v.extend([(0.21, 0.04), (0.13, 0.08), (0.13, 0.13), (0.21, 0.24)]);
    v.extend(base_tail());
    chaikin(&v, 1)
}

fn knight_path() -> Vec<P> {
    // cap de cal spre stânga: bot, frunte, ureche, coamă; de la baza stângă la cea dreaptă
    vec![
        (-0.27, 0.32),
        (-0.255, 0.16),
        (-0.15, 0.03),
        (-0.31, 0.04),
        (-0.40, -0.02),
        (-0.405, -0.115),
        (-0.30, -0.20),
        (-0.235, -0.30),
        (-0.20, -0.43),
        (-0.115, -0.34),
        (-0.05, -0.42),
        (0.04, -0.35),
        (0.17, -0.24),
        (0.27, -0.06),
        (0.30, 0.14),
        (0.27, 0.32),
    ]
}

/// Tipul piesei de șah după literă (suportă și numele din makruk / shatranj / chaturanga).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
    Khon,
    Met,
    Bia,
}

/// Silueta unei piese de șah. `white` alege paleta, `flip` oglindește calul.
#[allow(clippy::too_many_arguments)]
pub fn chess_piece(
    sc: &mut Scene,
    kind: Kind,
    white: bool,
    cx: f32,
    cy: f32,
    s: f32,
    flip: bool,
    dark_theme: bool,
) {
    let _ = dark_theme;
    piece_with(
        sc,
        kind,
        if white { WHITE } else { BLACK },
        !white,
        cx,
        cy,
        s,
        flip,
    );
}

/// Aspect pentru o piesă colorată oarecare (pioni de Ludo, de Coridor etc.).
pub fn tint_look(c: Color) -> Look {
    Look {
        top: c.lighten(0.4),
        bot: c.darken(0.28),
        edge: c.darken(0.62),
        halo: Color(0, 0, 0, 0),
    }
}

/// Siluetă cu aspect dat; `dark_p` = piesă închisă (luciu mai discret).
#[allow(clippy::too_many_arguments)]
pub fn piece_with(
    sc: &mut Scene,
    kind: Kind,
    look: Look,
    dark_p: bool,
    cx: f32,
    cy: f32,
    s: f32,
    flip: bool,
) {
    if kind == Kind::Knight {
        {
            let path = chaikin(&knight_path(), 3);
            let mut pts = path.clone();
            pts.extend([(0.33, 0.34), (0.33, 0.44), (-0.33, 0.44), (-0.33, 0.34)]);
            body(sc, xf(&pts, cx, cy, s, flip), look, s, 4.0);
            // coamă și ochi
            let mane: Vec<P> = vec![
                (-0.04, -0.38),
                (0.06, -0.33),
                (0.18, -0.22),
                (0.26, -0.05),
                (0.285, 0.14),
                (0.20, 0.10),
                (0.20, -0.05),
                (0.12, -0.17),
            ];
            sc.push(Prim::Poly {
                pts: xf(&mane, cx, cy, s, flip),
                fill: Paint::Solid(Color(0, 0, 0, if dark_p { 70 } else { 36 })),
                stroke: None,
                shadow: 0.0,
            });
            let hl: Vec<P> = vec![
                (-0.28, -0.17),
                (-0.22, -0.27),
                (-0.17, -0.36),
                (-0.16, -0.2),
                (-0.2, -0.1),
            ];
            sc.push(Prim::Poly {
                pts: xf(&hl, cx, cy, s, flip),
                fill: Paint::Solid(Color(255, 255, 255, if dark_p { 48 } else { 110 })),
                stroke: None,
                shadow: 0.0,
            });
            let ex = cx + (if flip { 0.14 } else { -0.14 }) * s;
            sc.circle(
                ex,
                cy - 0.17 * s,
                (s * 0.027).max(1.0),
                Paint::Solid(look.edge),
            );
            sc.circle(
                cx + (if flip { 0.37 } else { -0.37 }) * s,
                cy - 0.06 * s,
                (s * 0.018).max(0.8),
                Paint::Solid(look.edge),
            );
            return;
        }
    }
    let (profile, scale, y_off) = match kind {
        Kind::Pawn => (pawn_profile(), 1.0, 0.0),
        Kind::Bia => (pawn_profile(), 0.82, 0.07),
        Kind::Rook => (rook_profile(), 1.0, 0.0),
        Kind::Bishop => (bishop_profile(), 1.0, 0.0),
        Kind::Queen => (queen_profile(), 1.0, 0.0),
        Kind::King => (king_profile(), 1.0, 0.0),
        Kind::Khon => (khon_profile(), 1.0, 0.0),
        Kind::Met => (met_profile(), 1.0, 0.0),
        Kind::Knight => unreachable!(),
    };
    let (s2, cy2) = (s * scale, cy + y_off * s);
    let full = mirror(&profile);
    body(sc, xf(&full, cx, cy2, s2, false), look, s2, 4.0);
    gloss(sc, &profile, cx, cy2, s2, false, dark_p);
    let line = Stroke {
        color: look.edge,
        w: (s2 * 0.028).max(1.0),
    };
    let ln = |sc: &mut Scene, a: P, b: P| {
        sc.line(
            cx + a.0 * s2,
            cy2 + a.1 * s2,
            cx + b.0 * s2,
            cy2 + b.1 * s2,
            line.w,
            Color(line.color.0, line.color.1, line.color.2, 190),
        );
    };
    match kind {
        Kind::Rook => {
            ln(sc, (-0.175, -0.2), (0.175, -0.2));
            ln(sc, (-0.245, 0.27), (0.245, 0.27));
        }
        Kind::Pawn | Kind::Bia => ln(sc, (-0.17, -0.035), (0.17, -0.035)),
        Kind::Bishop => {
            ln(sc, (-0.03, -0.27), (0.075, -0.16));
            ln(sc, (-0.16, -0.025), (0.16, -0.025));
        }
        Kind::Queen => {
            ln(sc, (-0.16, -0.07), (0.16, -0.07));
            for (kx, ky) in [
                (-0.235f32, -0.355f32),
                (0.235, -0.355),
                (-0.135, -0.425),
                (0.135, -0.425),
                (0.0, -0.455),
            ] {
                sc.circle_s(
                    cx + kx * s2,
                    cy2 + ky * s2,
                    (s2 * 0.034).max(1.1),
                    Paint::Solid(look.top.mix(look.bot, 0.25)),
                    Stroke {
                        color: look.edge,
                        w: 0.9,
                    },
                    0.0,
                );
            }
        }
        Kind::King => {
            // cruce
            let cross: Vec<P> = vec![
                (-0.035, -0.48),
                (0.035, -0.48),
                (0.035, -0.425),
                (0.095, -0.425),
                (0.095, -0.37),
                (0.035, -0.37),
                (0.035, -0.30),
                (-0.035, -0.30),
                (-0.035, -0.37),
                (-0.095, -0.37),
                (-0.095, -0.425),
                (-0.035, -0.425),
            ];
            body(sc, xf(&cross, cx, cy2, s2, false), look, s2, 0.0);
            ln(sc, (-0.17, -0.07), (0.17, -0.07));
            ln(sc, (-0.18, -0.20), (0.18, -0.20));
        }
        Kind::Khon => ln(sc, (-0.2, 0.05), (0.2, 0.05)),
        Kind::Met => {
            ln(sc, (-0.15, 0.03), (0.15, 0.03));
            sc.circle(
                cx,
                cy2 - 0.30 * s2,
                (s2 * 0.045).max(1.2),
                Paint::Solid(look.top.mix(look.bot, 0.2)),
            );
        }
        _ => {}
    }
}

/// Literă → tip de piesă (șah clasic și variante).
pub fn kind_from_letter(c: char) -> Kind {
    match c.to_ascii_lowercase() {
        'p' => Kind::Pawn,
        'r' | 't' => Kind::Rook,
        'n' | 'h' => Kind::Knight,
        'b' => Kind::Bishop,
        'q' => Kind::Queen,
        'k' => Kind::King,
        _ => Kind::Pawn,
    }
}

/// Makruk: k=Khun m=Met b=Khon n=Ma r=Rua p=Bia.
pub fn makruk_kind(c: char) -> Kind {
    match c.to_ascii_lowercase() {
        'k' => Kind::King,
        'm' => Kind::Met,
        'b' => Kind::Khon,
        'n' => Kind::Knight,
        'r' => Kind::Rook,
        _ => Kind::Bia,
    }
}

// ───────── dame ─────────

/// Piesă de dame: disc cu caneluri concentrice; rege = coroană mică deasupra.
#[allow(clippy::too_many_arguments)]
pub fn draught(
    sc: &mut Scene,
    cx: f32,
    cy: f32,
    r: f32,
    light: bool,
    king: bool,
    st: State,
    mk: &[Color; 5],
) {
    let (top, bot, edge) = if light {
        (
            Color::hex(0xfff6dc),
            Color::hex(0xcdb98f),
            Color::hex(0x5a4824),
        )
    } else {
        (
            Color::hex(0xc8433a),
            Color::hex(0x6e1712),
            Color::hex(0x2b0907),
        )
    };
    sc.push(Prim::Circle {
        x: cx,
        y: cy + r * 0.12,
        r: r * 1.02,
        fill: Paint::Solid(Color(0, 0, 0, 60)),
        stroke: None,
        shadow: 3.0,
    });
    sc.push(Prim::Circle {
        x: cx,
        y: cy,
        r,
        fill: Paint::Radial(top, bot),
        stroke: Some(Stroke {
            color: edge,
            w: (r * 0.07).max(1.2),
        }),
        shadow: 0.0,
    });
    for (k, f) in [0.78f32, 0.56].into_iter().enumerate() {
        sc.push(Prim::Circle {
            x: cx,
            y: cy,
            r: r * f,
            fill: Paint::None,
            stroke: Some(Stroke {
                color: if k == 0 {
                    Color(255, 255, 255, 90)
                } else {
                    Color(0, 0, 0, 55)
                },
                w: (r * 0.06).max(1.0),
            }),
            shadow: 0.0,
        });
    }
    if king {
        crown(
            sc,
            cx,
            cy,
            r * 0.62,
            if light {
                Color::hex(0xb8892c)
            } else {
                Color::hex(0xf1c75a)
            },
            edge,
        );
    }
    ring_state(sc, cx, cy, r, st, mk);
}

pub fn crown(sc: &mut Scene, cx: f32, cy: f32, r: f32, fill: Color, edge: Color) {
    let pts: Vec<P> = vec![
        (-0.8, 0.5),
        (-0.9, -0.5),
        (-0.4, 0.0),
        (0.0, -0.75),
        (0.4, 0.0),
        (0.9, -0.5),
        (0.8, 0.5),
    ];
    let pts = xf(&pts, cx, cy + r * 0.05, r * 0.62, false);
    sc.push(Prim::Poly {
        pts,
        fill: Paint::VGrad(fill.lighten(0.3), fill),
        stroke: Some(Stroke {
            color: edge,
            w: 1.0,
        }),
        shadow: 0.0,
    });
}

pub fn ring_state(sc: &mut Scene, cx: f32, cy: f32, r: f32, st: State, mk: &[Color; 5]) {
    let (col, w, ex) = match st {
        State::Hint => (mk[0], 2.6, 3.0),
        State::Selected => (mk[1], 3.4, 3.5),
        State::Last => (mk[2], 2.6, 3.0),
        _ => return,
    };
    sc.push(Prim::Circle {
        x: cx,
        y: cy,
        r: r + ex,
        fill: Paint::None,
        stroke: Some(Stroke { color: col, w }),
        shadow: 0.0,
    });
}

// ───────── pietre (Go, Gomoku, Konane, Reversi) ─────────

/// Piatră lucioasă (neagră / albă).
pub fn stone(sc: &mut Scene, cx: f32, cy: f32, r: f32, black: bool) {
    let (hi, lo, edge) = if black {
        (
            Color::hex(0x6d6d72),
            Color::hex(0x0b0b0e),
            Color::hex(0x000000),
        )
    } else {
        (
            Color::hex(0xffffff),
            Color::hex(0xc9c2b0),
            Color::hex(0x6e6652),
        )
    };
    sc.push(Prim::Circle {
        x: cx + r * 0.08,
        y: cy + r * 0.14,
        r,
        fill: Paint::Solid(Color(0, 0, 0, 70)),
        stroke: None,
        shadow: 3.0,
    });
    sc.push(Prim::Circle {
        x: cx,
        y: cy,
        r,
        fill: Paint::Radial(hi, lo),
        stroke: Some(Stroke {
            color: edge.a(150),
            w: 0.9,
        }),
        shadow: 0.0,
    });
}

// ───────── shogi ─────────

/// Dală pentagonală de shogi; `gote` = vârful în jos. `rank` 0..=5 controlează mărimea.
#[allow(clippy::too_many_arguments)]
pub fn shogi_tile(
    sc: &mut Scene,
    cx: f32,
    cy: f32,
    s: f32,
    gote: bool,
    letter: &str,
    promoted: bool,
    rank: usize,
    st: State,
    mk: &[Color; 5],
) {
    let k = [1.0f32, 0.96, 0.93, 0.9, 0.86, 0.82][rank.min(5)];
    let s = s * k;
    let pts: Vec<P> = vec![
        (0.0, -0.46),
        (0.26, -0.31),
        (0.37, 0.44),
        (-0.37, 0.44),
        (-0.26, -0.31),
    ];
    let pts: Vec<P> = if gote {
        pts.iter().map(|&(x, y)| (-x, -y)).collect()
    } else {
        pts
    };
    let outer = xf(&pts, cx, cy, s, false);
    sc.push(Prim::Poly {
        pts: outer,
        fill: Paint::VGrad(Color::hex(0xf7e5b6), Color::hex(0xd8b26a)),
        stroke: Some(Stroke {
            color: Color::hex(0x5a3b15),
            w: (s * 0.035).max(1.1),
        }),
        shadow: 3.0,
    });
    let inner: Vec<P> = pts
        .iter()
        .map(|&(x, y)| (x * 0.8, y * 0.8 + if gote { -0.02 } else { 0.02 }))
        .collect();
    sc.push(Prim::Poly {
        pts: xf(&inner, cx, cy, s, false),
        fill: Paint::None,
        stroke: Some(Stroke {
            color: Color(90, 59, 21, 90),
            w: (s * 0.02).max(0.8),
        }),
        shadow: 0.0,
    });
    let ink = if promoted {
        Color::hex(0xb3261e)
    } else {
        Color::hex(0x2a1d0c)
    };
    let txt = if promoted {
        format!("+{letter}")
    } else {
        letter.to_string()
    };
    let size = if promoted { s * 0.38 } else { s * 0.5 };
    sc.text(
        cx,
        cy + if gote { -0.03 } else { 0.05 } * s,
        &txt,
        size,
        ink,
        Align::Center,
        true,
    );
    state_poly(sc, &pts, cx, cy, s, st, mk);
}

fn state_poly(sc: &mut Scene, pts: &[P], cx: f32, cy: f32, s: f32, st: State, mk: &[Color; 5]) {
    let (col, w) = match st {
        State::Hint => (mk[0], 2.6),
        State::Selected => (mk[1], 3.4),
        State::Last => (mk[2], 2.6),
        _ => return,
    };
    let big: Vec<P> = pts.iter().map(|&(x, y)| (x * 1.12, y * 1.1)).collect();
    sc.push(Prim::Poly {
        pts: xf(&big, cx, cy, s, false),
        fill: Paint::None,
        stroke: Some(Stroke { color: col, w }),
        shadow: 0.0,
    });
}

// ───────── xiangqi / janggi ─────────

/// Piesă rotundă de xiangqi: disc de lemn, inel dublu și litera în culoarea taberei.
pub fn xiangqi_piece(
    sc: &mut Scene,
    cx: f32,
    cy: f32,
    r: f32,
    red: bool,
    letter: &str,
    st: State,
    mk: &[Color; 5],
) {
    let ink = if red {
        Color::hex(0xb3261e)
    } else {
        Color::hex(0x1d1812)
    };
    sc.push(Prim::Circle {
        x: cx,
        y: cy + r * 0.12,
        r: r * 1.02,
        fill: Paint::Solid(Color(0, 0, 0, 70)),
        stroke: None,
        shadow: 3.0,
    });
    sc.push(Prim::Circle {
        x: cx,
        y: cy,
        r,
        fill: Paint::Radial(Color::hex(0xfff0cf), Color::hex(0xcfa66a)),
        stroke: Some(Stroke {
            color: Color::hex(0x4a3216),
            w: (r * 0.07).max(1.2),
        }),
        shadow: 0.0,
    });
    sc.push(Prim::Circle {
        x: cx,
        y: cy,
        r: r * 0.83,
        fill: Paint::None,
        stroke: Some(Stroke {
            color: ink,
            w: (r * 0.07).max(1.1),
        }),
        shadow: 0.0,
    });
    sc.push(Prim::Circle {
        x: cx,
        y: cy,
        r: r * 0.74,
        fill: Paint::None,
        stroke: Some(Stroke {
            color: ink.a(120),
            w: (r * 0.03).max(0.7),
        }),
        shadow: 0.0,
    });
    sc.text(
        cx,
        cy + r * 0.03,
        letter,
        r * 1.05,
        ink,
        Align::Center,
        true,
    );
    ring_state(sc, cx, cy, r, st, mk);
}

/// Piesă octogonală de janggi; mărimea după rang (rege cel mai mare).
#[allow(clippy::too_many_arguments)]
pub fn janggi_piece(
    sc: &mut Scene,
    cx: f32,
    cy: f32,
    r: f32,
    cho: bool,
    letter: &str,
    rank: usize,
    st: State,
    mk: &[Color; 5],
) {
    let k = [1.0f32, 0.92, 0.84, 0.78, 0.7][rank.min(4)];
    let r = r * k;
    let ink = if cho {
        Color::hex(0x1f5f4a)
    } else {
        Color::hex(0xb3261e)
    };
    let oct = |rr: f32| -> Vec<P> {
        (0..8)
            .map(|i| {
                let a = (45.0 * i as f32 + 22.5).to_radians();
                (cx + a.cos() * rr, cy + a.sin() * rr)
            })
            .collect()
    };
    sc.push(Prim::Poly {
        pts: oct(r),
        fill: Paint::VGrad(Color::hex(0xfff0cf), Color::hex(0xcba264)),
        stroke: Some(Stroke {
            color: Color::hex(0x4a3216),
            w: (r * 0.07).max(1.2),
        }),
        shadow: 3.0,
    });
    sc.push(Prim::Poly {
        pts: oct(r * 0.8),
        fill: Paint::None,
        stroke: Some(Stroke {
            color: ink,
            w: (r * 0.07).max(1.1),
        }),
        shadow: 0.0,
    });
    sc.text(cx, cy + r * 0.03, letter, r * 1.0, ink, Align::Center, true);
    ring_state(sc, cx, cy, r, st, mk);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_are_sane() {
        for p in [
            pawn_profile(),
            rook_profile(),
            bishop_profile(),
            queen_profile(),
            king_profile(),
            khon_profile(),
            met_profile(),
        ] {
            assert!(p.len() > 5);
            for (x, y) in &p {
                assert!(
                    *x >= -1e-4 && *x <= 0.5 && *y >= -0.5 && *y <= 0.5,
                    "{x} {y}"
                );
            }
        }
        for (x, y) in chaikin(&knight_path(), 3) {
            assert!(x.abs() <= 0.5 && y.abs() <= 0.5);
        }
    }

    #[test]
    fn mirror_is_symmetric() {
        let m = mirror(&rook_profile());
        let minx = m.iter().map(|p| p.0).fold(1.0, f32::min);
        let maxx = m.iter().map(|p| p.0).fold(-1.0, f32::max);
        assert!((minx + maxx).abs() < 1e-4);
    }
}
