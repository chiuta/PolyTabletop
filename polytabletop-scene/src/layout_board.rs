//! Tabele de joc „abstract” cu înfățișare proprie: șah și variante, dame, Reversi, Go/Gomoku,
//! Xiangqi/Janggi, Shogi (cu mâini), Dara, Amazoane, Linii de acțiune, Konane, Hasami,
//! Fanorona/Tigri/Alquerque, Surakarta, Străpungere, Izolare. Aici și ajutoarele comune
//! (cadru + textură pe skin, coordonate, evidențieri) și polisarea grilelor generice.
//! Tablele speciale (Ludo, Puncte, Coridor, Drum, Trei-pierde, Nim, Rotire) sunt în `layout_special`.
use crate::board::{self, Board, Cell, Extra, Kind};
use crate::doc::Grid;
use crate::layout::{Cv, M};
use crate::pieces::{self as pc, Kind as PK};
use crate::scene::*;

/// Tablele care se desenează aici sau în `layout_special`.
pub fn handles(k: Kind) -> bool {
    !matches!(
        k,
        Kind::Connect4
            | Kind::Pits
            | Kind::Hex
            | Kind::Morris
            | Kind::Morabaraba
            | Kind::Backgammon
    )
}

pub fn draw(cv: &mut Cv, b: &Board) {
    match b.kind {
        Kind::Chess | Kind::Makruk => chess(cv, b),
        Kind::Draughts => draughts(cv, b),
        Kind::Reversi => reversi(cv, b),
        Kind::Gomoku | Kind::Go => stones_board(cv, b),
        Kind::Xiangqi | Kind::Janggi => xiangqi(cv, b),
        Kind::Shogi => shogi(cv, b),
        Kind::Dara => dara(cv, b),
        Kind::Amazons | Kind::Izolare => amazons(cv, b),
        Kind::Loa | Kind::Strapungere => discs_board(cv, b),
        Kind::Konane => konane(cv, b),
        Kind::Hasami => hasami(cv, b),
        Kind::Fanorona | Kind::Tigers => diag_board(cv, b),
        Kind::Surakarta => surakarta(cv, b),
        _ => crate::layout_special::draw(cv, b),
    }
}

/// Liniile de sub tablă: tot ce urmează după ultima linie de tablă.
pub fn footer(kind: Kind, render: &str) -> String {
    crate::layout_special::footer(kind, render)
}

// ───────────────────────── ajutoare comune ─────────────────────────

pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(2654435761).wrapping_add(0x9e3779b9) | 1)
    }
    pub fn nextf(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Geometria unei table pe celule: `ox, oy` = colțul stânga-sus al zonei de celule.
#[derive(Clone, Copy, Debug)]
pub struct Geo {
    pub ox: f32,
    pub oy: f32,
    pub cs: f32,
    pub cols: usize,
    pub rows: usize,
    pub fx: f32,
    pub fy: f32,
    pub bw: f32,
    pub bh: f32,
}

impl Geo {
    pub fn c(&self, col: usize, row: usize) -> (f32, f32) {
        (
            self.ox + (col as f32 + 0.5) * self.cs,
            self.oy + (row as f32 + 0.5) * self.cs,
        )
    }
    pub fn tl(&self, col: usize, row: usize) -> (f32, f32) {
        (
            self.ox + col as f32 * self.cs,
            self.oy + row as f32 * self.cs,
        )
    }
}

/// Calculează geometria (centrată) și avansează `cv.y` la sfârșit prin [`finish`].
pub fn geo(cv: &Cv, cols: usize, rows: usize, fm: f32, max_cs: f32) -> Geo {
    let avail = cv.w - 2.0 * M - 2.0 * fm;
    let cs = (avail / cols as f32).clamp(12.0, max_cs);
    let bw = cols as f32 * cs + 2.0 * fm;
    let bh = rows as f32 * cs + 2.0 * fm;
    let fx = (cv.w - bw) / 2.0;
    let fy = cv.y + 2.0;
    Geo {
        ox: fx + fm,
        oy: fy + fm,
        cs,
        cols,
        rows,
        fx,
        fy,
        bw,
        bh,
    }
}

pub fn finish(cv: &mut Cv, g: &Geo) {
    cv.y = g.fy + g.bh + 10.0;
}

/// Cadru de lemn + suprafață cu textură (după skin).
pub fn board_frame(cv: &mut Cv, g: &Geo, surf: Color) {
    let fm = g.ox - g.fx;
    let (x, y, w, h) = (
        g.ox - fm * 0.18,
        g.oy - fm * 0.18,
        g.cols as f32 * g.cs + fm * 0.36,
        g.rows as f32 * g.cs + fm * 0.36,
    );
    frame_rect(cv, g.fx, g.fy, g.bw, g.bh, (x, y, w, h), surf);
}

/// Cadru dreptunghiular cu suprafața interioară `inner = (x, y, w, h)`.
pub fn frame_rect(
    cv: &mut Cv,
    fx: f32,
    fy: f32,
    bw: f32,
    bh: f32,
    inner: (f32, f32, f32, f32),
    surf: Color,
) {
    let p = cv.cx.pal.clone();
    cv.sc.push(Prim::Rect {
        x: fx,
        y: fy,
        w: bw,
        h: bh,
        r: 12.0,
        fill: Paint::VGrad(p.frame.lighten(0.22), p.frame.darken(0.12)),
        stroke: Some(Stroke {
            color: p.frame.darken(0.45),
            w: 1.4,
        }),
        shadow: 12.0,
    });
    cv.sc.push(Prim::Rect {
        x: fx + 3.0,
        y: fy + 3.0,
        w: bw - 6.0,
        h: bh - 6.0,
        r: 10.0,
        fill: Paint::None,
        stroke: Some(Stroke {
            color: Color(255, 255, 255, 46),
            w: 1.0,
        }),
        shadow: 0.0,
    });
    let (x, y, w, h) = inner;
    cv.sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r: 5.0,
        fill: Paint::VGrad(surf.lighten(0.07), surf.darken(0.06)),
        stroke: Some(Stroke {
            color: p.frame.darken(0.5).a(200),
            w: 1.2,
        }),
        shadow: 0.0,
    });
    texture(cv, x, y, w, h, surf);
}

/// Textură discretă după skin (lemn: fibre, marmură: vene, ardezie: puncte).
pub fn texture(cv: &mut Cv, x: f32, y: f32, w: f32, h: f32, surf: Color) {
    let mut rng = Rng::new((w * 31.0 + h * 17.0) as u32 ^ cv.cx.skin.len() as u32);
    let dark = cv.cx.th.dark;
    match cv.cx.skin {
        "marble" | "ocean" | "slate" => {
            let n = if cv.cx.skin == "slate" { 3 } else { 5 };
            for k in 0..n {
                let mut px = x + 2.0;
                let mut py = y + rng.nextf() * h;
                let mut pts = vec![(px, py)];
                while px < x + w - 4.0 {
                    px = (px + w * (0.12 + rng.nextf() * 0.14)).min(x + w - 2.0);
                    py = (py + (rng.nextf() - 0.5) * h * 0.34).clamp(y + 2.0, y + h - 2.0);
                    pts.push((px, py));
                }
                let col = if k % 2 == 0 {
                    Color(255, 255, 255, if dark { 22 } else { 70 })
                } else {
                    Color(40, 60, 70, if dark { 40 } else { 26 })
                };
                for wnd in pts.windows(2) {
                    cv.sc.line(
                        wnd[0].0,
                        wnd[0].1,
                        wnd[1].0,
                        wnd[1].1,
                        1.0 + rng.nextf() * 1.4,
                        col,
                    );
                }
            }
        }
        _ => {
            // fibre de lemn
            let n = ((h / 5.0) as usize).clamp(6, 70);
            for i in 0..n {
                let ly = y + (i as f32 + rng.nextf()) * h / n as f32;
                let x0 = x + rng.nextf() * w * 0.3;
                let x1 = (x0 + w * (0.35 + rng.nextf() * 0.65)).min(x + w);
                let a = (8.0 + rng.nextf() * 16.0) as u8;
                let col = if rng.nextf() > 0.45 {
                    Color(0, 0, 0, a)
                } else {
                    Color(255, 255, 255, a / 2 + if dark { 0 } else { 6 })
                };
                cv.sc.line(
                    x0,
                    ly,
                    x1,
                    ly + (rng.nextf() - 0.5) * 3.0,
                    0.8 + rng.nextf() * 0.8,
                    col,
                );
            }
        }
    }
    let _ = surf;
}

