//! Table speciale: Ludo / Pachisi (pistă în ring), Puncte și căsuțe, Rotire (4 cadrane),
//! Coridor (ziduri), Drum (stive), Trei-pierde (hexagon) și Nim (bețe).
use crate::board::{self, Board, Cell, Extra, Kind};
use crate::layout::{Cv, M};
use crate::layout_board::*;
use crate::markers;
use crate::pieces::{self as pc, Kind as PK};
use crate::scene::*;

pub fn draw(cv: &mut Cv, b: &Board) {
    match b.kind {
        Kind::Ludo | Kind::Pachisi => race(cv, b),
        Kind::Puncte => puncte(cv, b),
        Kind::Rotire => rotire(cv, b),
        Kind::Coridor => coridor(cv, b),
        Kind::Drum => drum(cv, b),
        Kind::Tripierd => tripierd(cv, b),
        Kind::Nim => nim(cv, b),
        _ => {}
    }
}

/// Liniile de sub tablă (restul textului), după joc.
pub fn footer(kind: Kind, render: &str) -> String {
    let lines: Vec<&str> = render.lines().collect();
    let keep = |from: usize, skip: &dyn Fn(&str) -> bool| -> Vec<String> {
        lines[from.min(lines.len())..]
            .iter()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !skip(l))
            .map(str::to_string)
            .collect()
    };
    let is_board = |l: &str| {
        let t = l.trim();
        let toks: Vec<&str> = t.split_whitespace().collect();
        t.starts_with('|')
            || t.starts_with('+')
            || t.starts_with('~')
            || (toks.len() >= 5 && toks.iter().all(|x| x.chars().count() == 1))
            || (toks
                .first()
                .map(|f| f.parse::<u32>().is_ok())
                .unwrap_or(false)
                && toks.len() >= 2)
    };
    let after_board = || {
        lines
            .iter()
            .rposition(|l| is_board(l))
            .map(|i| i + 1)
            .unwrap_or(0)
    };
    let v: Vec<String> = match kind {
        Kind::Nim => keep(0, &|l| {
            l.split_once(':')
                .is_some_and(|(a, _)| a.chars().count() == 1)
        }),
        Kind::Ludo | Kind::Pachisi => {
            return keep(0, &|l| {
                l.starts_with(markers::RACE_TRACK)
                    || l.contains("pista de ")
                    || l.starts_with(markers::RACE_LEGEND)
                    || l.chars().next().is_some_and(|c| c.is_ascii_digit())
            })
            .into_iter()
            .map(|l| bracket_list(&l))
            .collect::<Vec<_>>()
            .join("\n")
        }
        Kind::Puncte => keep(after_board(), &|_| false),
        Kind::Shogi => keep(after_board(), &|l| {
            l.starts_with(markers::SHOGI_SENTE) || l.starts_with(markers::SHOGI_GOTE)
        }),
        _ => keep(after_board(), &|_| false),
    };
    v.join("\n")
}

/// `progres piese [44, 14]` → `progres piese (44·14)` (virgulele ar fi tăiat lista în butoane).
fn bracket_list(l: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    let mut it = l.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '[' => {
                inside = true;
                out.push('(');
            }
            ']' => {
                inside = false;
                out.push(')');
            }
            ',' if inside => {
                if it.peek() == Some(&' ') {
                    it.next();
                }
                out.push('·');
            }
            _ => out.push(c),
        }
    }
    out
}

fn p1c(cv: &Cv) -> Color {
    if cv.cx.th.dark {
        Color::hex(0xe5655a)
    } else {
        Color::hex(0xc9352b)
    }
}

fn p2c(cv: &Cv) -> Color {
    if cv.cx.th.dark {
        Color::hex(0x6f9be3)
    } else {
        Color::hex(0x2f62c9)
    }
}

// ───────────────────────── Ludo / Pachisi ─────────────────────────

