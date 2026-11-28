//! Tabele dedicate (geometrie proprie) pentru jocurile cu structură specială, pe baza
//! lui `board::parse`: Patru în linie, Mancala, Hex, Moara/Morabaraba, Table.
use crate::board::{self, Board, Kind};
use crate::layout::{tw, Cv, M};
use crate::scene::*;

pub fn handles(k: Kind) -> bool {
    matches!(
        k,
        Kind::Connect4
            | Kind::Pits
            | Kind::Hex
            | Kind::Morris
            | Kind::Morabaraba
            | Kind::Backgammon
    ) || crate::layout_board::handles(k)
}

/// Liniile de sub tablă (restul textului), după joc.
pub fn footer(kind: Kind, render: &str) -> String {
    let lines: Vec<&str> = render.lines().collect();
    let after = |pred: &dyn Fn(&str) -> bool| -> Vec<String> {
        let from = lines
            .iter()
            .position(|l| pred(l))
            .map(|i| i + 1)
            .unwrap_or(lines.len());
        lines[from..]
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().to_string())
            .collect()
    };
    let v: Vec<String> = match kind {
        Kind::Pits => {
            let mut v = after(&|l| l.trim_start().starts_with(crate::markers::PITS_P1));
            // prima linie (titlu) rămâne la început
            if let Some(t) = lines.first() {
                if !t.contains(crate::markers::PITS_P1) && !t.contains(crate::markers::PITS_P2) {
                    v.insert(0, t.trim().to_string());
                }
            }
            v
        }
        Kind::Backgammon => after(&|l| l.starts_with(crate::markers::BACKGAMMON_BAR)),
        Kind::Connect4 => lines
            .iter()
            .map(|l| l.trim())
            .filter(|l| {
                !l.is_empty()
                    && !l.starts_with('|')
                    && !l.starts_with('+')
                    && !l.chars().all(|c| c.is_ascii_digit() || c == ' ')
            })
            .map(str::to_string)
            .collect(),
        Kind::Hex => lines
            .iter()
            .map(|l| l.trim())
            .filter(|l| {
                !l.is_empty()
                    && !l.chars().next().is_some_and(|c| c.is_ascii_digit())
                    && !l.chars().all(|c| {
                        c.is_ascii_lowercase()
                            || c == ' '
                            || c == '('
                            || c == ')'
                            || c == 'O'
                            || c == 'X'
                    })
            })
            .map(str::to_string)
            .collect(),
        Kind::Morris | Kind::Morabaraba => lines
            .iter()
            .map(|l| l.trim())
            .filter(|l| {
                !l.is_empty()
                    && !l.contains('+')
                    && !l.contains('|')
                    && !l.chars().all(|c| c.is_ascii_lowercase() || c == ' ')
                    && !l.chars().next().is_some_and(|c| c.is_ascii_digit())
            })
            .map(str::to_string)
            .collect(),
        _ => return crate::layout_board::footer(kind, render),
    };
    v.join("\n")
}

fn frame(cv: &mut Cv, x: f32, y: f32, w: f32, h: f32, top: Color, bot: Color) {
    cv.sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r: 14.0,
        fill: Paint::VGrad(top, bot),
        stroke: Some(Stroke {
            color: bot.darken(0.35),
            w: 1.5,
        }),
        shadow: 10.0,
    });
}

fn disc(cv: &mut Cv, x: f32, y: f32, r: f32, col: Color, st: State) {
    cv.sc.push(Prim::Token {
        x,
        y,
        r,
        shape: TokenShape::Disc,
        color: col,
        glyph: String::new(),
        state: st,
    });
}

fn state(cv: &Cv, tok: &str) -> State {
    if cv.cx.pick.iter().any(|p| p == tok) {
        State::Selected
    } else if cv.cx.last.contains(tok) {
        State::Last
    } else if cv.cx.next.len() <= 30 && cv.cx.next.contains(tok) && cv.cx.union.contains(tok) {
        State::Hint
    } else {
        State::Normal
    }
}

fn hit(cv: &mut Cv, shape: Shape, tok: &str) {
    if cv.cx.union.contains(tok) {
        cv.claimed.insert(tok.to_string());
        cv.sc.hit(shape, tok, None, tok);
    }
}

pub fn draw(cv: &mut Cv, b: &Board) {
    match b.kind {
        Kind::Connect4 => connect4(cv, b),
        Kind::Pits => pits(cv, b),
        Kind::Hex => hex(cv, b),
        Kind::Morris | Kind::Morabaraba => morris(cv, b),
        Kind::Backgammon => backgammon(cv, b),
        _ => crate::layout_board::draw(cv, b),
    }
}