pub fn label_color(cv: &Cv) -> Color {
    cv.cx.pal.frame.lighten(0.74)
}

/// Coordonate pe margine: litere jos, cifre în stânga (din numele celulelor).
pub fn coords(cv: &mut Cv, g: &Geo, cells: &[Cell], letters_top: bool) {
    let col = label_color(cv);
    let size = (g.cs * 0.3).clamp(9.0, 13.0);
    let fm = g.ox - g.fx;
    let mut done_c = vec![false; g.cols];
    let mut done_r = vec![false; g.rows];
    for c in cells {
        if c.col < g.cols && !done_c[c.col] {
            let t: String = c.name.chars().filter(|x| x.is_alphabetic()).collect();
            if !t.is_empty() && t.chars().count() <= 2 {
                done_c[c.col] = true;
                let (x, _) = g.c(c.col, 0);
                let y = if letters_top {
                    g.fy + fm * 0.5
                } else {
                    g.oy + g.rows as f32 * g.cs + fm * 0.5
                };
                cv.sc.text(x, y, &t, size, col, Align::Center, true);
            }
        }
        if c.row < g.rows && !done_r[c.row] {
            let t: String = c.name.chars().filter(|x| x.is_ascii_digit()).collect();
            if !t.is_empty() && t.len() <= 2 {
                done_r[c.row] = true;
                let (_, y) = g.c(0, c.row);
                cv.sc
                    .text(g.fx + fm * 0.5, y, &t, size, col, Align::Center, true);
            }
        }
    }
}

pub fn stt(cv: &Cv, tok: &str) -> State {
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

pub fn hit_rect(cv: &mut Cv, x: f32, y: f32, w: f32, h: f32, tok: &str) {
    if cv.cx.union.contains(tok) {
        cv.claimed.insert(tok.to_string());
        cv.sc.hit(Shape::Rect(x, y, w, h), tok, None, tok);
    }
}

pub fn hit_circle(cv: &mut Cv, x: f32, y: f32, r: f32, tok: &str) {
    if cv.cx.union.contains(tok) {
        cv.claimed.insert(tok.to_string());
        cv.sc.hit(Shape::Circle(x, y, r), tok, None, tok);
    }
}

/// Evidențieri pe pătrat: ultima mutare, selecție, mutări legale (punct / colțuri).
pub fn sq_marks(cv: &mut Cv, x: f32, y: f32, s: f32, st: State, occupied: bool) {
    let th = cv.cx.th;
    match st {
        State::Last => {
            cv.sc.push(Prim::Rect {
                x,
                y,
                w: s,
                h: s,
                r: 0.0,
                fill: Paint::Solid(th.last.a(110)),
                stroke: Some(Stroke {
                    color: th.last.a(190),
                    w: 1.4,
                }),
                shadow: 0.0,
            });
        }
        State::Selected => {
            cv.sc.push(Prim::Rect {
                x: x + 1.0,
                y: y + 1.0,
                w: s - 2.0,
                h: s - 2.0,
                r: 2.0,
                fill: Paint::Solid(th.last.a(95)),
                stroke: Some(Stroke {
                    color: th.last,
                    w: 2.8,
                }),
                shadow: 0.0,
            });
        }
        State::Hint => {
            if occupied {
                let l = s * 0.26;
                let col = th.hint;
                for (cx, cy, dx, dy) in [
                    (x + 2.0, y + 2.0, 1.0, 1.0),
                    (x + s - 2.0, y + 2.0, -1.0, 1.0),
                    (x + 2.0, y + s - 2.0, 1.0, -1.0),
                    (x + s - 2.0, y + s - 2.0, -1.0, -1.0),
                ] {
                    cv.sc.line(cx, cy, cx + dx * l, cy, 3.0, col);
                    cv.sc.line(cx, cy, cx, cy + dy * l, 3.0, col);
                }
            } else {
                cv.sc.circle(
                    x + s / 2.0,
                    y + s / 2.0,
                    s * 0.13,
                    Paint::Solid(th.hint.a(225)),
                );
                cv.sc.circle_s(
                    x + s / 2.0,
                    y + s / 2.0,
                    s * 0.25,
                    Paint::None,
                    Stroke {
                        color: th.hint.a(110),
                        w: 1.5,
                    },
                    0.0,
                );
            }
        }
        _ => {}
    }
}

/// Evidențieri pe puncte (Go, Xiangqi…): inel în jurul pietrei / punct pe gol.
pub fn pt_marks(cv: &mut Cv, x: f32, y: f32, r: f32, st: State, occupied: bool) {
    let th = cv.cx.th;
    match st {
        State::Last => {
            cv.sc.circle_s(
                x,
                y,
                r + 3.0,
                Paint::None,
                Stroke {
                    color: th.last,
                    w: 3.0,
                },
                0.0,
            );
        }
        State::Selected => {
            cv.sc.circle_s(
                x,
                y,
                r + 4.0,
                Paint::Solid(th.last.a(70)),
                Stroke {
                    color: th.last,
                    w: 3.6,
                },
                0.0,
            );
        }
        State::Hint => {
            if occupied {
                cv.sc.circle_s(
                    x,
                    y,
                    r + 3.0,
                    Paint::None,
                    Stroke {
                        color: th.hint,
                        w: 2.8,
                    },
                    0.0,
                );
            } else {
                cv.sc.circle(x, y, r * 0.3, Paint::Solid(th.hint.a(230)));
                cv.sc.circle_s(
                    x,
                    y,
                    r * 0.58,
                    Paint::None,
                    Stroke {
                        color: th.hint.a(110),
                        w: 1.5,
                    },
                    0.0,
                );
            }
        }
        _ => {}
    }
}

fn mk(cv: &Cv) -> [Color; 5] {
    [
        cv.cx.th.hint,
        cv.cx.th.last,
        cv.cx.th.gold,
        cv.cx.th.ink,
        cv.cx.th.dim,
    ]
}

fn is_empty_ch(c: char) -> bool {
    matches!(c, '.' | ' ' | '+' | '-' | '·' | '_')
}

fn checker(cv: &mut Cv, g: &Geo, cells: &[Cell], dark_sq: &dyn Fn(&Cell) -> bool) {
    let p = cv.cx.pal.clone();
    for c in cells {
        let (x, y) = g.tl(c.col, c.row);
        let col = if dark_sq(c) { p.sq_b } else { p.sq_a };
        cv.sc.rect(
            x,
            y,
            g.cs,
            g.cs,
            0.0,
            Paint::VGrad(col.lighten(0.05).a(236), col.darken(0.06).a(236)),
        );
    }
}

// ───────────────────────── șah / makruk ─────────────────────────

/// Setul de piese al unei table de tip șah (după literele întâlnite).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Set {
    Chess,
    Makruk,
    Shatranj,
    Chaturanga,
    Sittuyin,
}

impl Set {
    pub fn detect(makruk: bool, cells: &[Cell]) -> Set {
        if makruk {
            return Set::Makruk;
        }
        let used: std::collections::BTreeSet<char> = cells
            .iter()
            .filter(|c| c.ch.is_ascii_alphabetic())
            .map(|c| c.ch.to_ascii_lowercase())
            .collect();
        if used.contains(&'f') {
            Set::Shatranj
        } else if used.contains(&'t') || (used.contains(&'m') && used.contains(&'g')) {
            Set::Chaturanga
        } else if (used.contains(&'g') || used.contains(&'e') || used.contains(&'h'))
            && !used.contains(&'q')
            && !used.contains(&'b')
        {
            Set::Sittuyin
        } else {
            Set::Chess
        }
    }
    pub fn kind(&self, ch: char) -> PK {
        let l = ch.to_ascii_lowercase();
        match self {
            Set::Chess => pc::kind_from_letter(ch),
            Set::Makruk => pc::makruk_kind(ch),
            Set::Shatranj => match l {
                'p' => PK::Pawn,
                'r' => PK::Rook,
                'n' => PK::Knight,
                'a' => PK::Khon,
                'f' => PK::Met,
                _ => PK::King,
            },
            Set::Chaturanga => match l {
                'p' => PK::Pawn,
                't' => PK::Rook,
                'a' => PK::Knight,
                'g' => PK::Khon,
                'm' => PK::Met,
                _ => PK::King,
            },
            Set::Sittuyin => match l {
                'k' => PK::King,
                'g' => PK::Met,
                'e' => PK::Khon,
                'h' => PK::Knight,
                'r' => PK::Rook,
                _ => PK::Bia,
            },
        }
    }
}