fn race(cv: &mut Cv, b: &Board) {
    let Extra::Race {
        ring,
        home,
        goal,
        safe,
        roll,
    } = b.extra.clone()
    else {
        return;
    };
    let w = board::race_w(ring);
    let g = geo(cv, w, w, 10.0, 46.0);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let cs = g.cs;
    board_frame(cv, &g, p.sq_a.mix(Color::hex(0xe9d3a0), 0.5));
    let cols = [p1c(cv), p2c(cv)];
    let tile = |cv: &mut Cv, c: usize, r: usize, fill: Color| {
        let (x, y) = g.tl(c, r);
        cv.sc.push(Prim::Rect {
            x: x + cs * 0.05,
            y: y + cs * 0.05,
            w: cs * 0.9,
            h: cs * 0.9,
            r: cs * 0.14,
            fill: Paint::VGrad(fill.lighten(0.12), fill.darken(0.06)),
            stroke: Some(Stroke {
                color: p.frame.a(150),
                w: 1.0,
            }),
            shadow: 0.0,
        });
    };
    let base_tile = if th.dark {
        Color::hex(0xcdbf9f)
    } else {
        Color::hex(0xfdf3d6)
    };
    // bazele (sub pistă): dreptunghi rotunjit colorat + 4 locașuri
    for (pl, col) in cols.iter().enumerate() {
        let r0 = g.c_of(board::race_pos(ring, home, goal, pl, 0, 0));
        let r3 = g.c_of(board::race_pos(ring, home, goal, pl, 0, 3));
        let (x0, y0) = (r0.0.min(r3.0) - cs * 0.55, r0.1.min(r3.1) - cs * 0.55);
        let (x1, y1) = (r0.0.max(r3.0) + cs * 0.55, r0.1.max(r3.1) + cs * 0.55);
        cv.sc.push(Prim::Rect {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
            r: cs * 0.3,
            fill: Paint::VGrad(col.a(110), col.a(70)),
            stroke: Some(Stroke {
                color: col.a(190),
                w: 1.6,
            }),
            shadow: 0.0,
        });
        for slot in 0..4 {
            let (sx, sy) = g.c_of(board::race_pos(ring, home, goal, pl, 0, slot));
            cv.sc.circle_s(
                sx,
                sy,
                cs * 0.34,
                Paint::Radial(col.darken(0.45).a(150), col.a(60)),
                Stroke {
                    color: col.a(200),
                    w: 1.0,
                },
                0.0,
            );
        }
    }
    for sq in 0..ring {
        let (c, r) = board::ring_xy(ring, sq);
        let mut fill = base_tile;
        if sq == 0 {
            fill = cols[0].mix(base_tile, 0.35);
        } else if sq == ring / 2 {
            fill = cols[1].mix(base_tile, 0.35);
        }
        tile(cv, c, r, fill);
        if safe > 0 && sq % safe == 0 {
            let (x, y) = g.c(c, r);
            cv.sc.push(Prim::Token {
                x,
                y,
                r: cs * 0.26,
                shape: TokenShape::Star(5),
                color: th.gold,
                glyph: String::new(),
                state: State::Normal,
            });
        }
        if sq == 0 || sq == ring / 2 {
            let (c0, r0) = g.c(c, r);
            // săgeată de start
            cv.sc.circle_s(
                c0,
                r0,
                cs * 0.2,
                Paint::None,
                Stroke {
                    color: Color(255, 255, 255, 190),
                    w: 2.0,
                },
                0.0,
            );
        }
    }
    // culoarele de acasă + centru
    for (pl, col) in cols.iter().enumerate() {
        for k in 1..=home as u32 + 1 {
            let q = (goal as usize - home - 1) as u32 + k;
            let (c, r) = board::race_pos(ring, home, goal, pl, q, 0);
            tile(
                cv,
                c,
                r,
                col.mix(base_tile, if q == goal { 0.1 } else { 0.55 }),
            );
            if q == goal {
                let (x, y) = g.c(c, r);
                cv.sc.circle_s(
                    x,
                    y,
                    cs * 0.32,
                    Paint::None,
                    Stroke {
                        color: Color(255, 255, 255, 230),
                        w: 2.2,
                    },
                    0.0,
                );
                cv.sc.circle_s(
                    x,
                    y,
                    cs * 0.16,
                    Paint::None,
                    Stroke {
                        color: Color(255, 255, 255, 230),
                        w: 2.2,
                    },
                    0.0,
                );
            }
        }
    }
    // zarul / cauri în centru
    if let Some(r) = roll {
        let (x, y) = (g.ox + w as f32 * cs / 2.0, g.oy + w as f32 * cs / 2.0);
        if b.kind == Kind::Ludo && (1..=6).contains(&r) {
            cv.sc.push(Prim::Die {
                x: x - cs * 0.8,
                y: y - cs * 0.8,
                size: cs * 1.6,
                value: r as u8,
                state: State::Normal,
                tint: Color::hex(0xfffaf0),
            });
        } else {
            cv.sc.circle_s(
                x,
                y,
                cs * 0.75,
                Paint::Radial(Color::hex(0xfff6dc), Color::hex(0xd9bd85)),
                Stroke {
                    color: p.frame,
                    w: 1.6,
                },
                4.0,
            );
            cv.sc.text(
                x,
                y - cs * 0.05,
                &r.to_string(),
                cs * 0.7,
                Color::hex(0x231c12),
                Align::Center,
                true,
            );
            cv.sc.text(
                x,
                y + cs * 0.45,
                if b.kind == Kind::Ludo { "zar" } else { "cauri" },
                cs * 0.2,
                Color::hex(0x6b4a1a),
                Align::Center,
                false,
            );
        }
    }
    // piese
    let mut seen: Vec<(usize, usize, usize)> = Vec::new();
    for c in &b.cells {
        let k = seen.iter().filter(|s| s.0 == c.col && s.1 == c.row).count();
        seen.push((c.col, c.row, k));
        let (bx, by) = g.c(c.col, c.row);
        let (x, y) = (bx + k as f32 * cs * 0.15, by - k as f32 * cs * 0.1);
        let col = if c.ch == 'X' { cols[0] } else { cols[1] };
        let st = stt(cv, &c.name);
        pc::piece_with(
            &mut cv.sc,
            PK::Pawn,
            pc::tint_look(col),
            false,
            x,
            y - cs * 0.04,
            cs * 0.92,
            false,
        );
        if c.num > 0 && (c.num as u32) < goal {
            cv.sc.text(
                x,
                y + cs * 0.1,
                &c.num.to_string(),
                cs * 0.24,
                Color(255, 255, 255, 245),
                Align::Center,
                true,
            );
        }
        if st != State::Normal {
            pt_marks(cv, x, y, cs * 0.34, st, true);
        }
        if !c.name.contains(':') {
            hit_circle(cv, x, y, cs * 0.4, &c.name);
        }
    }
    finish(cv, &g);
}

