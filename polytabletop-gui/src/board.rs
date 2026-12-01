//! Geometrie + hit-test pentru tablele grafice (parsarea e în `polytabletop-scene`).

use eframe::egui::{Pos2, Rect, Vec2};
pub use polytabletop_scene::board::*;

/// Celulele evidențiate pentru ultima mutare `mv`, făcută de `was`, când acum mută `now`.
/// Cursele (Ludo/Pachisi) nu au pătrate în text: nu evidențiem nimic.
pub fn last_cells(
    b: &Board,
    mv: &str,
    was: polytabletop_core::Player,
    now: polytabletop_core::Player,
) -> Vec<usize> {
    if matches!(b.kind, Kind::Ludo | Kind::Pachisi) {
        return vec![];
    }
    let (sq, _) = crate::compose::tokenize_k(Some(b.kind), mv);
    let mut out = Vec::new();
    for s in sq {
        let found = match b.kind {
            Kind::Pits => {
                let row = if was == polytabletop_core::Player::One {
                    1
                } else {
                    0
                };
                b.cells
                    .iter()
                    .position(|c| c.name == s && c.row == row && c.ch == 'o')
            }
            Kind::Connect4 => b
                .cells
                .iter()
                .enumerate()
                .filter(|(_, c)| c.name == s && matches!(c.ch, 'X' | 'O'))
                .min_by_key(|(_, c)| c.row)
                .map(|(i, _)| i),
            Kind::Backgammon => {
                let name = match s.parse::<u32>() {
                    Ok(n) if was != now => (25 - n).to_string(),
                    _ => s.clone(),
                };
                b.find(&name)
            }
            Kind::Shogi if s.contains('*') => None,
            _ => b.find(&s),
        };
        if let Some(i) = found {
            if !out.contains(&i) {
                out.push(i);
            }
        }
    }
    out
}

/// Dreptunghiul unei celule (pentru evidențieri): pătrat, sau jumătate de coloană la Table.
pub fn cell_rect(b: &Board, l: &Layout, c: &Cell) -> Rect {
    if b.kind == Kind::Backgammon {
        let x = l.origin.x + c.col as f32 * l.cell;
        let (y, h) = if c.col == BG_BAR_COL || c.col == BG_OFF_COL {
            (0.0, BG_ROWS as f32)
        } else if c.row < BG_ROWS / 2 {
            (0.0, (BG_ROWS / 2) as f32)
        } else {
            ((BG_ROWS / 2) as f32, (BG_ROWS / 2) as f32)
        };
        return Rect::from_min_size(
            Pos2::new(x, l.origin.y + y * l.cell),
            Vec2::new(l.cell, h * l.cell),
        );
    }
    l.rect(c)
}

/// Felul de geometrie al tablei.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// grilă (eventual forfecată / cu margine: vezi `shear`, `ry`, `pad`)
    Grid,
    /// grilă „cu goluri”: indicii de aceeași paritate sunt late (1 unitate), ceilalți
    /// înguști ([`GAP`]); `wide_odd` = indicii impari sunt cei lați (Puncte)
    Gap { wide_odd: bool },
    /// hexagoane: coloana e în jumătăți de celulă, rândurile sunt la 0,866 unități
    Hex,
}

pub const HEX_ROW: f32 = 0.866_025_4;
pub const HEX_H: f32 = 1.154_700_5;

/// Geometrie: centrul fiecărei celule = origine + (col+½, row+½)·celulă
/// (sau echivalentul pe tablele cu goluri / hexagonale, vezi [`Mode`]).
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub origin: Pos2,
    pub cell: f32,
    /// deplasare orizontală pe rând, în celule (Hex: ½)
    pub shear: f32,
    /// distanța dintre rânduri, în celule (Hex: √3/2)
    pub ry: f32,
    /// margine în jurul celulelor, în celule (Surakarta: arcurile din colțuri)
    pub pad: f32,
    pub mode: Mode,
}