fn chess(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 62.0);
    let p = cv.cx.pal.clone();
    board_frame(cv, &g, p.sq_a);
    checker(cv, &g, &b.cells, &|c| (c.col + c.row) % 2 == 1);
    chess_like(
        cv,
        &g,
        &b.cells,
        Set::detect(b.kind == Kind::Makruk, &b.cells),
    );
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

/// Piese + evidențieri pentru grile de tip șah (litere; MAJUSCULE = alb).
pub fn chess_like(cv: &mut Cv, g: &Geo, cells: &[Cell], set: Set) {
    let dark = cv.cx.th.dark;
    for c in cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        let occ = c.ch.is_ascii_alphabetic();
        sq_marks(cv, x, y, g.cs, st, occ);
    }
    for c in cells {
        if !c.ch.is_ascii_alphabetic() {
            continue;
        }
        let (cx, cy) = g.c(c.col, c.row);
        pc::chess_piece(
            &mut cv.sc,
            set.kind(c.ch),
            c.ch.is_ascii_uppercase(),
            cx,
            cy + g.cs * 0.02,
            g.cs * 0.9,
            !c.ch.is_ascii_uppercase(),
            dark,
        );
    }
    for c in cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
}

// ───────────────────────── dame ─────────────────────────

fn draughts(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 62.0);
    let p = cv.cx.pal.clone();
    board_frame(cv, &g, p.sq_a);
    let gaps = b.cells.iter().any(|c| c.ch == ' ');
    checker(cv, &g, &b.cells, &|c| {
        if gaps {
            c.ch != ' '
        } else {
            false
        }
    });
    if !gaps {
        // dame turcești: pătrate uniforme, rețea fină
        let lc = p.frame.a(110);
        for i in 0..=g.cols {
            let x = g.ox + i as f32 * g.cs;
            cv.sc.line(x, g.oy, x, g.oy + g.rows as f32 * g.cs, 1.0, lc);
        }
        for j in 0..=g.rows {
            let y = g.oy + j as f32 * g.cs;
            cv.sc.line(g.ox, y, g.ox + g.cols as f32 * g.cs, y, 1.0, lc);
        }
    }
    draughts_pieces(cv, &g, &b.cells);
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

pub fn draughts_pieces(cv: &mut Cv, g: &Geo, cells: &[Cell]) {
    let mkc = mk(cv);
    for c in cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        let occ = matches!(c.ch.to_ascii_lowercase(), 'x' | 'o');
        sq_marks(cv, x, y, g.cs, st, occ);
    }
    for c in cells {
        let low = c.ch.to_ascii_lowercase();
        if low == 'x' || low == 'o' {
            let (cx, cy) = g.c(c.col, c.row);
            pc::draught(
                &mut cv.sc,
                cx,
                cy,
                g.cs * 0.39,
                low == 'x',
                c.ch.is_ascii_uppercase(),
                State::Normal,
                &mkc,
            );
        }
    }
    for c in cells {
        if c.ch != ' ' || cv.cx.union.contains(&c.name) {
            let (x, y) = g.tl(c.col, c.row);
            hit_rect(cv, x, y, g.cs, g.cs, &c.name);
        }
    }
}

// ───────────────────────── Reversi ─────────────────────────

fn felt_color(cv: &Cv) -> Color {
    if cv.cx.th.dark {
        Color::hex(0x1d5a37)
    } else {
        Color::hex(0x2e8050)
    }
}