impl Geo {
    /// Centrul pătratului dat ca `(col, rând)`.
    pub fn c_of(&self, cr: (usize, usize)) -> (f32, f32) {
        self.c(cr.0, cr.1)
    }
}

// ───────────────────────── Puncte și căsuțe ─────────────────────────

fn puncte(cv: &mut Cv, b: &Board) {
    let d = b.cols.div_ceil(2);
    let g = geo(cv, d, d, 16.0, 70.0);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let paper = if th.dark {
        Color::hex(0x3a3426)
    } else {
        Color::hex(0xf8f1de)
    };
    board_frame(cv, &g, paper);
    let pt = |c: usize, r: usize| g.c(c, r);
    let ink = if th.dark {
        Color::hex(0xe8dfc8)
    } else {
        Color::hex(0x2a2118)
    };
    let (cx_, cy_) = (p1c(cv).mix(Color::hex(0x3b5f9e), 0.5), th.gold);
    // căsuțe
    for c in b.cells.iter().filter(|c| c.col % 2 == 1 && c.row % 2 == 1) {
        if c.ch != 'X' && c.ch != 'O' {
            continue;
        }
        let (pc_, pr) = (c.col / 2, c.row / 2);
        let (x0, y0) = pt(pc_, pr);
        let (x1, y1) = pt(pc_ + 1, pr + 1);
        let col = if c.ch == 'X' { cx_ } else { cy_ };
        cv.sc.push(Prim::Rect {
            x: x0 + 3.0,
            y: y0 + 3.0,
            w: x1 - x0 - 6.0,
            h: y1 - y0 - 6.0,
            r: g.cs * 0.1,
            fill: Paint::VGrad(col.lighten(0.25).a(210), col.a(190)),
            stroke: None,
            shadow: 0.0,
        });
        cv.sc.text(
            (x0 + x1) / 2.0,
            (y0 + y1) / 2.0,
            &c.ch.to_string(),
            g.cs * 0.42,
            Color(255, 255, 255, 235),
            Align::Center,
            true,
        );
    }
    let lw = (g.cs * 0.1).clamp(3.0, 7.0);
    for c in b
        .cells
        .iter()
        .filter(|c| (c.col % 2 == 1) != (c.row % 2 == 1))
    {
        let horiz = c.col % 2 == 1;
        let (pc_, pr) = (c.col / 2, c.row / 2);
        let (x0, y0) = pt(pc_, pr);
        let (x1, y1) = if horiz {
            pt(pc_ + 1, pr)
        } else {
            pt(pc_, pr + 1)
        };
        let st = stt(cv, &c.name);
        let drawn = c.ch == '-' || c.ch == '|';
        if drawn {
            let col = if st == State::Last { th.last } else { ink };
            cv.sc.line(x0, y0, x1, y1, lw, col);
        } else {
            let hint = st == State::Hint;
            cv.sc.push(Prim::Line {
                x1: x0,
                y1: y0,
                x2: x1,
                y2: y1,
                w: 1.6,
                color: if hint { th.hint } else { p.dim.a(75) },
                dash: true,
            });
            if cv.cx.union.contains(&c.name) {
                let (hx, hy, hw, hh) = if horiz {
                    (
                        x0 + g.cs * 0.14,
                        y0 - g.cs * 0.22,
                        x1 - x0 - g.cs * 0.28,
                        g.cs * 0.44,
                    )
                } else {
                    (
                        x0 - g.cs * 0.22,
                        y0 + g.cs * 0.14,
                        g.cs * 0.44,
                        y1 - y0 - g.cs * 0.28,
                    )
                };
                hit_rect(cv, hx, hy, hw, hh, &c.name);
            }
        }
    }
    for r in 0..d {
        for c in 0..d {
            let (x, y) = pt(c, r);
            cv.sc.circle_s(
                x,
                y,
                (g.cs * 0.085).max(3.0),
                Paint::Solid(ink),
                Stroke {
                    color: paper,
                    w: 1.0,
                },
                0.0,
            );
        }
    }
    finish(cv, &g);
}