/// (shear, ry, pad) după tip.
fn geometry(k: Kind) -> (f32, f32, f32) {
    match k {
        Kind::Hex => (0.5, 0.866_025_4, 0.0),
        Kind::Surakarta => (0.0, 1.0, 1.5),
        _ => (0.0, 1.0, 0.0),
    }
}

/// (început, lungime) în unități de celulă al indicelui `i` pe o axă cu goluri.
fn axis(wide_odd: bool, i: usize) -> (f32, f32) {
    let mut start = 0.0;
    for j in 0..i {
        start += if (j % 2 == 1) == wide_odd { 1.0 } else { GAP };
    }
    let len = if (i % 2 == 1) == wide_odd { 1.0 } else { GAP };
    (start, len)
}

fn mode_of(kind: Kind) -> Mode {
    match kind {
        Kind::Puncte => Mode::Gap { wide_odd: true },
        Kind::Coridor => Mode::Gap { wide_odd: false },
        Kind::Tripierd => Mode::Hex,
        _ => Mode::Grid,
    }
}

/// Dimensiunea tablei în unități de celulă.
fn units(b: &Board, mode: Mode) -> (f32, f32) {
    match mode {
        Mode::Grid => {
            let (shear, ry, pad) = geometry(b.kind);
            (
                b.cols as f32 + 2.0 * pad + (b.rows as f32 - 1.0) * shear,
                (b.rows as f32 - 1.0) * ry + 1.0 + 2.0 * pad,
            )
        }
        Mode::Gap { wide_odd } => {
            let t = |n: usize| {
                let (s, l) = axis(wide_odd, n - 1);
                s + l
            };
            (t(b.cols), t(b.rows))
        }
        Mode::Hex => (b.cols as f32 / 2.0, (b.rows - 1) as f32 * HEX_ROW + HEX_H),
    }
}

pub fn layout(b: &Board, area: Rect) -> Layout {
    let (shear, ry, pad) = geometry(b.kind);
    let mode = mode_of(b.kind);
    let (uw, uh) = units(b, mode);
    let cell = (area.width() / uw).min(area.height() / uh).max(1.0);
    let w = cell * uw;
    let h = cell * uh;
    Layout {
        origin: Pos2::new(area.center().x - w / 2.0, area.center().y - h / 2.0),
        cell,
        shear,
        ry,
        pad,
        mode,
    }
}

/// Mărimea întregii table desenate (celule + margini), în puncte.
pub fn extent(b: &Board, l: &Layout) -> Vec2 {
    let (uw, uh) = units(b, l.mode);
    Vec2::new(uw * l.cell, uh * l.cell)
}

impl Layout {
    /// Dreptunghiul indicilor `(col, row)` (la hexagoane: pătratul din jurul centrului).
    pub fn rect_cr(&self, col: usize, row: usize) -> Rect {
        match self.mode {
            Mode::Grid => Rect::from_center_size(
                self.origin
                    + Vec2::new(
                        (col as f32 + 0.5 + self.pad + row as f32 * self.shear) * self.cell,
                        (row as f32 * self.ry + 0.5 + self.pad) * self.cell,
                    ),
                Vec2::splat(self.cell),
            ),
            Mode::Gap { wide_odd } => {
                let (sx, lx) = axis(wide_odd, col);
                let (sy, ly) = axis(wide_odd, row);
                Rect::from_min_size(
                    self.origin + Vec2::new(sx, sy) * self.cell,
                    Vec2::new(lx, ly) * self.cell,
                )
            }
            Mode::Hex => Rect::from_center_size(
                self.origin
                    + Vec2::new((col as f32 + 1.0) / 2.0, row as f32 * HEX_ROW + HEX_H / 2.0)
                        * self.cell,
                Vec2::splat(self.cell),
            ),
        }
    }

    pub fn rect(&self, c: &Cell) -> Rect {
        self.rect_cr(c.col, c.row)
    }

    pub fn center(&self, c: &Cell) -> Pos2 {
        self.rect(c).center()
    }
}