fn reversi(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 60.0);
    let felt = felt_color(cv);
    board_frame(cv, &g, felt);
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        cv.sc.rect(
            x,
            y,
            g.cs,
            g.cs,
            0.0,
            Paint::VGrad(felt.lighten(0.05), felt.darken(0.05)),
        );
    }
    let lc = Color(0, 0, 0, 90);
    for i in 0..=g.cols {
        let x = g.ox + i as f32 * g.cs;
        cv.sc.line(x, g.oy, x, g.oy + g.rows as f32 * g.cs, 1.2, lc);
    }
    for j in 0..=g.rows {
        let y = g.oy + j as f32 * g.cs;
        cv.sc.line(g.ox, y, g.ox + g.cols as f32 * g.cs, y, 1.2, lc);
    }
    for (cx, cy) in [(2, 2), (6, 2), (2, 6), (6, 6)] {
        if cx < g.cols && cy < g.rows {
            cv.sc.circle(
                g.ox + cx as f32 * g.cs,
                g.oy + cy as f32 * g.cs,
                g.cs * 0.055,
                Paint::Solid(Color(0, 0, 0, 120)),
            );
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        if st == State::Last {
            cv.sc
                .rect(x, y, g.cs, g.cs, 0.0, Paint::Solid(cv.cx.th.last.a(70)));
        }
    }
    for c in &b.cells {
        let (cx, cy) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        match c.ch {
            'X' | 'O' => {
                pc::stone(&mut cv.sc, cx, cy, g.cs * 0.41, c.ch == 'X');
                if st == State::Last {
                    cv.sc.circle_s(
                        cx,
                        cy,
                        g.cs * 0.16,
                        Paint::None,
                        Stroke {
                            color: cv.cx.th.last,
                            w: 2.6,
                        },
                        0.0,
                    );
                }
            }
            _ => pt_marks(
                cv,
                cx,
                cy,
                g.cs * 0.38,
                if st == State::Hint { st } else { State::Normal },
                false,
            ),
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

// ───────────────────────── Go / Gomoku ─────────────────────────

fn star_points(cols: usize, rows: usize) -> Vec<(usize, usize)> {
    if cols != rows {
        return vec![];
    }
    let n = cols;
    let k: Vec<usize> = match n {
        19 => vec![3, 9, 15],
        15 => vec![3, 7, 11],
        13 => vec![3, 6, 9],
        9 => vec![2, 4, 6],
        _ => return vec![],
    };
    let mut v = vec![];
    for &a in &k {
        for &b2 in &k {
            if n == 9 && (a == 4) != (b2 == 4) {
                continue;
            }
            v.push((a, b2));
        }
    }
    v
}

fn tictactoe(cv: &mut Cv, b: &Board) {
    let g = geo(cv, 3, 3, 16.0, 96.0);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    board_frame(cv, &g, p.sq_a.mix(Color::hex(0xf3e6c2), 0.5));
    let ink = if th.dark {
        Color::hex(0x2b1d0c)
    } else {
        Color::hex(0x5a3b15)
    };
    for i in 1..3 {
        let x = g.ox + i as f32 * g.cs;
        let y = g.oy + i as f32 * g.cs;
        cv.sc.line(
            x,
            g.oy + g.cs * 0.1,
            x,
            g.oy + 3.0 * g.cs - g.cs * 0.1,
            4.0,
            ink.a(210),
        );
        cv.sc.line(
            g.ox + g.cs * 0.1,
            y,
            g.ox + 3.0 * g.cs - g.cs * 0.1,
            y,
            4.0,
            ink.a(210),
        );
    }
    for c in &b.cells {
        let (x, y) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        let (tx, ty) = g.tl(c.col, c.row);
        if st == State::Last {
            cv.sc.rect(
                tx + 3.0,
                ty + 3.0,
                g.cs - 6.0,
                g.cs - 6.0,
                6.0,
                Paint::Solid(th.last.a(95)),
            );
        }
        let d = g.cs * 0.26;
        match c.ch {
            'X' => {
                let col = Color::hex(0xc9352b);
                cv.sc.line(x - d, y - d, x + d, y + d, g.cs * 0.12, col);
                cv.sc.line(x - d, y + d, x + d, y - d, g.cs * 0.12, col);
            }
            'O' => {
                cv.sc.circle_s(
                    x,
                    y,
                    d * 1.1,
                    Paint::None,
                    Stroke {
                        color: Color::hex(0x2f62c9),
                        w: g.cs * 0.12,
                    },
                    0.0,
                );
            }
            _ => pt_marks(
                cv,
                x,
                y,
                g.cs * 0.3,
                if st == State::Hint { st } else { State::Normal },
                false,
            ),
        }
        hit_rect(cv, tx, ty, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

fn stones_board(cv: &mut Cv, b: &Board) {
    if b.cols == 3 && b.rows == 3 {
        return tictactoe(cv, b);
    }
    let g = geo(cv, b.cols, b.rows, 20.0, 40.0);
    let p = cv.cx.pal.clone();
    let surf = if cv.cx.skin == "kaya" {
        p.sq_a
    } else {
        p.sq_a.mix(Color::hex(0xdcb260), 0.6)
    };
    board_frame(cv, &g, surf);
    points_board(cv, &g, &b.cells, b.kind == Kind::Go);
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

/// Linii + puncte stea + pietre pe intersecții (Go, Gomoku, Pente, Renju…).
pub fn points_board(cv: &mut Cv, g: &Geo, cells: &[Cell], use_plus: bool) {
    let th = cv.cx.th;
    let line = if th.dark {
        Color::hex(0x2a1d0c).a(230)
    } else {
        Color::hex(0x4a3216).a(215)
    };
    let (x0, y0) = g.c(0, 0);
    let (x1, y1) = g.c(g.cols - 1, g.rows - 1);
    for r in 0..g.rows {
        let (_, y) = g.c(0, r);
        cv.sc.line(
            x0,
            y,
            x1,
            y,
            if r == 0 || r + 1 == g.rows { 1.8 } else { 1.1 },
            line,
        );
    }
    for c in 0..g.cols {
        let (x, _) = g.c(c, 0);
        cv.sc.line(
            x,
            y0,
            x,
            y1,
            if c == 0 || c + 1 == g.cols { 1.8 } else { 1.1 },
            line,
        );
    }
    let mut stars = star_points(g.cols, g.rows);
    if use_plus {
        stars = cells
            .iter()
            .filter(|c| c.ch == '+')
            .map(|c| (c.col, c.row))
            .collect();
    }
    for (c, r) in stars {
        let (x, y) = g.c(c, r);
        cv.sc
            .circle(x, y, (g.cs * 0.09).max(2.0), Paint::Solid(line));
    }
    let rad = g.cs * 0.45;
    for c in cells {
        let (x, y) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        let occ = matches!(c.ch, 'X' | 'O' | 'x' | 'o');
        if !occ {
            pt_marks(
                cv,
                x,
                y,
                g.cs * 0.4,
                if st == State::Hint { st } else { State::Normal },
                false,
            );
            if st == State::Last {
                cv.sc.circle_s(
                    x,
                    y,
                    g.cs * 0.16,
                    Paint::None,
                    Stroke {
                        color: th.last,
                        w: 2.4,
                    },
                    0.0,
                );
            }
            continue;
        }
        let black = matches!(c.ch, 'X' | 'x');
        pc::stone(&mut cv.sc, x, y, rad, black);
        if st == State::Last {
            let col = if black {
                Color::hex(0xf2d27a)
            } else {
                Color::hex(0xb3261e)
            };
            cv.sc.circle_s(
                x,
                y,
                rad * 0.46,
                Paint::None,
                Stroke { color: col, w: 2.4 },
                0.0,
            );
        } else if st == State::Selected || st == State::Hint {
            pt_marks(cv, x, y, rad, st, true);
        }
    }
    for c in cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
}

// ───────────────────────── Xiangqi / Janggi ─────────────────────────

fn tick(cv: &mut Cv, x: f32, y: f32, cs: f32, left: bool, right: bool, col: Color) {
    let d = cs * 0.09;
    let l = cs * 0.2;
    for (sx, ok) in [(-1.0f32, left), (1.0, right)] {
        if !ok {
            continue;
        }
        for sy in [-1.0f32, 1.0] {
            let (cx, cy) = (x + sx * d, y + sy * d);
            cv.sc.line(cx, cy, cx + sx * l, cy, 1.3, col);
            cv.sc.line(cx, cy, cx, cy + sy * l, 1.3, col);
        }
    }
}

fn xiangqi(cv: &mut Cv, b: &Board) {
    let jang = b.kind == Kind::Janggi;
    let g = geo(cv, b.cols, b.rows, 20.0, 54.0);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let surf = p.sq_a.mix(Color::hex(0xe2bd78), 0.55);
    board_frame(cv, &g, surf);
    let line = if th.dark {
        Color::hex(0x2b1d0c)
    } else {
        Color::hex(0x5a3b15)
    }
    .a(225);
    let (x0, y0) = g.c(0, 0);
    let (x1, y1) = g.c(g.cols - 1, g.rows - 1);
    let half = if b.rows == 10 { 4 } else { b.rows / 2 - 1 };
    if !jang {
        // râul
        let (_, ya) = g.c(0, half);
        let (_, yb) = g.c(0, half + 1);
        cv.sc.rect(
            x0,
            ya,
            x1 - x0,
            yb - ya,
            0.0,
            Paint::Solid(Color(70, 140, 170, if th.dark { 40 } else { 54 })),
        );
        cv.sc.text(
            (x0 + x1) / 2.0,
            (ya + yb) / 2.0,
            "~  ~  R Â U L  ~  ~",
            (g.cs * 0.34).clamp(9.0, 18.0),
            line.a(190),
            Align::Center,
            true,
        );
    }
    for r in 0..g.rows {
        let (_, y) = g.c(0, r);
        cv.sc.line(x0, y, x1, y, 1.2, line);
    }
    for c in 0..g.cols {
        let (x, _) = g.c(c, 0);
        if jang || c == 0 || c + 1 == g.cols {
            cv.sc.line(x, y0, x, y1, 1.2, line);
        } else {
            let (_, ya) = g.c(0, half);
            let (_, yb) = g.c(0, half + 1);
            cv.sc.line(x, y0, x, ya, 1.2, line);
            cv.sc.line(x, yb, x, y1, 1.2, line);
        }
    }
    // cadru gros
    cv.sc.push(Prim::Rect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
        r: 0.0,
        fill: Paint::None,
        stroke: Some(Stroke {
            color: line,
            w: 2.2,
        }),
        shadow: 0.0,
    });
    // palate
    let (pc0, pc2) = (3usize, 5usize);
    for (r0, r1) in [(0usize, 2usize), (b.rows - 3, b.rows - 1)] {
        let (ax, ay) = g.c(pc0, r0);
        let (bx, by) = g.c(pc2, r1);
        let (cx, cy) = g.c(pc2, r0);
        let (dx, dy) = g.c(pc0, r1);
        cv.sc.line(ax, ay, bx, by, 1.2, line);
        cv.sc.line(cx, cy, dx, dy, 1.2, line);
    }
    // semne de poziție (soldați, tunuri)
    if !jang {
        for (c, r) in [(1usize, 2usize), (7, 2), (1, b.rows - 3), (7, b.rows - 3)] {
            let (x, y) = g.c(c, r);
            tick(cv, x, y, g.cs, true, true, line);
        }
        for r in [3usize, b.rows - 4] {
            for c in [0usize, 2, 4, 6, 8] {
                let (x, y) = g.c(c, r);
                tick(cv, x, y, g.cs, c > 0, c + 1 < g.cols, line);
            }
        }
    }
    let mkc = mk(cv);
    for c in &b.cells {
        let (x, y) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        let occ = c.ch.is_ascii_alphabetic();
        if !occ {
            pt_marks(
                cv,
                x,
                y,
                g.cs * 0.4,
                if st == State::Hint { st } else { State::Normal },
                false,
            );
            continue;
        }
        if st == State::Last || st == State::Selected {
            cv.sc.circle(
                x,
                y,
                g.cs * 0.52,
                Paint::Solid(th.last.a(if st == State::Last { 110 } else { 150 })),
            );
        }
        let up = c.ch.is_ascii_uppercase();
        let l = c.ch.to_ascii_uppercase().to_string();
        let r = g.cs * 0.43;
        if jang {
            let rank = match c.ch.to_ascii_lowercase() {
                'g' | 'k' => 0,
                'r' | 'c' => 1,
                'h' | 'e' => 2,
                's' | 'a' => 3,
                _ => 4,
            };
            pc::janggi_piece(&mut cv.sc, x, y, r, up, &l, rank, State::Normal, &mkc);
        } else {
            pc::xiangqi_piece(&mut cv.sc, x, y, r, up, &l, State::Normal, &mkc);
        }
        if st == State::Hint {
            pt_marks(cv, x, y, r, st, true);
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

// ───────────────────────── Shogi ─────────────────────────

fn shogi_rank(l: char) -> usize {
    match l.to_ascii_uppercase() {
        'K' => 0,
        'R' | 'B' => 1,
        'G' => 2,
        'S' => 3,
        'N' => 4,
        'L' => 5,
        _ => 5,
    }
}

fn shogi_tray(cv: &mut Cv, b: &Board, g: &Geo, y: f32, gote: bool) {
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let mkc = mk(cv);
    let tray_h = g.cs * 1.08;
    cv.sc.push(Prim::Rect {
        x: g.fx,
        y,
        w: g.bw,
        h: tray_h,
        r: 10.0,
        fill: Paint::VGrad(p.panel.mix(p.frame, 0.12), p.panel.mix(p.frame, 0.26)),
        stroke: Some(Stroke {
            color: p.frame.a(160),
            w: 1.2,
        }),
        shadow: 4.0,
    });
    let who = if gote { "gote" } else { "sente" };
    cv.sc
        .text(g.fx + 10.0, y + 9.0, who, 10.0, p.dim, Align::Left, true);
    let hand: Vec<&Cell> = b
        .cells
        .iter()
        .filter(|c| (c.row == 0) == gote && (c.row == 0 || c.row == 10) && c.name.contains('*'))
        .collect();
    let slot = (g.bw - 24.0) / 7.0;
    for c in hand {
        let sx = g.fx + 12.0 + (c.col as f32 - 1.0 + 0.5) * slot;
        let sy = y + tray_h * 0.56;
        let letter = c
            .name
            .trim_start_matches(['S', 'G'])
            .trim_start_matches(':')
            .chars()
            .next()
            .unwrap_or('P');
        let rank = shogi_rank(letter);
        let ts = (g.cs * 0.78).min(slot * 0.95);
        if c.num > 0 {
            let st = stt(cv, &c.name);
            pc::shogi_tile(
                &mut cv.sc,
                sx,
                sy,
                ts,
                gote,
                &letter.to_string(),
                false,
                rank,
                st,
                &mkc,
            );
            if c.num > 1 {
                cv.sc.circle_s(
                    sx + ts * 0.34,
                    sy - ts * 0.34,
                    ts * 0.2,
                    Paint::Solid(th.accent),
                    Stroke {
                        color: Color(255, 255, 255, 220),
                        w: 1.2,
                    },
                    0.0,
                );
                cv.sc.text(
                    sx + ts * 0.34,
                    sy - ts * 0.34,
                    &c.num.to_string(),
                    ts * 0.26,
                    Color(255, 255, 255, 255),
                    Align::Center,
                    true,
                );
            }
            hit_rect(cv, sx - slot / 2.0, y, slot, tray_h, &c.name);
        } else {
            cv.sc.circle_s(
                sx,
                sy,
                ts * 0.3,
                Paint::None,
                Stroke {
                    color: p.dim.a(70),
                    w: 1.0,
                },
                0.0,
            );
        }
    }
}

fn shogi(cv: &mut Cv, b: &Board) {
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let mkc = mk(cv);
    let g = geo(cv, 9, 9, 18.0, 50.0);
    let tray_h = g.cs * 1.08;
    let _ = (&p, &mkc);
    let gy = cv.y + 2.0;
    shogi_tray(cv, b, &g, gy, true);
    cv.y = gy + tray_h + 8.0;
    let g = geo(cv, 9, 9, 18.0, 50.0);
    let surf = p.sq_a.mix(Color::hex(0xe6b960), 0.6);
    board_frame(cv, &g, surf);
    let line = if th.dark {
        Color::hex(0x2b1d0c)
    } else {
        Color::hex(0x5a3b15)
    }
    .a(225);
    for i in 0..=9 {
        let x = g.ox + i as f32 * g.cs;
        cv.sc.line(
            x,
            g.oy,
            x,
            g.oy + 9.0 * g.cs,
            if i == 0 || i == 9 { 2.0 } else { 1.1 },
            line,
        );
        let y = g.oy + i as f32 * g.cs;
        cv.sc.line(
            g.ox,
            y,
            g.ox + 9.0 * g.cs,
            y,
            if i == 0 || i == 9 { 2.0 } else { 1.1 },
            line,
        );
    }
    for (a, c2) in [(3, 3), (3, 6), (6, 3), (6, 6)] {
        cv.sc.circle(
            g.ox + a as f32 * g.cs,
            g.oy + c2 as f32 * g.cs,
            g.cs * 0.07,
            Paint::Solid(line),
        );
    }
    let board_cells: Vec<&Cell> = b
        .cells
        .iter()
        .filter(|c| (1..=9).contains(&c.row))
        .collect();
    for c in &board_cells {
        let (x, y) = g.tl(c.col, c.row - 1);
        let st = stt(cv, &c.name);
        sq_marks(cv, x, y, g.cs, st, c.ch.is_ascii_alphabetic());
    }
    for c in &board_cells {
        if !c.ch.is_ascii_alphabetic() {
            continue;
        }
        let (cx, cy) = g.c(c.col, c.row - 1);
        pc::shogi_tile(
            &mut cv.sc,
            cx,
            cy,
            g.cs * 0.9,
            c.ch.is_ascii_lowercase(),
            &c.ch.to_ascii_uppercase().to_string(),
            c.num == 1,
            shogi_rank(c.ch),
            State::Normal,
            &mkc,
        );
    }
    for c in &board_cells {
        let (x, y) = g.tl(c.col, c.row - 1);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    // coordonate: coloane sus (9..1), rânduri a..i la dreapta
    let col = label_color(cv);
    let size = (g.cs * 0.3).clamp(9.0, 13.0);
    let fm = g.ox - g.fx;
    for k in 0..9 {
        cv.sc.text(
            g.ox + (k as f32 + 0.5) * g.cs,
            g.fy + fm * 0.5,
            &(9 - k).to_string(),
            size,
            col,
            Align::Center,
            true,
        );
        cv.sc.text(
            g.fx + g.bw - fm * 0.5,
            g.oy + (k as f32 + 0.5) * g.cs,
            &((b'a' + k as u8) as char).to_string(),
            size,
            col,
            Align::Center,
            true,
        );
    }
    finish(cv, &g);
    let sy = cv.y;
    let g2 = Geo {
        fx: g.fx,
        bw: g.bw,
        ..g
    };
    shogi_tray(cv, b, &g2, sy, false);
    cv.y = sy + tray_h + 8.0;
}

// ───────────────────────── Dara ─────────────────────────

fn dara(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 18.0, 66.0);
    let th = cv.cx.th;
    let surf = if th.dark {
        Color::hex(0x6c4a2b)
    } else {
        Color::hex(0xcf9a62)
    };
    board_frame(cv, &g, surf);
    for c in &b.cells {
        let (cx, cy) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        // groapă săpată în lut
        cv.sc.push(Prim::Circle {
            x: cx,
            y: cy,
            r: g.cs * 0.43,
            fill: Paint::Radial(surf.darken(0.5), surf.darken(0.16)),
            stroke: Some(Stroke {
                color: Color(255, 255, 255, 50),
                w: 1.2,
            }),
            shadow: 0.0,
        });
        if st == State::Last {
            cv.sc.circle_s(
                cx,
                cy,
                g.cs * 0.46,
                Paint::None,
                Stroke {
                    color: th.last,
                    w: 3.0,
                },
                0.0,
            );
        }
        match c.ch {
            'X' | 'O' => {
                let (hi, lo) = if c.ch == 'X' {
                    (Color::hex(0x6a7be0), Color::hex(0x1b2570))
                } else {
                    (Color::hex(0xffc874), Color::hex(0xc2680e))
                };
                cv.sc.push(Prim::Circle {
                    x: cx,
                    y: cy + 1.5,
                    r: g.cs * 0.34,
                    fill: Paint::Solid(Color(0, 0, 0, 70)),
                    stroke: None,
                    shadow: 3.0,
                });
                cv.sc.push(Prim::Circle {
                    x: cx,
                    y: cy,
                    r: g.cs * 0.34,
                    fill: Paint::Radial(hi, lo),
                    stroke: Some(Stroke {
                        color: lo.darken(0.5),
                        w: 1.2,
                    }),
                    shadow: 0.0,
                });
                cv.sc.circle_s(
                    cx,
                    cy,
                    g.cs * 0.2,
                    Paint::None,
                    Stroke {
                        color: Color(255, 255, 255, 80),
                        w: 1.2,
                    },
                    0.0,
                );
                if st == State::Hint || st == State::Selected {
                    pt_marks(cv, cx, cy, g.cs * 0.34, st, true);
                }
            }
            _ => pt_marks(
                cv,
                cx,
                cy,
                g.cs * 0.42,
                if st == State::Hint { st } else { State::Normal },
                false,
            ),
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

// ───────────────────────── Amazoane / Izolare ─────────────────────────

fn amazons(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 58.0);
    let p = cv.cx.pal.clone();
    board_frame(cv, &g, p.sq_a);
    checker(cv, &g, &b.cells, &|c| (c.col + c.row) % 2 == 1);
    let dark = cv.cx.th.dark;
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        if c.ch == '#' {
            // pătrat ars / scos
            let ink = Color::hex(0x2a1e14);
            cv.sc.push(Prim::Rect {
                x: x + 2.0,
                y: y + 2.0,
                w: g.cs - 4.0,
                h: g.cs - 4.0,
                r: 4.0,
                fill: Paint::VGrad(ink.lighten(0.08), ink),
                stroke: Some(Stroke {
                    color: Color(0, 0, 0, 150),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            let (cx, cy) = g.c(c.col, c.row);
            let d = g.cs * 0.2;
            cv.sc
                .line(cx - d, cy - d, cx + d, cy + d, 2.2, Color::hex(0xe0742a));
            cv.sc
                .line(cx - d, cy + d, cx + d, cy - d, 2.2, Color::hex(0xe0742a));
        } else {
            sq_marks(cv, x, y, g.cs, st, c.ch == 'X' || c.ch == 'O');
        }
    }
    for c in &b.cells {
        if c.ch == 'X' || c.ch == 'O' {
            let (cx, cy) = g.c(c.col, c.row);
            pc::chess_piece(
                &mut cv.sc,
                PK::Queen,
                c.ch == 'X',
                cx,
                cy + g.cs * 0.02,
                g.cs * 0.9,
                false,
                dark,
            );
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

// ───────────────────────── Linii de acțiune / Străpungere ─────────────────────────

fn discs_board(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 60.0);
    let p = cv.cx.pal.clone();
    board_frame(cv, &g, p.sq_a);
    checker(cv, &g, &b.cells, &|c| (c.col + c.row) % 2 == 1);
    let mkc = mk(cv);
    let strap = b.kind == Kind::Strapungere;
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        sq_marks(cv, x, y, g.cs, st, c.ch == 'X' || c.ch == 'O');
    }
    for c in &b.cells {
        if c.ch != 'X' && c.ch != 'O' {
            continue;
        }
        let (cx, cy) = g.c(c.col, c.row);
        if strap {
            pc::draught(
                &mut cv.sc,
                cx,
                cy,
                g.cs * 0.38,
                c.ch == 'X',
                false,
                State::Normal,
                &mkc,
            );
            // săgeată de înaintare
            let up = c.ch == 'X';
            let d = if up { -1.0 } else { 1.0 };
            let col = if c.ch == 'X' {
                Color::hex(0x7a5a1c)
            } else {
                Color::hex(0xf6d8a0)
            };
            let s = g.cs * 0.14;
            cv.sc.push(Prim::Poly {
                pts: vec![
                    (cx - s, cy + d * s * 0.5),
                    (cx, cy - d * s * 0.9),
                    (cx + s, cy + d * s * 0.5),
                    (cx, cy + d * s * 0.05),
                ],
                fill: Paint::Solid(col),
                stroke: None,
                shadow: 0.0,
            });
        } else {
            pc::stone(&mut cv.sc, cx, cy, g.cs * 0.39, c.ch == 'X');
            cv.sc.circle_s(
                cx,
                cy,
                g.cs * 0.25,
                Paint::None,
                Stroke {
                    color: if c.ch == 'X' {
                        Color(255, 255, 255, 60)
                    } else {
                        Color(0, 0, 0, 50)
                    },
                    w: 1.2,
                },
                0.0,
            );
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

// ───────────────────────── Konane ─────────────────────────

fn konane(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 60.0);
    let p = cv.cx.pal.clone();
    board_frame(cv, &g, p.sq_a);
    checker(cv, &g, &b.cells, &|c| (c.col + c.row) % 2 == 1);
    let th = cv.cx.th;
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        sq_marks(cv, x, y, g.cs, st, c.ch == 'X' || c.ch == 'O');
    }
    for c in &b.cells {
        if c.ch == 'X' || c.ch == 'O' {
            let (cx, cy) = g.c(c.col, c.row);
            pc::stone(&mut cv.sc, cx, cy, g.cs * 0.4, c.ch == 'X');
        } else {
            // loc gol (piatra ridicată)
            let (cx, cy) = g.c(c.col, c.row);
            cv.sc.circle_s(
                cx,
                cy,
                g.cs * 0.38,
                Paint::None,
                Stroke {
                    color: th.dim.a(40),
                    w: 1.0,
                },
                0.0,
            );
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

// ───────────────────────── Hasami Shogi ─────────────────────────

fn hasami(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 56.0);
    let p = cv.cx.pal.clone();
    board_frame(cv, &g, p.sq_a);
    checker(cv, &g, &b.cells, &|c| (c.col + c.row) % 2 == 1);
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let st = stt(cv, &c.name);
        sq_marks(cv, x, y, g.cs, st, c.ch == 'X' || c.ch == 'O');
    }
    for c in &b.cells {
        if c.ch != 'X' && c.ch != 'O' {
            continue;
        }
        let (cx, cy) = g.c(c.col, c.row);
        pawn_tile(cv, cx, cy, g.cs * 0.86, c.ch == 'O');
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

/// Dală de pion (pentagon lat, două tonuri): `down` = vârful în jos.
pub fn pawn_tile(cv: &mut Cv, cx: f32, cy: f32, s: f32, down: bool) {
    let (top, bot, edge) = if down {
        (
            Color::hex(0x5b4a38),
            Color::hex(0x251a10),
            Color::hex(0x0e0904),
        )
    } else {
        (
            Color::hex(0xfcefc9),
            Color::hex(0xd8b878),
            Color::hex(0x5a3b15),
        )
    };
    let pts: Vec<(f32, f32)> = [
        (0.0, -0.42),
        (0.3, -0.24),
        (0.36, 0.4),
        (-0.36, 0.4),
        (-0.3, -0.24),
    ]
    .iter()
    .map(|&(x, y)| (cx + x * s, cy + (if down { -y } else { y }) * s))
    .collect();
    if down {
        cv.sc.push(Prim::Poly {
            pts: pts.clone(),
            fill: Paint::None,
            stroke: Some(Stroke {
                color: Color(240, 230, 205, 80),
                w: 3.0,
            }),
            shadow: 0.0,
        });
    }
    cv.sc.push(Prim::Poly {
        pts,
        fill: Paint::VGrad(top, bot),
        stroke: Some(Stroke {
            color: edge,
            w: 1.3,
        }),
        shadow: 3.0,
    });
    let inner: Vec<(f32, f32)> = [
        (0.0, -0.28),
        (0.2, -0.16),
        (0.24, 0.28),
        (-0.24, 0.28),
        (-0.2, -0.16),
    ]
    .iter()
    .map(|&(x, y)| (cx + x * s, cy + (if down { -y } else { y }) * s))
    .collect();
    cv.sc.push(Prim::Poly {
        pts: inner,
        fill: Paint::None,
        stroke: Some(Stroke {
            color: Color(255, 255, 255, if down { 50 } else { 90 }),
            w: 1.0,
        }),
        shadow: 0.0,
    });
}

// ───────────────────────── Fanorona / Tigri / Alquerque ─────────────────────────

fn diag_board(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 56.0);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    board_frame(cv, &g, p.sq_a.mix(Color::hex(0xe2bd78), 0.4));
    let line = if th.dark {
        Color::hex(0x2b1d0c)
    } else {
        Color::hex(0x5a3b15)
    }
    .a(225);
    let (x0, y0) = g.c(0, 0);
    let (x1, y1) = g.c(g.cols - 1, g.rows - 1);
    for r in 0..g.rows {
        let (_, y) = g.c(0, r);
        cv.sc.line(x0, y, x1, y, 1.3, line);
    }
    for c in 0..g.cols {
        let (x, _) = g.c(c, 0);
        cv.sc.line(x, y0, x, y1, 1.3, line);
    }
    for r in 0..g.rows - 1 {
        for c in 0..g.cols {
            if (g.rows - 1 - r + c).is_multiple_of(2) {
                let (ax, ay) = g.c(c, r);
                if c + 1 < g.cols {
                    let (bx, by) = g.c(c + 1, r + 1);
                    cv.sc.line(ax, ay, bx, by, 1.3, line);
                }
                if c > 0 {
                    let (bx, by) = g.c(c - 1, r + 1);
                    cv.sc.line(ax, ay, bx, by, 1.3, line);
                }
            }
        }
    }
    let tigers = b.kind == Kind::Tigers;
    for c in &b.cells {
        let (x, y) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        let rad = g.cs * 0.36;
        match (tigers, c.ch) {
            (true, 'T') => {
                tiger(cv, x, y, rad);
                pt_marks(cv, x, y, rad, st, true);
            }
            (true, 'G') => {
                goat(cv, x, y, rad);
                pt_marks(cv, x, y, rad, st, true);
            }
            (_, 'X') | (_, 'O') => {
                pc::stone(&mut cv.sc, x, y, rad, c.ch == 'O');
                pt_marks(
                    cv,
                    x,
                    y,
                    rad,
                    if st == State::Hint || st == State::Selected || st == State::Last {
                        st
                    } else {
                        State::Normal
                    },
                    true,
                );
            }
            _ => {
                cv.sc.circle(x, y, g.cs * 0.055, Paint::Solid(line));
                pt_marks(
                    cv,
                    x,
                    y,
                    g.cs * 0.4,
                    if st == State::Hint || st == State::Last {
                        st
                    } else {
                        State::Normal
                    },
                    false,
                );
            }
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

fn tiger(cv: &mut Cv, x: f32, y: f32, r: f32) {
    cv.sc.push(Prim::Circle {
        x,
        y: y + r * 0.14,
        r,
        fill: Paint::Solid(Color(0, 0, 0, 70)),
        stroke: None,
        shadow: 3.0,
    });
    // urechi
    for s in [-1.0f32, 1.0] {
        cv.sc.push(Prim::Poly {
            pts: vec![
                (x + s * r * 0.45, y - r * 0.7),
                (x + s * r * 0.95, y - r * 0.82),
                (x + s * r * 0.85, y - r * 0.3),
            ],
            fill: Paint::Solid(Color::hex(0xe98a1e)),
            stroke: Some(Stroke {
                color: Color::hex(0x2a1608),
                w: 1.2,
            }),
            shadow: 0.0,
        });
    }
    cv.sc.push(Prim::Circle {
        x,
        y,
        r,
        fill: Paint::Radial(Color::hex(0xffc15a), Color::hex(0xd9740d)),
        stroke: Some(Stroke {
            color: Color::hex(0x2a1608),
            w: 1.4,
        }),
        shadow: 0.0,
    });
    let ink = Color::hex(0x2a1608);
    for s in [-1.0f32, 1.0] {
        cv.sc.push(Prim::Poly {
            pts: vec![
                (x + s * r * 0.18, y - r * 0.9),
                (x + s * r * 0.38, y - r * 0.5),
                (x + s * r * 0.1, y - r * 0.55),
            ],
            fill: Paint::Solid(ink),
            stroke: None,
            shadow: 0.0,
        });
        cv.sc.push(Prim::Poly {
            pts: vec![
                (x + s * r * 0.95, y - r * 0.1),
                (x + s * r * 0.55, y - r * 0.02),
                (x + s * r * 0.9, y + r * 0.25),
            ],
            fill: Paint::Solid(ink),
            stroke: None,
            shadow: 0.0,
        });
        cv.sc
            .circle(x + s * r * 0.3, y - r * 0.12, r * 0.09, Paint::Solid(ink));
    }
    cv.sc.push(Prim::Poly {
        pts: vec![
            (x - r * 0.14, y + r * 0.12),
            (x + r * 0.14, y + r * 0.12),
            (x, y + r * 0.28),
        ],
        fill: Paint::Solid(ink),
        stroke: None,
        shadow: 0.0,
    });
    cv.sc.line(x, y + r * 0.28, x, y + r * 0.45, 1.2, ink);
    cv.sc
        .line(x - r * 0.2, y + r * 0.55, x, y + r * 0.45, 1.2, ink);
    cv.sc
        .line(x + r * 0.2, y + r * 0.55, x, y + r * 0.45, 1.2, ink);
}

fn goat(cv: &mut Cv, x: f32, y: f32, r: f32) {
    cv.sc.push(Prim::Circle {
        x,
        y: y + r * 0.14,
        r,
        fill: Paint::Solid(Color(0, 0, 0, 70)),
        stroke: None,
        shadow: 3.0,
    });
    // coarne
    for s in [-1.0f32, 1.0] {
        let pts: Vec<(f32, f32)> = pc::arc_pts(
            x + s * r * 0.55,
            y - r * 0.4,
            r * 0.5,
            if s < 0.0 { 200.0 } else { -20.0 },
            if s < 0.0 { 330.0 } else { 110.0 },
            8,
        );
        for w in pts.windows(2) {
            cv.sc.line(
                w[0].0,
                w[0].1,
                w[1].0,
                w[1].1,
                r * 0.16,
                Color::hex(0x6b5a3e),
            );
        }
    }
    cv.sc.push(Prim::Circle {
        x,
        y,
        r,
        fill: Paint::Radial(Color::hex(0xffffff), Color::hex(0xcfc6b0)),
        stroke: Some(Stroke {
            color: Color::hex(0x4f4430),
            w: 1.4,
        }),
        shadow: 0.0,
    });
    let ink = Color::hex(0x3a2f1c);
    for s in [-1.0f32, 1.0] {
        cv.sc
            .circle(x + s * r * 0.32, y - r * 0.12, r * 0.09, Paint::Solid(ink));
    }
    cv.sc.push(Prim::Poly {
        pts: vec![
            (x - r * 0.28, y + r * 0.3),
            (x + r * 0.28, y + r * 0.3),
            (x, y + r * 0.82),
        ],
        fill: Paint::Solid(Color::hex(0xe9e0cb)),
        stroke: Some(Stroke { color: ink, w: 1.0 }),
        shadow: 0.0,
    });
}

// ───────────────────────── Surakarta ─────────────────────────

fn surakarta(cv: &mut Cv, b: &Board) {
    // arcurile din colțuri ies cu 2 celule în afara grilei: marginea cadrului le cuprinde
    let cs = ((cv.w - 2.0 * M - 16.0) / (b.cols as f32 + 4.6)).clamp(14.0, 48.0);
    let g = geo(cv, b.cols, b.rows, 2.3 * cs + 4.0, cs);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    board_frame(cv, &g, p.sq_a.mix(Color::hex(0xe2bd78), 0.4));
    let thin = if th.dark {
        Color::hex(0x2b1d0c)
    } else {
        Color::hex(0x5a3b15)
    }
    .a(190);
    let small = Color::hex(0xc8382e).a(235);
    let big = Color::hex(0x2f62c9).a(235);
    let (n, m) = (b.rows - 1, b.cols - 1);
    let lw = (g.cs * 0.055).max(2.0);
    for r in 0..b.rows {
        let (xa, y) = g.c(0, r);
        let (xb, _) = g.c(m, r);
        let (col, w) = match r {
            1 | 4 => (small, lw),
            2 | 3 => (big, lw),
            _ => (thin, 1.2),
        };
        cv.sc.line(xa, y, xb, y, w, col);
    }
    for c in 0..b.cols {
        let (x, ya) = g.c(c, 0);
        let (_, yb) = g.c(c, n);
        let (col, w) = match c {
            1 | 4 => (small, lw),
            2 | 3 => (big, lw),
            _ => (thin, 1.2),
        };
        cv.sc.line(x, ya, x, yb, w, col);
    }
    // arcurile din colțuri (270° în jurul fiecărui colț)
    let corners = [
        (g.c(0, 0), 90.0f32, 1.0f32),
        (g.c(m, 0), 90.0, -1.0),
        (g.c(0, n), -90.0, -1.0),
        (g.c(m, n), -90.0, 1.0),
    ];
    for ((cx, cy), a0, dir) in corners {
        for (rad, col) in [(1.0f32, small), (2.0, big)] {
            let pts = pc::arc_pts(cx, cy, g.cs * rad, a0, a0 + dir * 270.0, 48);
            for w in pts.windows(2) {
                cv.sc.line(w[0].0, w[0].1, w[1].0, w[1].1, lw, col);
            }
        }
    }
    for c in &b.cells {
        let (x, y) = g.c(c.col, c.row);
        let st = stt(cv, &c.name);
        let rad = g.cs * 0.34;
        match c.ch {
            'X' | 'O' => {
                pc::stone(&mut cv.sc, x, y, rad, c.ch == 'O');
                cv.sc.circle_s(
                    x,
                    y,
                    rad * 0.55,
                    Paint::None,
                    Stroke {
                        color: if c.ch == 'O' {
                            Color(255, 255, 255, 70)
                        } else {
                            Color(0, 0, 0, 60)
                        },
                        w: 1.2,
                    },
                    0.0,
                );
                if st != State::Normal {
                    pt_marks(cv, x, y, rad, st, true);
                }
            }
            _ => {
                cv.sc.circle(x, y, g.cs * 0.06, Paint::Solid(thin));
                pt_marks(
                    cv,
                    x,
                    y,
                    g.cs * 0.4,
                    if st == State::Hint || st == State::Last {
                        st
                    } else {
                        State::Normal
                    },
                    false,
                );
            }
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}

// ───────────────────────── grile generice (doc::Grid) ─────────────────────────

/// Încearcă să deseneze o grilă generică din familia „board” cu aspect de joc de masă:
/// șah-like (siluete), dame-like (discuri), pietre (X/O). Întoarce `false` dacă nu
/// recunoaște grila (se folosește desenul generic).
pub fn try_grid(cv: &mut Cv, g: &Grid) -> bool {
    if cv.cx.fam != "board"
        || g.ragged
        || g.rows() < 3
        || g.cols() < 3
        || g.rows() > 26
        || g.cols() > 26
    {
        return false;
    }
    // toate celulele: un singur caracter, cu nume
    let mut cells = Vec::new();
    for (r, row) in g.cells.iter().enumerate() {
        if row.len() != g.cols() {
            return false;
        }
        for (c, t) in row.iter().enumerate() {
            let mut it = t.chars();
            let (Some(ch), None) = (it.next(), it.next()) else {
                return false;
            };
            let name = g
                .names
                .get(r)
                .and_then(|n| n.get(c))
                .cloned()
                .unwrap_or_default();
            if name.is_empty() {
                return false;
            }
            cells.push(Cell {
                name,
                col: c,
                row: r,
                ch,
                num: 0,
            });
        }
    }
    if cells.len() == 9 && cells.iter().all(|c| matches!(c.ch, 'X' | 'O' | '0' | '.')) {
        for c in &mut cells {
            if c.ch == '0' {
                c.ch = 'O';
            }
        }
    }
    let used: std::collections::BTreeSet<char> = cells
        .iter()
        .map(|c| c.ch)
        .filter(|c| !is_empty_ch(*c))
        .collect();
    if used.is_empty() {
        return false;
    }
    let chess_set = "KQRBNPkqrbnp";
    let all_chess = used.iter().all(|c| chess_set.contains(*c));
    let xo = used
        .iter()
        .all(|c| matches!(c, 'X' | 'O' | 'x' | 'o' | '#'));
    let b = Board {
        kind: Kind::Chess,
        cols: g.cols(),
        rows: g.rows(),
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    };
    if (b.cols < 4 || b.rows < 4) && !xo {
        return false;
    }
    if all_chess && used.iter().any(|c| matches!(c, 'K' | 'k')) && b.cols == 8 && b.rows == 8 {
        chess(cv, &b);
        return true;
    }
    if is_tafl(&used) {
        tafl(cv, &b);
        return true;
    }
    if xo && b.cols == 3 && b.rows == 3 && !used.contains(&'#') {
        tictactoe(cv, &b);
        return true;
    }
    if xo && (b.cols < 4 || b.rows < 4) {
        return false;
    }
    if xo {
        let skin = cv.cx.skin;
        let hex_like = matches!(b.cols, 13 | 15 | 19);
        let lines = hex_like || skin == "kaya" || b.cells.iter().any(|c| c.ch == '+');
        if lines && !used.contains(&'#') {
            let geo_ = geo(cv, b.cols, b.rows, 20.0, 40.0);
            let p = cv.cx.pal.clone();
            board_frame(cv, &geo_, p.sq_a.mix(Color::hex(0xdcb260), 0.55));
            points_board(cv, &geo_, &b.cells, false);
            coords(cv, &geo_, &b.cells, false);
            finish(cv, &geo_);
            return true;
        }
        let geo_ = geo(cv, b.cols, b.rows, 20.0, 58.0);
        let p = cv.cx.pal.clone();
        board_frame(cv, &geo_, p.sq_a);
        checker(cv, &geo_, &b.cells, &|c| (c.col + c.row) % 2 == 1);
        for c in &b.cells {
            let (x, y) = geo_.tl(c.col, c.row);
            let st = stt(cv, &c.name);
            if c.ch == '#' {
                let ink = Color::hex(0x2a1e14);
                cv.sc.push(Prim::Rect {
                    x: x + 2.0,
                    y: y + 2.0,
                    w: geo_.cs - 4.0,
                    h: geo_.cs - 4.0,
                    r: 4.0,
                    fill: Paint::VGrad(ink.lighten(0.08), ink),
                    stroke: None,
                    shadow: 0.0,
                });
            } else {
                sq_marks(cv, x, y, geo_.cs, st, matches!(c.ch, 'X' | 'O' | 'x' | 'o'));
            }
        }
        for c in &b.cells {
            if matches!(c.ch, 'X' | 'O' | 'x' | 'o') {
                let (cx, cy) = geo_.c(c.col, c.row);
                pc::stone(
                    &mut cv.sc,
                    cx,
                    cy,
                    geo_.cs * 0.39,
                    matches!(c.ch, 'X' | 'x'),
                );
                cv.sc.circle_s(
                    cx,
                    cy,
                    geo_.cs * 0.25,
                    Paint::None,
                    Stroke {
                        color: if matches!(c.ch, 'X' | 'x') {
                            Color(255, 255, 255, 60)
                        } else {
                            Color(0, 0, 0, 50)
                        },
                        w: 1.2,
                    },
                    0.0,
                );
            }
        }
        for c in &b.cells {
            let (x, y) = geo_.tl(c.col, c.row);
            hit_rect(cv, x, y, geo_.cs, geo_.cs, &c.name);
        }
        coords(cv, &geo_, &b.cells, false);
        finish(cv, &geo_);
        return true;
    }
    let _ = board::kind_of("");
    false
}

fn is_tafl(used: &std::collections::BTreeSet<char>) -> bool {
    used.contains(&'K')
        && (used.iter().all(|c| matches!(c, 'X' | 'O' | 'K' | '#'))
            || used.iter().all(|c| matches!(c, 'a' | 'd' | 'K')))
}

/// Tafl (Hnefatafl, Brandubh, Tablut): atacatori roșii, apărători fildeș, rege cu coroană,
/// colțurile / tronul ca pătrate scufundate cu semn.
fn tafl(cv: &mut Cv, b: &Board) {
    let g = geo(cv, b.cols, b.rows, 20.0, 54.0);
    let p = cv.cx.pal.clone();
    let mkc = mk(cv);
    board_frame(cv, &g, p.sq_a);
    checker(cv, &g, &b.cells, &|c| (c.col + c.row) % 2 == 1);
    let ink = Color::hex(0x2a1e14);
    let center = (b.cols / 2, b.rows / 2);
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        let special = c.ch == '#'
            || (c.ch == '+' && (c.col, c.row) == center)
            || (c.ch != 'K' && (c.col, c.row) == center && c.ch == '.');
        let corner = (c.col == 0 || c.col + 1 == b.cols) && (c.row == 0 || c.row + 1 == b.rows);
        if special || corner {
            cv.sc.push(Prim::Rect {
                x: x + 2.0,
                y: y + 2.0,
                w: g.cs - 4.0,
                h: g.cs - 4.0,
                r: 4.0,
                fill: Paint::VGrad(ink.lighten(0.1), ink),
                stroke: Some(Stroke {
                    color: Color(0, 0, 0, 150),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            let (cx, cy) = g.c(c.col, c.row);
            let d = g.cs * 0.22;
            cv.sc.line(
                cx - d,
                cy - d,
                cx + d,
                cy + d,
                1.6,
                Color::hex(0xd9b36a).a(200),
            );
            cv.sc.line(
                cx - d,
                cy + d,
                cx + d,
                cy - d,
                1.6,
                Color::hex(0xd9b36a).a(200),
            );
        } else {
            let st = stt(cv, &c.name);
            sq_marks(
                cv,
                x,
                y,
                g.cs,
                st,
                matches!(c.ch, 'X' | 'O' | 'K' | 'a' | 'd'),
            );
        }
    }
    for c in &b.cells {
        let (cx, cy) = g.c(c.col, c.row);
        match c.ch {
            'X' | 'a' => pc::draught(
                &mut cv.sc,
                cx,
                cy,
                g.cs * 0.38,
                false,
                false,
                State::Normal,
                &mkc,
            ),
            'O' | 'd' => pc::draught(
                &mut cv.sc,
                cx,
                cy,
                g.cs * 0.38,
                true,
                false,
                State::Normal,
                &mkc,
            ),
            'K' => pc::draught(
                &mut cv.sc,
                cx,
                cy,
                g.cs * 0.42,
                true,
                true,
                State::Normal,
                &mkc,
            ),
            _ => {}
        }
    }
    for c in &b.cells {
        let (x, y) = g.tl(c.col, c.row);
        hit_rect(cv, x, y, g.cs, g.cs, &c.name);
    }
    coords(cv, &g, &b.cells, false);
    finish(cv, &g);
}