// ───────────────────────── Rotire ─────────────────────────

fn rot_arrow(cv: &mut Cv, x: f32, y: f32, r: f32, cw: bool, col: Color) {
    let (a0, a1) = if cw {
        (-210.0f32, 40.0f32)
    } else {
        (-330.0, -80.0)
    };
    let (s, e) = if cw { (a0, a1) } else { (a1, a0) };
    let pts = pc::arc_pts(x, y, r, s, e, 14);
    for w in pts.windows(2) {
        cv.sc
            .line(w[0].0, w[0].1, w[1].0, w[1].1, (r * 0.28).max(2.0), col);
    }
    // vârf de săgeată la capătul în sensul de rotație
    let (tip, ang) = if cw {
        (
            pts[pts.len() - 1],
            e.to_radians() + std::f32::consts::FRAC_PI_2,
        )
    } else {
        (pts[0], s.to_radians() - std::f32::consts::FRAC_PI_2)
    };
    let (ca, sa) = (ang.cos(), ang.sin());
    let h = r * 0.62;
    let pl = |u: f32, v: f32| (tip.0 + ca * u - sa * v, tip.1 + sa * u + ca * v);
    cv.sc.push(Prim::Poly {
        pts: vec![pl(h, 0.0), pl(-h * 0.2, h * 0.65), pl(-h * 0.2, -h * 0.65)],
        fill: Paint::Solid(col),
        stroke: None,
        shadow: 0.0,
    });
}