/// Celula (indice) aflată sub `p`, dacă există.
pub fn hit(b: &Board, l: &Layout, p: Pos2) -> Option<usize> {
    if b.kind == Kind::Backgammon {
        let x = (p.x - l.origin.x) / l.cell;
        let y = (p.y - l.origin.y) / l.cell;
        if x < 0.0 || y < 0.0 || x >= BG_COLS as f32 || y >= BG_ROWS as f32 {
            return None;
        }
        let col = x as usize;
        let top = y < (BG_ROWS / 2) as f32;
        return b.cells.iter().position(|c| match col {
            BG_BAR_COL | BG_OFF_COL => c.col == col,
            _ => c.col == col && (c.row < BG_ROWS / 2) == top && c.name != "bar" && c.name != "off",
        });
    }
    let half = l.cell * 0.5;
    if b.kind == Kind::Hex || l.mode == Mode::Hex {
        // cea mai apropiată celulă, în raza cercului înscris în hexagon
        return b
            .cells
            .iter()
            .enumerate()
            .map(|(i, c)| (i, (l.center(c) - p).length()))
            .filter(|(_, d)| *d <= half)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
    }
    if let Mode::Gap { .. } = l.mode {
        // sloturile de zid (mici) au prioritate și o zonă mai mare decât golul
        let slot = |c: &Cell| c.name.starts_with("w-");
        let zone = |c: &Cell| {
            if slot(c) {
                Rect::from_center_size(l.center(c), Vec2::splat(l.cell * 0.7))
            } else {
                l.rect(c)
            }
        };
        return (0..b.cells.len())
            .find(|&i| slot(&b.cells[i]) && zone(&b.cells[i]).contains(p))
            .or_else(|| {
                (0..b.cells.len()).find(|&i| !slot(&b.cells[i]) && zone(&b.cells[i]).contains(p))
            });
    }
    b.cells
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            let q = l.center(c);
            (p.x - q.x).abs() <= half && (p.y - q.y).abs() <= half
        })
        .map(|(i, _)| i)
        .next()
}