fn connect4(cv: &mut Cv, b: &Board) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let (n, m) = (b.cols, b.rows);
    let cs = ((cv.w - 2.0 * M - 28.0) / n as f32).clamp(24.0, 60.0);
    let (bw, bh) = (n as f32 * cs + 24.0, m as f32 * cs + 24.0);
    let ox = (cv.w - bw) / 2.0;
    let arrow_h = 18.0;
    let oy = cv.y + arrow_h;
    frame(
        cv,
        ox,
        oy,
        bw,
        bh,
        Color::hex(0x3a63c4),
        Color::hex(0x223f86),
    );
    let hole = if th.dark {
        Color::hex(0x0d1530)
    } else {
        Color::hex(0x16244f)
    };
    let red = th.tint(0).mix(Color::hex(0xd8352b), 0.5);
    let gold = Color::hex(0xf0b82e);
    // cel mai de sus disc din ultima coloană jucată (evidențiere)
    let mut top_disc: std::collections::HashMap<String, usize> = Default::default();
    for c in &b.cells {
        if c.ch != '.' && c.ch != ' ' {
            let e = top_disc.entry(c.name.clone()).or_insert(c.row);
            *e = (*e).min(c.row);
        }
    }
    for c in &b.cells {
        let (x, y) = (
            ox + 12.0 + c.col as f32 * cs + cs / 2.0,
            oy + 12.0 + c.row as f32 * cs + cs / 2.0,
        );
        cv.sc.push(Prim::Circle {
            x,
            y,
            r: cs * 0.41,
            fill: Paint::VGrad(hole.darken(0.3), hole),
            stroke: Some(Stroke {
                color: Color(0, 0, 0, 90),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        if c.ch == 'X' || c.ch == 'O' {
            let st = if cv.cx.last.contains(&c.name) && top_disc.get(&c.name) == Some(&c.row) {
                State::Last
            } else {
                State::Normal
            };
            disc(
                cv,
                x,
                y,
                cs * 0.38,
                if c.ch == 'X' { red } else { gold },
                st,
            );
        }
    }
    for k in 0..n {
        let name = (k + 1).to_string();
        let x = ox + 12.0 + k as f32 * cs;
        let st = state(cv, &name);
        if st == State::Hint || st == State::Selected {
            let cx = x + cs / 2.0;
            cv.sc.push(Prim::Poly {
                pts: vec![(cx - 8.0, oy - 14.0), (cx + 8.0, oy - 14.0), (cx, oy - 3.0)],
                fill: Paint::Solid(th.hint),
                stroke: None,
                shadow: 0.0,
            });
        }
        hit(cv, Shape::Rect(x, oy - arrow_h, cs, bh + arrow_h), &name);
    }
    let _ = p;
    cv.y = oy + bh + 10.0;
}

fn seeds(cv: &mut Cv, cx: f32, cy: f32, r: f32, n: i32) {
    let th = cv.cx.th;
    let shown = n.clamp(0, 14) as usize;
    for i in 0..shown {
        // distribuție în spirală (unghiul de aur) – stabilă
        let a = i as f32 * 2.399;
        let rad = r * 0.62 * ((i as f32 + 0.5) / shown.max(1) as f32).sqrt();
        let (sx, sy) = (cx + a.cos() * rad, cy + a.sin() * rad);
        let col = th.tint(i % 4 + 1).lighten(0.15);
        cv.sc.push(Prim::Circle {
            x: sx,
            y: sy,
            r: (r * 0.17).max(3.0),
            fill: Paint::Radial(col.lighten(0.4), col),
            stroke: Some(Stroke {
                color: Color(0, 0, 0, 80),
                w: 0.8,
            }),
            shadow: 0.0,
        });
    }
}

fn pits(cv: &mut Cv, b: &Board) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let n = b.cols;
    let cs = ((cv.w - 2.0 * M - 28.0) / n as f32).clamp(34.0, 84.0);
    let (bw, bh) = (n as f32 * cs + 20.0, 2.0 * cs + 20.0);
    let ox = (cv.w - bw) / 2.0;
    let oy = cv.y + 4.0;
    frame(cv, ox, oy, bw, bh, p.sq_a.darken(0.2), p.sq_b.darken(0.25));
    let pit_fill = Paint::Radial(Color::hex(0x3a2412), Color::hex(0x6a4424));
    for c in &b.cells {
        let x = ox + 10.0 + c.col as f32 * cs;
        let y = oy + 10.0 + c.row as f32 * cs;
        if c.ch == '[' {
            // depozit: înalt cât ambele rânduri
            let top = oy + 10.0;
            cv.sc.push(Prim::Rect {
                x: x + 4.0,
                y: top + 4.0,
                w: cs - 8.0,
                h: 2.0 * cs - 8.0,
                r: cs * 0.34,
                fill: Paint::VGrad(Color::hex(0x4a2e18), Color::hex(0x2e1b0d)),
                stroke: Some(Stroke {
                    color: Color(255, 255, 255, 40),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            seeds(cv, x + cs / 2.0, top + cs, cs * 0.9, c.num.min(14));
            cv.sc.text(
                x + cs / 2.0,
                top + 2.0 * cs - 14.0,
                &c.num.to_string(),
                15.0,
                Color::hex(0xf5ecd9),
                Align::Center,
                true,
            );
            continue;
        }
        let (cx, cy) = (x + cs / 2.0, y + cs / 2.0);
        let tok = c.name.clone();
        let active = b.active_row.map_or(true, |r| c.row == r);
        let st = if active {
            state(cv, &tok)
        } else {
            State::Normal
        };
        cv.sc.push(Prim::Circle {
            x: cx,
            y: cy,
            r: cs * 0.42,
            fill: pit_fill,
            stroke: Some(Stroke {
                color: if st == State::Hint {
                    th.hint
                } else {
                    Color(0, 0, 0, 110)
                },
                w: if st == State::Hint { 3.0 } else { 1.5 },
            }),
            shadow: 0.0,
        });
        seeds(cv, cx, cy - 2.0, cs * 0.42, c.num);
        let ty = if c.row == 0 { y + cs - 6.0 } else { y + 8.0 };
        let _ = ty;
        cv.sc.text(
            cx,
            cy + cs * 0.3,
            &c.num.to_string(),
            12.0,
            Color::hex(0xf5ecd9),
            Align::Center,
            true,
        );
        if active && c.ch == 'o' {
            hit(cv, Shape::Circle(cx, cy, cs * 0.45), &tok);
        }
    }
    cv.sc
        .text(ox + 14.0, oy - 2.0, "", 1.0, p.ink, Align::Left, false);
    cv.y = oy + bh + 10.0;
}

fn hex(cv: &mut Cv, b: &Board) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let n = b.cols;
    let cs = ((cv.w - 2.0 * M - 30.0) / (n as f32 * 1.5)).clamp(14.0, 40.0);
    let rowh = cs * 0.866;
    let bw = n as f32 * cs * 1.5 + 12.0;
    let bh = (b.rows as f32 - 1.0) * rowh + cs * 1.2 + 16.0;
    let ox = (cv.w - bw) / 2.0;
    let oy = cv.y + 4.0;
    let red = th.tint(0).mix(Color::hex(0xd8352b), 0.5);
    frame(cv, ox, oy, bw, bh, p.sq_a.lighten(0.08), p.sq_a.darken(0.1));
    let cpos = |col: usize, row: usize| {
        (
            ox + 14.0 + cs / 2.0 + col as f32 * cs + row as f32 * cs / 2.0,
            oy + 12.0 + cs * 0.58 + row as f32 * rowh,
        )
    };
    let hexpts = |x: f32, y: f32, r: f32| -> Vec<(f32, f32)> {
        (0..6)
            .map(|k| {
                let a = (60.0 * k as f32 + 30.0).to_radians();
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect()
    };
    // margini colorate: X sus–jos, O stânga–dreapta
    let (x0, y0) = cpos(0, 0);
    let (x1, _) = cpos(b.cols - 1, 0);
    let (_, yb) = cpos(0, b.rows - 1);
    let (xb0, _) = cpos(0, b.rows - 1);
    let (xb1, _) = cpos(b.cols - 1, b.rows - 1);
    cv.sc.line(
        x0 - cs * 0.5,
        y0 - cs * 0.55,
        x1 + cs * 0.5,
        y0 - cs * 0.55,
        5.0,
        red,
    );
    cv.sc.line(
        xb0 - cs * 0.5,
        yb + cs * 0.55,
        xb1 + cs * 0.5,
        yb + cs * 0.55,
        5.0,
        red,
    );
    let blue = Color::hex(0xf1ebdc);
    cv.sc.line(
        x0 - cs * 0.6,
        y0 - cs * 0.3,
        xb0 - cs * 0.6,
        yb + cs * 0.3,
        5.0,
        blue,
    );
    cv.sc.line(
        x1 + cs * 0.6,
        y0 - cs * 0.3,
        xb1 + cs * 0.6,
        yb + cs * 0.3,
        5.0,
        blue,
    );
    for c in &b.cells {
        let (x, y) = cpos(c.col, c.row);
        let st = state(cv, &c.name);
        let ring = match st {
            State::Last => Some(th.last),
            State::Hint => Some(th.hint.a(150)),
            State::Selected => Some(th.last),
            _ => None,
        };
        cv.sc.push(Prim::Poly {
            pts: hexpts(x, y, cs * 0.575),
            fill: Paint::VGrad(p.sq_a.lighten(0.12), p.sq_b.mix(p.sq_a, 0.5)),
            stroke: Some(Stroke {
                color: ring.unwrap_or(p.frame.a(160)),
                w: if ring.is_some() { 2.4 } else { 1.0 },
            }),
            shadow: 0.0,
        });
        match c.ch {
            'X' => disc(
                cv,
                x,
                y,
                cs * 0.36,
                red,
                if st == State::Last {
                    State::Last
                } else {
                    State::Normal
                },
            ),
            'O' => disc(
                cv,
                x,
                y,
                cs * 0.36,
                blue,
                if st == State::Last {
                    State::Last
                } else {
                    State::Normal
                },
            ),
            _ => {
                if st == State::Hint {
                    cv.sc.circle(x, y, cs * 0.12, Paint::Solid(th.hint));
                }
            }
        }
        hit(cv, Shape::Circle(x, y, cs * 0.5), &c.name);
    }
    cv.y = oy + bh + 10.0;
}

fn morris(cv: &mut Cv, b: &Board) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let cs = ((cv.w - 2.0 * M - 56.0) / 6.0).clamp(30.0, 66.0);
    let side = 6.0 * cs + 56.0;
    let ox = (cv.w - side) / 2.0;
    let oy = cv.y + 4.0;
    frame(
        cv,
        ox,
        oy,
        side,
        side,
        p.sq_a.darken(0.02),
        p.sq_b.mix(p.sq_a, 0.4),
    );
    let pos = |c: &board::Cell| (ox + 28.0 + c.col as f32 * cs, oy + 28.0 + c.row as f32 * cs);
    for &(i, j) in &b.links {
        let (a, bb) = (pos(&b.cells[i]), pos(&b.cells[j]));
        cv.sc.line(a.0, a.1, bb.0, bb.1, 3.0, p.frame);
    }
    let red = th.tint(0).mix(Color::hex(0xd8352b), 0.5);
    for c in &b.cells {
        let (x, y) = pos(c);
        let st = state(cv, &c.name);
        cv.sc.circle(x, y, cs * 0.1, Paint::Solid(p.frame));
        match c.ch {
            'X' => disc(
                cv,
                x,
                y,
                cs * 0.3,
                red,
                if st == State::Last {
                    State::Last
                } else {
                    State::Normal
                },
            ),
            'O' => disc(
                cv,
                x,
                y,
                cs * 0.3,
                Color::hex(0xf1ebdc),
                if st == State::Last {
                    State::Last
                } else {
                    State::Normal
                },
            ),
            _ => {
                if st == State::Hint {
                    cv.sc.circle(x, y, cs * 0.17, Paint::Solid(th.hint));
                    cv.sc.circle_s(
                        x,
                        y,
                        cs * 0.3,
                        Paint::None,
                        Stroke {
                            color: th.hint.a(130),
                            w: 1.6,
                        },
                        0.0,
                    );
                }
            }
        }
        if st == State::Selected {
            cv.sc.circle_s(
                x,
                y,
                cs * 0.36,
                Paint::None,
                Stroke {
                    color: th.last,
                    w: 3.0,
                },
                0.0,
            );
        }
        hit(cv, Shape::Circle(x, y, cs * 0.34), &c.name);
    }
    cv.y = oy + side + 10.0;
}

fn backgammon(cv: &mut Cv, b: &Board) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let cw = ((cv.w - 2.0 * M - 24.0) / board::BG_COLS as f32).clamp(18.0, 54.0);
    let ph = cw * 4.2;
    let bw = board::BG_COLS as f32 * cw + 20.0;
    let bh = 2.0 * ph + cw * 0.9 + 20.0;
    let ox = (cv.w - bw) / 2.0;
    let oy = cv.y + 4.0;
    frame(cv, ox, oy, bw, bh, p.frame.lighten(0.15), p.frame);
    cv.sc.rect(
        ox + 8.0,
        oy + 8.0,
        bw - 16.0,
        bh - 16.0,
        8.0,
        Paint::VGrad(p.sq_a.lighten(0.1), p.sq_a.darken(0.06)),
    );
    let mid = oy + bh / 2.0;
    let red = th.tint(0).mix(Color::hex(0xd8352b), 0.5);
    let ivory = Color::hex(0xf1ebdc);
    let colx = |col: usize| ox + 10.0 + col as f32 * cw;
    // bară și ieșire
    cv.sc.rect(
        colx(board::BG_BAR_COL),
        oy + 8.0,
        cw,
        bh - 16.0,
        4.0,
        Paint::Solid(p.frame.a(210)),
    );
    cv.sc.rect(
        colx(board::BG_OFF_COL),
        oy + 8.0,
        cw,
        bh - 16.0,
        4.0,
        Paint::Solid(p.frame.a(150)),
    );
    cv.sc.text(
        colx(board::BG_BAR_COL) + cw / 2.0,
        mid,
        "BAR",
        9.0,
        p.sq_a,
        Align::Center,
        true,
    );
    cv.sc.text(
        colx(board::BG_OFF_COL) + cw / 2.0,
        mid,
        "OFF",
        9.0,
        p.sq_a,
        Align::Center,
        true,
    );
    for c in &b.cells {
        let x = colx(c.col);
        if c.name == "bar" || c.name == "off" {
            if let board::Extra::Bg { bar, off, .. } = &b.extra {
                let v = if c.name == "bar" { *bar } else { *off };
                for (k, (n, col)) in [(v[0], red), (v[1], ivory)].into_iter().enumerate() {
                    if n > 0 {
                        let y = mid + if k == 0 { -cw * 1.1 } else { cw * 1.1 };
                        disc(cv, x + cw / 2.0, y, cw * 0.4, col, State::Normal);
                        cv.sc.text(
                            x + cw / 2.0,
                            y,
                            &n.to_string(),
                            11.0,
                            if k == 0 {
                                Color(255, 255, 255, 255)
                            } else {
                                Color::hex(0x231c12)
                            },
                            Align::Center,
                            true,
                        );
                    }
                }
            }
            hit(cv, Shape::Rect(x, oy + 8.0, cw, bh - 16.0), &c.name);
            continue;
        }
        let top = c.row < board::BG_ROWS / 2;
        let k = c.col;
        let (yb, dir) = if top {
            (oy + 10.0, 1.0)
        } else {
            (oy + bh - 10.0, -1.0)
        };
        let dark = (k + usize::from(top)) % 2 == 0;
        let tc = if dark {
            p.sq_b.darken(0.1)
        } else {
            p.accent.mix(p.sq_a, 0.35)
        };
        cv.sc.push(Prim::Poly {
            pts: vec![
                (x + 2.0, yb),
                (x + cw - 2.0, yb),
                (x + cw / 2.0, yb + dir * ph),
            ],
            fill: Paint::VGrad(tc.lighten(0.1), tc),
            stroke: Some(Stroke {
                color: Color(0, 0, 0, 60),
                w: 0.8,
            }),
            shadow: 0.0,
        });
        let st = state(cv, &c.name);
        cv.sc.text(
            x + cw / 2.0,
            if top { oy + 6.0 } else { oy + bh - 6.0 },
            &c.name,
            8.5,
            p.frame.darken(0.2),
            Align::Center,
            false,
        );
        if c.ch != '.' && c.num > 0 {
            let col = if c.ch == 'X' { red } else { ivory };
            let shown = c.num.min(5);
            for i in 0..shown {
                let y = yb + dir * (cw * 0.5 + i as f32 * cw * 0.82);
                disc(
                    cv,
                    x + cw / 2.0,
                    y,
                    cw * 0.4,
                    col,
                    if i == shown - 1 { st } else { State::Normal },
                );
            }
            if c.num > 5 {
                let y = yb + dir * (cw * 0.5 + 4.0 * cw * 0.82);
                cv.sc.text(
                    x + cw / 2.0,
                    y,
                    &c.num.to_string(),
                    12.0,
                    if c.ch == 'X' {
                        Color(255, 255, 255, 255)
                    } else {
                        Color::hex(0x231c12)
                    },
                    Align::Center,
                    true,
                );
            }
        } else if st == State::Hint {
            cv.sc.circle(
                x + cw / 2.0,
                yb + dir * cw * 0.6,
                cw * 0.14,
                Paint::Solid(th.hint),
            );
        }
        let (hy, hh) = if top {
            (oy + 8.0, ph + 6.0)
        } else {
            (oy + bh - 8.0 - ph - 6.0, ph + 6.0)
        };
        hit(cv, Shape::Rect(x, hy, cw, hh), &c.name);
    }
    let _ = tw("", 1.0);
    cv.y = oy + bh + 10.0;
}