fn rotire(cv: &mut Cv, b: &Board) {
    let g = geo(cv, 8, 8, 14.0, 52.0);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    board_frame(cv, &g, p.sq_a.mix(Color::hex(0xdcb06a), 0.5));
    let tile = if th.dark {
        Color::hex(0x7a5530)
    } else {
        Color::hex(0xd6a468)
    };
    for (qc, qr) in [(1usize, 1usize), (4, 1), (1, 4), (4, 4)] {
        let (x, y) = g.tl(qc, qr);
        cv.sc.push(Prim::Rect {
            x: x + 2.0,
            y: y + 2.0,
            w: 3.0 * g.cs - 4.0,
            h: 3.0 * g.cs - 4.0,
            r: g.cs * 0.2,
            fill: Paint::VGrad(tile.lighten(0.14), tile.darken(0.1)),
            stroke: Some(Stroke {
                color: p.frame.darken(0.3).a(220),
                w: 1.4,
            }),
            shadow: 5.0,
        });
    }
    let red = Color::hex(0xd9382c);
    let ivory = Color::hex(0xfaf3e0);
    for c in b
        .cells
        .iter()
        .filter(|c| c.name.len() == 2 && c.row >= 1 && c.row <= 6 && !c.name.starts_with('q'))
    {
        let (x, y) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        cv.sc.push(Prim::Circle {
            x,
            y,
            r: g.cs * 0.4,
            fill: Paint::Radial(tile.darken(0.5), tile.darken(0.22)),
            stroke: Some(Stroke {
                color: Color(255, 255, 255, 45),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        match c.ch {
            'X' | 'O' => {
                let (hi, lo) = if c.ch == 'X' {
                    (Color::hex(0xff9d8e), red.darken(0.45))
                } else {
                    (Color::hex(0xffffff), Color::hex(0xc9bea0))
                };
                cv.sc.push(Prim::Circle {
                    x,
                    y,
                    r: g.cs * 0.34,
                    fill: Paint::Radial(hi, lo),
                    stroke: Some(Stroke {
                        color: lo.darken(0.5).a(200),
                        w: 1.0,
                    }),
                    shadow: 3.0,
                });
                if st == State::Last {
                    cv.sc.circle_s(
                        x,
                        y,
                        g.cs * 0.14,
                        Paint::None,
                        Stroke {
                            color: th.last,
                            w: 2.4,
                        },
                        0.0,
                    );
                }
                if st == State::Selected || st == State::Hint {
                    pt_marks(cv, x, y, g.cs * 0.34, st, true);
                }
            }
            _ => pt_marks(
                cv,
                x,
                y,
                g.cs * 0.4,
                if st == State::Hint { st } else { State::Normal },
                false,
            ),
        }
        let (tx, ty) = g.tl(c.col, c.row);
        hit_rect(cv, tx, ty, g.cs, g.cs, &c.name);
    }
    let _ = ivory;
    for c in b.cells.iter().filter(|c| c.name.starts_with('q')) {
        let (x, y) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        let on = cv.cx.union.contains(&c.name);
        let col = if st == State::Hint {
            th.hint
        } else if on {
            p.ink
        } else {
            p.dim.a(110)
        };
        cv.sc.push(Prim::Circle {
            x,
            y,
            r: g.cs * 0.4,
            fill: Paint::VGrad(p.panel.lighten(0.1), p.panel.darken(0.06)),
            stroke: Some(Stroke {
                color: if st == State::Hint {
                    th.hint
                } else {
                    p.frame.a(180)
                },
                w: if st == State::Hint { 2.6 } else { 1.2 },
            }),
            shadow: 2.0,
        });
        rot_arrow(cv, x, y, g.cs * 0.2, c.name.ends_with('d'), col);
        hit_circle(cv, x, y, g.cs * 0.42, &c.name);
    }
    let cells: Vec<Cell> = b
        .cells
        .iter()
        .filter(|c| c.name.len() == 2 && c.row >= 1 && c.row <= 6 && !c.name.starts_with('q'))
        .cloned()
        .collect();
    coords(cv, &g, &cells, false);
    finish(cv, &g);
}

// ───────────────────────── Coridor ─────────────────────────

fn coridor(cv: &mut Cv, b: &Board) {
    let Extra::Walls { h, v, .. } = b.extra.clone() else {
        return;
    };
    let avail = cv.w - 2.0 * M - 40.0;
    let sq_target = (avail / 10.9).clamp(20.0, 46.0);
    let gp = sq_target * 0.24;
    let pitch = sq_target + gp;
    let n = 9usize;
    let fm = 18.0;
    let bw = n as f32 * pitch + 2.0 * fm;
    let g = Geo {
        ox: (cv.w - bw) / 2.0 + fm,
        oy: cv.y + 2.0 + fm,
        cs: pitch,
        cols: n,
        rows: n,
        fx: (cv.w - bw) / 2.0,
        fy: cv.y + 2.0,
        bw,
        bh: n as f32 * pitch + 2.0 * fm,
    };
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let surf = p
        .sq_a
        .mix(Color::hex(0x7da05a), 0.35)
        .darken(if th.dark { 0.0 } else { 0.1 });
    board_frame(cv, &g, surf);
    let sq = sq_target;
    let tile = if th.dark {
        Color::hex(0x8e7a52)
    } else {
        Color::hex(0xf2e4bc)
    };
    let (c1, c2) = (p1c(cv), p2c(cv));
    // pătrate
    for c in b.cells.iter().filter(|c| c.col % 2 == 0 && c.row % 2 == 0) {
        let (gx, gy) = (c.col / 2, c.row / 2);
        let (x, y) = g.c(gx, gy);
        let goal_tint = if gy == 0 {
            Some(c1)
        } else if gy == n - 1 {
            Some(c2)
        } else {
            None
        };
        let fill = goal_tint.map(|t| tile.mix(t, 0.28)).unwrap_or(tile);
        cv.sc.push(Prim::Rect {
            x: x - sq / 2.0,
            y: y - sq / 2.0,
            w: sq,
            h: sq,
            r: sq * 0.14,
            fill: Paint::VGrad(fill.lighten(0.1), fill.darken(0.08)),
            stroke: Some(Stroke {
                color: p.frame.darken(0.2).a(150),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        let st = stt(cv, &c.name);
        if st == State::Last {
            cv.sc.rect(
                x - sq / 2.0,
                y - sq / 2.0,
                sq,
                sq,
                sq * 0.14,
                Paint::Solid(th.last.a(110)),
            );
        }
    }
    // ziduri puse
    let wall_col = if th.dark {
        Color::hex(0xd9b36a)
    } else {
        Color::hex(0x6b3f17)
    };
    let t = gp * 0.92;
    for &(x, y) in &h {
        let cx = g.ox + (x as f32 + 1.0) * pitch;
        let cy = g.oy + (8.0 - y as f32) * pitch;
        wall(
            cv,
            cx - pitch + gp * 0.2,
            cy - t / 2.0,
            2.0 * pitch - gp * 0.4,
            t,
            wall_col,
        );
    }
    for &(x, y) in &v {
        let cx = g.ox + (x as f32 + 1.0) * pitch;
        let cy = g.oy + (8.0 - y as f32) * pitch;
        wall(
            cv,
            cx - t / 2.0,
            cy - pitch + gp * 0.2,
            t,
            2.0 * pitch - gp * 0.4,
            wall_col,
        );
    }
    // pioni
    for c in b
        .cells
        .iter()
        .filter(|c| c.col % 2 == 0 && c.row % 2 == 0 && (c.ch == 'X' || c.ch == 'O'))
    {
        let (x, y) = g.c(c.col / 2, c.row / 2);
        let look = pc::tint_look(if c.ch == 'X' { c1 } else { c2 });
        pc::piece_with(&mut cv.sc, PK::Pawn, look, false, x, y, sq * 1.0, false);
    }
    // zone clicabile: pătrate, apoi sloturile de zid (au prioritate)
    for c in b.cells.iter().filter(|c| c.col % 2 == 0 && c.row % 2 == 0) {
        let (x, y) = g.c(c.col / 2, c.row / 2);
        let st = stt(cv, &c.name);
        if st == State::Hint {
            cv.sc.circle(x, y, sq * 0.14, Paint::Solid(th.hint.a(230)));
            cv.sc.circle_s(
                x,
                y,
                sq * 0.28,
                Paint::None,
                Stroke {
                    color: th.hint.a(110),
                    w: 1.5,
                },
                0.0,
            );
        }
        hit_rect(cv, x - sq / 2.0, y - sq / 2.0, sq, sq, &c.name);
    }
    for c in b.cells.iter().filter(|c| c.name.starts_with("w-")) {
        let ix = (c.col - 1) / 2;
        let iy = (c.row - 1) / 2;
        let (cx, cy) = (
            g.ox + (ix as f32 + 1.0) * pitch,
            g.oy + (iy as f32 + 1.0) * pitch,
        );
        let st = stt(cv, &c.name);
        if cv.cx.union.contains(&c.name) {
            let col = if st == State::Hint {
                th.hint
            } else {
                th.accent2.a(190)
            };
            cv.sc.push(Prim::Poly {
                pts: vec![
                    (cx, cy - gp * 0.7),
                    (cx + gp * 0.7, cy),
                    (cx, cy + gp * 0.7),
                    (cx - gp * 0.7, cy),
                ],
                fill: Paint::Solid(col),
                stroke: None,
                shadow: 0.0,
            });
        }
        hit_circle(cv, cx, cy, pitch * 0.3, &c.name);
    }
    coords(
        cv,
        &g,
        &b.cells
            .iter()
            .filter(|c| c.col % 2 == 0 && c.row % 2 == 0)
            .map(|c| Cell {
                col: c.col / 2,
                row: c.row / 2,
                ..c.clone()
            })
            .collect::<Vec<_>>(),
        false,
    );
    finish(cv, &g);
}

fn wall(cv: &mut Cv, x: f32, y: f32, w: f32, h: f32, col: Color) {
    cv.sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r: w.min(h) * 0.4,
        fill: Paint::VGrad(col.lighten(0.25), col.darken(0.15)),
        stroke: Some(Stroke {
            color: col.darken(0.5),
            w: 1.0,
        }),
        shadow: 3.0,
    });
    cv.sc.rect(
        x + 1.0,
        y + 1.0,
        (w - 2.0).max(1.0),
        (h * 0.35).max(1.0),
        w.min(h) * 0.3,
        Paint::Solid(Color(255, 255, 255, 60)),
    );
}

// ───────────────────────── Drum ─────────────────────────

fn drum(cv: &mut Cv, b: &Board) {
    let Extra::Stacks(stacks) = b.extra.clone() else {
        return;
    };
    let g = geo(cv, b.cols, b.rows, 20.0, 72.0);
    let p = cv.cx.pal.clone();
    board_frame(cv, &g, p.sq_a);
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let col = if (c.col + c.row) % 2 == 1 {
            p.sq_b
        } else {
            p.sq_a
        };
        cv.sc.rect(
            x,
            y,
            g.cs,
            g.cs,
            0.0,
            Paint::VGrad(col.lighten(0.05).a(236), col.darken(0.06).a(236)),
        );
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        sq_marks(cv, x, y, g.cs, st, c.num > 0);
    }
    let dark = cv.cx.th.dark;
    let _ = dark;
    for (i, c) in b.cells.iter().enumerate() {
        let s = stacks.get(i).map(|s| s.as_str()).unwrap_or("");
        if s.is_empty() {
            continue;
        }
        let (cx, cy) = g.c(c.col, c.row);
        stack(cv, cx, cy + g.cs * 0.22, g.cs, s);
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<(f32, f32)> {
    (0..20)
        .map(|i| {
            let a = (i as f32 * 18.0).to_radians();
            (cx + a.cos() * rx, cy + a.sin() * ry)
        })
        .collect()
}

fn stack(cv: &mut Cv, cx: f32, base_y: f32, cs: f32, s: &str) {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let step = (cs * 0.11).min(cs * 0.6 / n.max(1) as f32);
    let mut y = base_y;
    for (i, &ch) in chars.iter().enumerate() {
        let light = matches!(ch, 'x' | 'X' | '@');
        let look = if light { pc::WHITE } else { pc::BLACK };
        match ch {
            'x' | 'o' => {
                cv.sc.push(Prim::Poly {
                    pts: oval(cx, y + cs * 0.045, cs * 0.31, cs * 0.12),
                    fill: Paint::Solid(look.bot.darken(0.3)),
                    stroke: Some(Stroke {
                        color: look.edge,
                        w: 1.0,
                    }),
                    shadow: if i == 0 { 3.0 } else { 0.0 },
                });
                cv.sc.push(Prim::Poly {
                    pts: oval(cx, y, cs * 0.31, cs * 0.12),
                    fill: Paint::VGrad(look.top, look.bot),
                    stroke: Some(Stroke {
                        color: look.edge,
                        w: 1.0,
                    }),
                    shadow: 0.0,
                });
                y -= step;
            }
            'X' | 'O' => {
                let (w, h) = (cs * 0.17, cs * 0.46);
                cv.sc.push(Prim::Rect {
                    x: cx - w / 2.0,
                    y: y - h + cs * 0.05,
                    w,
                    h,
                    r: cs * 0.05,
                    fill: Paint::VGrad(look.top, look.bot),
                    stroke: Some(Stroke {
                        color: look.edge,
                        w: 1.1,
                    }),
                    shadow: if i == 0 { 3.0 } else { 0.0 },
                });
                if look.halo.3 > 0 {
                    cv.sc.rect(
                        cx - w / 2.0 + 1.0,
                        y - h + cs * 0.06,
                        1.8,
                        h - 2.0,
                        1.0,
                        Paint::Solid(Color(255, 255, 255, 60)),
                    );
                }
                y -= h * 0.62;
            }
            _ => {
                let r = cs * 0.2;
                cv.sc.push(Prim::Circle {
                    x: cx,
                    y: y - r * 0.5,
                    r,
                    fill: Paint::Radial(look.top, look.bot),
                    stroke: Some(Stroke {
                        color: look.edge,
                        w: 1.2,
                    }),
                    shadow: if i == 0 { 3.0 } else { 0.0 },
                });
                cv.sc.circle_s(
                    cx,
                    y - r * 0.5,
                    r * 0.55,
                    Paint::None,
                    Stroke {
                        color: Color(
                            if light { 0 } else { 255 },
                            if light { 0 } else { 255 },
                            if light { 0 } else { 255 },
                            70,
                        ),
                        w: 1.0,
                    },
                    0.0,
                );
                y -= r * 1.1;
            }
        }
    }
    if n > 1 {
        let (bx, by) = (cx + cs * 0.3, base_y - cs * 0.62);
        cv.sc.circle_s(
            bx,
            by,
            cs * 0.14,
            Paint::Solid(cv.cx.th.accent),
            Stroke {
                color: Color(255, 255, 255, 220),
                w: 1.2,
            },
            0.0,
        );
        cv.sc.text(
            bx,
            by,
            &n.to_string(),
            cs * 0.17,
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
    }
}

// ───────────────────────── Trei-pierde (hexagon) ─────────────────────────

fn tripierd(cv: &mut Cv, b: &Board) {
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let cs = ((cv.w - 2.0 * M - 40.0) / 9.0).clamp(18.0, 44.0);
    let rowh = cs * 0.866;
    let bw = 9.0 * cs + 40.0;
    let bh = 8.0 * rowh + cs * 1.15 + 36.0;
    let fx = (cv.w - bw) / 2.0;
    let fy = cv.y + 2.0;
    let (ox, oy) = (fx + 20.0 + cs / 2.0, fy + 18.0 + cs * 0.58);
    let cpos = |col: usize, row: usize| (ox + col as f32 * cs / 2.0, oy + row as f32 * rowh);
    // hexagon exterior (plat sus/jos)
    let (mx, my) = (fx + bw / 2.0, fy + bh / 2.0);
    let rr = bw / 2.0 - 2.0;
    let hexf = |rad: f32| -> Vec<(f32, f32)> {
        (0..6)
            .map(|k| {
                let a = (60.0 * k as f32).to_radians();
                (mx + a.cos() * rad, my + a.sin() * rad * (bh / (bw * 0.866)))
            })
            .collect()
    };
    let _ = hexf;
    let outer: Vec<(f32, f32)> = vec![
        (fx + 4.0, my),
        (fx + bw * 0.25, fy + 2.0),
        (fx + bw * 0.75, fy + 2.0),
        (fx + bw - 4.0, my),
        (fx + bw * 0.75, fy + bh - 2.0),
        (fx + bw * 0.25, fy + bh - 2.0),
    ];
    let inset = |k: f32| -> Vec<(f32, f32)> {
        outer
            .iter()
            .map(|&(x, y)| (mx + (x - mx) * k, my + (y - my) * k))
            .collect()
    };
    let _ = rr;
    cv.sc.push(Prim::Poly {
        pts: outer.clone(),
        fill: Paint::VGrad(p.frame.lighten(0.22), p.frame.darken(0.12)),
        stroke: Some(Stroke {
            color: p.frame.darken(0.45),
            w: 1.4,
        }),
        shadow: 12.0,
    });
    let surf = p.sq_a.mix(Color::hex(0xcfd8e3), 0.4);
    cv.sc.push(Prim::Poly {
        pts: inset(0.93),
        fill: Paint::VGrad(surf.lighten(0.06), surf.darken(0.08)),
        stroke: Some(Stroke {
            color: p.frame.darken(0.5).a(200),
            w: 1.2,
        }),
        shadow: 0.0,
    });
    let hexpts = |x: f32, y: f32, r: f32| -> Vec<(f32, f32)> {
        (0..6)
            .map(|k| {
                let a = (60.0 * k as f32 + 30.0).to_radians();
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect()
    };
    for c in &b.cells {
        let (x, y) = cpos(c.col, c.row);
        let st = stt(cv, &c.name);
        let ring = match st {
            State::Last => Some(th.last),
            State::Hint => Some(th.hint.a(170)),
            State::Selected => Some(th.last),
            _ => None,
        };
        cv.sc.push(Prim::Poly {
            pts: hexpts(x, y, cs * 0.575),
            fill: Paint::VGrad(p.sq_a.lighten(0.14), p.sq_b.mix(p.sq_a, 0.5)),
            stroke: Some(Stroke {
                color: ring.unwrap_or(p.frame.a(150)),
                w: if ring.is_some() { 2.4 } else { 1.0 },
            }),
            shadow: 0.0,
        });
        match c.ch {
            'X' | 'O' => {
                pc::stone(&mut cv.sc, x, y, cs * 0.37, c.ch == 'O');
                if st == State::Last {
                    cv.sc.circle_s(
                        x,
                        y,
                        cs * 0.14,
                        Paint::None,
                        Stroke {
                            color: th.last,
                            w: 2.2,
                        },
                        0.0,
                    );
                }
            }
            _ => {
                if st == State::Hint {
                    cv.sc.circle(x, y, cs * 0.12, Paint::Solid(th.hint));
                }
            }
        }
        hit_circle(cv, x, y, cs * 0.5, &c.name);
    }
    // litera rândului în stânga
    let col = label_color(cv);
    for r in 0..9usize {
        let first = b.cells.iter().find(|c| c.row == r);
        if let Some(c) = first {
            let (x, y) = cpos(c.col, r);
            cv.sc.text(
                x - cs * 0.85,
                y,
                &c.name.chars().take(1).collect::<String>(),
                10.0,
                col,
                Align::Center,
                true,
            );
        }
    }
    cv.y = fy + bh + 10.0;
}

// ───────────────────────── Nim ─────────────────────────

fn nim(cv: &mut Cv, b: &Board) {
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let wide = b.cols.max(6);
    let cs = ((cv.w - 2.0 * M - 90.0) / wide as f32).clamp(18.0, 46.0);
    let rowh = cs * 1.05;
    let bw = wide as f32 * cs + 90.0;
    let bh = b.rows as f32 * rowh + 24.0;
    let fx = (cv.w - bw) / 2.0;
    let fy = cv.y + 2.0;
    frame_rect(
        cv,
        fx,
        fy,
        bw,
        bh,
        (fx + 8.0, fy + 8.0, bw - 16.0, bh - 16.0),
        p.sq_a.mix(Color::hex(0x7da05a), 0.3),
    );
    let col = label_color(cv);
    let mut rows_seen: Vec<usize> = vec![];
    for c in &b.cells {
        let x = fx + 40.0 + (c.col as f32 + 0.5) * cs;
        let y = fy + 12.0 + (c.row as f32 + 0.5) * rowh;
        let st = stt(cv, &c.name);
        let (w, h) = (cs * 0.2, rowh * 0.8);
        let wood = Color::hex(0xe9c98d);
        cv.sc.push(Prim::Rect {
            x: x - w / 2.0,
            y: y - h / 2.0,
            w,
            h,
            r: w * 0.45,
            fill: Paint::VGrad(wood.lighten(0.18), wood.darken(0.32)),
            stroke: Some(Stroke {
                color: Color::hex(0x5a3b15),
                w: 1.1,
            }),
            shadow: 3.0,
        });
        cv.sc.rect(
            x - w / 2.0 + 1.0,
            y - h / 2.0 + 2.0,
            w * 0.28,
            h - 4.0,
            w * 0.2,
            Paint::Solid(Color(255, 255, 255, 70)),
        );
        cv.sc.line(
            x - w / 2.0 + 1.0,
            y - h * 0.18,
            x + w / 2.0 - 1.0,
            y - h * 0.18,
            1.0,
            Color(90, 59, 21, 120),
        );
        if st == State::Last {
            cv.sc.circle_s(
                x,
                y,
                cs * 0.42,
                Paint::None,
                Stroke {
                    color: th.last,
                    w: 2.4,
                },
                0.0,
            );
        }
        hit_rect(cv, x - cs / 2.0, y - rowh / 2.0, cs, rowh, &c.name);
        if !rows_seen.contains(&c.row) {
            rows_seen.push(c.row);
        }
    }
    for r in 0..b.rows {
        let letter = ((b'a' + r as u8) as char).to_string();
        cv.sc.text(
            fx + 22.0,
            fy + 12.0 + (r as f32 + 0.5) * rowh,
            &letter,
            15.0,
            col,
            Align::Center,
            true,
        );
    }
    // numărul de bețe rămase pe fiecare grămadă
    for r in 0..b.rows {
        let n = b.cells.iter().filter(|c| c.row == r).count();
        cv.sc.text(
            fx + bw - 26.0,
            fy + 12.0 + (r as f32 + 0.5) * rowh,
            &format!("×{n}"),
            12.0,
            col,
            Align::Center,
            true,
        );
    }
    cv.y = fy + bh + 10.0;
}