/// Ca [`hit`], dar cu toleranță pentru degete: dacă nu e nimic exact sub `p`, cea mai apropiată celulă
/// apăsabilă la cel mult `slop` puncte de marginea ei (tabla rămâne la fel de precisă cu mouse-ul: `slop = 0`).
pub fn hit_near(b: &Board, l: &Layout, p: Pos2, slop: f32) -> Option<usize> {
    if let Some(i) = hit(b, l, p) {
        return Some(i);
    }
    if slop <= 0.0 || b.kind == Kind::Backgammon {
        return None;
    }
    let reach = l.cell * 0.5 + slop;
    b.cells
        .iter()
        .enumerate()
        .filter(|(i, _)| b.clickable(*i))
        .map(|(i, c)| (i, (l.center(c) - p).length()))
        .filter(|(_, d)| *d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use polytabletop_games::playable;

    fn board_of(id: &str) -> Board {
        let p = playable().into_iter().find(|p| p.id == id).unwrap();
        let g = (p.make)();
        parse(kind_of(id).unwrap(), &g.render()).unwrap_or_else(|| panic!("parse {id}"))
    }

    #[test]
    fn finger_slop_reaches_just_outside_a_cell() {
        let b = board_of("go");
        let l = layout(
            &b,
            Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::splat(300.0)),
        );
        let i = (0..b.cells.len())
            .filter(|&i| b.clickable(i))
            .min_by(|&x, &y| {
                let (p, q) = (l.center(&b.cells[x]), l.center(&b.cells[y]));
                (p.x + p.y).total_cmp(&(q.x + q.y))
            })
            .unwrap();
        let c = l.center(&b.cells[i]);
        let off = c - Vec2::new(l.cell * 0.5 + 6.0, 0.0);
        let exact = hit(&b, &l, off);
        let near = hit_near(&b, &l, off, 14.0);
        assert!(near.is_some());
        assert_eq!(hit_near(&b, &l, c, 0.0), hit(&b, &l, c));
        assert!(exact.is_none(), "{exact:?}");
        assert_eq!(near, Some(i));
        // departe de orice celulă: nimic
        assert_eq!(hit_near(&b, &l, Pos2::new(-500.0, -500.0), 14.0), None);
    }

    #[test]
    fn sizes() {
        for (id, n) in [
            ("chess", 64),
            ("draughts", 64),
            ("reversi", 64),
            ("connect4", 42),
            ("gomoku", 225),
            ("go", 81),
            ("morris", 24),
            ("xiangqi", 90),
            ("makruk", 64),
            ("janggi", 90),
            ("dara", 30),
            ("morabaraba", 24),
            ("mancala", 14),
            ("sungka", 16),
            ("ayo", 14),
            ("pallanguzhi", 16),
            ("shogi", 95),
            ("backgammon", 26),
            ("ludo", 8),
            ("pachisi", 8),
            ("hex", 121),
            ("amazoane", 100),
            ("linii", 64),
            ("konane", 64),
            ("fanorona", 45),
            ("tigri", 25),
            ("surakarta", 36),
            ("hasami", 81),
            ("puncte", 121),
            ("strapungere", 64),
            ("izolare", 49),
            ("rotire", 44),
            ("coridor", 145),
            ("drum", 25),
            ("tripierd", 61),
            ("nim", 18),
        ] {
            assert_eq!(board_of(id).cells.len(), n, "{id}");
        }
    }

    #[test]
    fn chess_names_and_pieces() {
        let b = board_of("chess");
        let e1 = &b.cells[b.find("e1").unwrap()];
        assert_eq!(e1.ch, 'K');
        assert_eq!(b.cells[b.find("e8").unwrap()].ch, 'k');
        assert_eq!(b.cells[b.find("a8").unwrap()].row, 0);
    }

    #[test]
    fn go_skips_i() {
        let b = board_of("go");
        assert!(b.find("j9").is_some());
        assert!(b.find("i9").is_none());
    }

    #[test]
    fn xiangqi_ranks() {
        let b = board_of("xiangqi");
        assert_eq!(b.cells[b.find("e0").unwrap()].ch, 'K');
        assert_eq!(b.cells[b.find("e9").unwrap()].ch, 'k');
        assert!(b.find("a0").is_some());
    }

    #[test]
    fn morris_links() {
        let b = board_of("morris");
        assert_eq!(b.links.len(), 32);
        assert!(b.find("d4").is_none());
    }

    #[test]
    fn morabaraba_links_and_pits() {
        let b = board_of("morabaraba");
        assert_eq!(b.links.len(), 40);
        let m = board_of("mancala");
        assert_eq!(m.cells[m.find("depozit1").unwrap()].num, 0);
        assert_eq!(m.cells[m.find("3").unwrap()].num, 4);
        let j = board_of("janggi");
        assert_eq!(j.cells[j.find("e1").unwrap()].ch, 'G');
        assert!(j.find("a0").is_some());
    }

    #[test]
    fn hit_roundtrip() {
        for id in [
            "chess",
            "go",
            "morris",
            "connect4",
            "janggi",
            "mancala",
            "shogi",
            "backgammon",
            "hex",
            "amazoane",
            "fanorona",
            "tigri",
            "surakarta",
            "hasami",
            "linii",
            "konane",
            "puncte",
            "rotire",
            "coridor",
            "tripierd",
            "nim",
        ] {
            let b = board_of(id);
            let l = layout(
                &b,
                Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(640.0, 500.0)),
            );
            for (i, c) in b.cells.iter().enumerate() {
                assert_eq!(hit(&b, &l, l.center(c)), Some(i), "{id} {}", c.name);
            }
        }
    }

    #[test]
    fn new_boards_names_and_geometry() {
        let h = board_of("hex");
        assert_eq!(h.cells[h.find("k11").unwrap()].row, 10);
        assert_eq!(h.cells[h.find("a1").unwrap()].col, 0);
        let l = layout(
            &h,
            Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(800.0, 700.0)),
        );
        // rândul următor e deplasat cu ½ celulă spre dreapta
        let a1 = l.center(&h.cells[h.find("a1").unwrap()]);
        let a2 = l.center(&h.cells[h.find("a2").unwrap()]);
        assert!((a2.x - a1.x - l.cell * 0.5).abs() < 0.01);
        let a = board_of("amazoane");
        assert_eq!(a.cells[a.find("a4").unwrap()].ch, 'X');
        assert!(a.find("j10").is_some());
        let f = board_of("fanorona");
        assert_eq!((f.cols, f.rows), (9, 5));
        assert_eq!(f.cells[f.find("e3").unwrap()].ch, '+');
        let t = board_of("tigri");
        assert_eq!(t.cells.iter().filter(|c| c.ch == 'T').count(), 4);
        let s = board_of("surakarta");
        assert_eq!(s.cells.iter().filter(|c| c.ch == 'X').count(), 12);
        let ha = board_of("hasami");
        assert_eq!(ha.cells.iter().filter(|c| c.ch == 'O').count(), 9);
    }

    #[test]
    fn shogi_names_hands_and_mover() {
        let b = board_of("shogi").with_mover(true);
        assert_eq!(b.cells[b.find("5i").unwrap()].ch, 'K');
        assert_eq!(b.cells[b.find("1a").unwrap()].ch, 'l');
        assert_eq!(b.cells[b.find("2h").unwrap()].ch, 'R');
        // cel la mutare (sente) are numele fără prefix; gote păstrează `G:`
        assert!(b.find("P*").is_some());
        assert!(b.find("G:P*").is_some());
        assert!(!b.clickable(b.find("P*").unwrap()));
    }

    #[test]
    fn shogi_hand_parse() {
        assert_eq!(hand_counts("sente în mână: R B2 P3"), [1, 2, 0, 0, 0, 0, 3]);
        assert_eq!(hand_counts("gote în mână: -"), [0; 7]);
    }

    #[test]
    fn backgammon_layout() {
        let b = board_of("backgammon");
        let n = |s: &str| b.cells[b.find(s).unwrap()].clone();
        assert_eq!(n("24").num, 2);
        assert!(matches!(n("24").ch, 'X' | 'O'));
        assert_eq!(n("24").row, 2);
        assert_eq!(n("6").row, 5);
        assert_eq!(n("13").col, 0);
        assert_eq!(n("12").col, 0);
        assert_eq!(n("19").col, 7);
        assert_eq!(n("1").col, 12);
    }

    #[test]
    fn ring_is_a_closed_perimeter() {
        for ring in [40usize, 48] {
            let w = race_w(ring);
            let mut seen = std::collections::BTreeSet::new();
            for sq in 0..ring {
                let (c, r) = ring_xy(ring, sq);
                assert!(c == 0 || r == 0 || c == w - 1 || r == w - 1);
                assert!(seen.insert((c, r)));
                let (c2, r2) = ring_xy(ring, (sq + 1) % ring);
                assert_eq!(c.abs_diff(c2) + r.abs_diff(r2), 1, "{ring} {sq}");
            }
            assert_eq!(seen.len(), ring);
        }
    }

    #[test]
    fn race_lanes_do_not_collide() {
        for (ring, home, goal) in [(40usize, 3usize, 44u32), (48, 6, 54)] {
            let mut all = std::collections::BTreeSet::new();
            for sq in 0..ring {
                all.insert(ring_xy(ring, sq));
            }
            for pl in 0..2 {
                let tm = goal - home as u32 - 1;
                for q in tm + 1..=goal {
                    assert!(
                        all.insert(race_pos(ring, home, goal, pl, q, 0)),
                        "{ring} {pl} {q}"
                    );
                }
                for slot in 0..4 {
                    assert!(all.insert(race_pos(ring, home, goal, pl, 0, slot)));
                }
            }
        }
    }

    #[test]
    fn race_mover_names() {
        let p = playable().into_iter().find(|p| p.id == "ludo").unwrap();
        let g = (p.make)();
        let b = parse(Kind::Ludo, &g.render())
            .unwrap()
            .with_mover(g.to_move() == polytabletop_core::Player::One);
        // toate în bază: nume cu prefix, nimic apăsabil
        assert!((0..b.cells.len()).all(|i| !b.clickable(i)));
    }

    /// Randările Drum cu stive de 8+ piese (celulele depășesc lățimea de 8 și se lipesc).
    #[test]
    fn drum_tall_stacks_glued() {
        let r = "5 .       .       .       .       .       \n\
                 4 .       xoxoxoxox.       .       .       \n\
                 3 oooooooo.       .       x       .       \n\
                 2 .       .       .       .       xxxxxxxxxxxxxxxxxx\n\
                 1 o       .       .       .       xo      \n\
                   a       b       c       d       e\n";
        let b = parse(Kind::Drum, r).expect("parse drum");
        let Extra::Stacks(s) = &b.extra else { panic!() };
        assert_eq!(b.cells.len(), 25);
        let at = |n: &str| s[b.find(n).unwrap()].clone();
        assert_eq!(at("b4"), "xoxoxoxox");
        assert_eq!(at("c4"), "");
        assert_eq!(at("a3"), "oooooooo");
        assert_eq!(at("b3"), "");
        assert_eq!(at("d3"), "x");
        assert_eq!(at("e2").len(), 18);
        assert_eq!(at("e1"), "xo");
        // acelasi lucru fără spații la capăt de rând
        let r2: String = r.lines().map(|l| format!("{}\n", l.trim_end())).collect();
        assert!(parse(Kind::Drum, &r2).is_some());
    }

    /// Regresie flake `--selftest` („drum: parsare eșuată”, ~1/10 la partide aleatoare):
    /// cauza: `render()` umple fiecare celulă la 8 caractere (`{:<8}`), deci o stivă de 9+ piese
    /// se lipește de vecina ei, iar vechiul parser (exact 5 jetoane separate prin spații) eșua.
    /// Seed-urile 3 (ply 89), 9, 10, 18, 43, 51, 55, 59 picau cu vechiul parser (8 din 60). Verificăm la fiecare ply: 25 celule, iar
    /// piesele din stive = piesele x/o din text.
    #[test]
    fn drum_random_games_always_parse() {
        use polytabletop_core::rng::Rng;
        let p = playable().into_iter().find(|p| p.id == "drum").unwrap();
        let mut tallest = 0;
        for seed in [3u64, 9, 10, 18, 43, 51, 55, 59, 1, 2, 4, 5, 6, 7, 8, 11, 12] {
            let mut g = (p.make)();
            let mut rng = Rng::new(seed);
            let mut n = 0;
            while g.outcome().is_none() && n < 200 {
                let render = g.render();
                let b = parse(Kind::Drum, &render)
                    .unwrap_or_else(|| panic!("seed {seed} ply {n}: parsare eșuată\n{render}"));
                assert_eq!(b.cells.len(), 25);
                let Extra::Stacks(s) = &b.extra else { panic!() };
                let in_text: usize = render
                    .lines()
                    .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
                    .map(|l| l[2..].chars().filter(|c| "xoXO@#".contains(*c)).count())
                    .sum();
                assert_eq!(
                    s.iter().map(|x| x.len()).sum::<usize>(),
                    in_text,
                    "seed {seed}"
                );
                tallest = tallest.max(s.iter().map(|x| x.len()).max().unwrap_or(0));
                let legal = g.legal_moves();
                let m = legal[rng.below(legal.len())].clone();
                g.play(&m).unwrap();
                n += 1;
            }
        }
        assert!(tallest >= 8, "testul nu a atins stive înalte ({tallest})");
    }
}
