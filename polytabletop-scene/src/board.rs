//! Parsarea textului din `render()` în structuri de tablă + geometrie (hit-test).

use crate::markers;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Chess,
    Draughts,
    Reversi,
    Connect4,
    Gomoku,
    Go,
    Morris,
    Xiangqi,
    Makruk,
    Janggi,
    Dara,
    Morabaraba,
    /// familia Mancala (gropi + depozite): mancala, sungka, ayo, pallanguzhi
    Pits,
    Shogi,
    Backgammon,
    /// cursă pe pistă (Nu te supăra, frate)
    Ludo,
    /// cursă pe pistă (Pachisi cu cauri)
    Pachisi,
    /// Hex 11×11 (romb: rândurile sunt deplasate cu ½ celulă)
    Hex,
    /// Amazoane 10×10 (mutare + săgeată = trei click-uri)
    Amazons,
    /// Linii de acțiune 8×8
    Loa,
    Konane,
    /// Fanorona 9×5 cu diagonale
    Fanorona,
    /// Capre și tigri 5×5 cu diagonale
    Tigers,
    /// Surakarta 6×6 cu circuitele de arcuri din colțuri
    Surakarta,
    Hasami,
    /// puncte și căsuțe: puncte, laturi apăsabile, căsuțe colorate după proprietar
    Puncte,
    /// 8×8, pioni care avansează (urcă / coboară)
    Strapungere,
    /// 7×7, muți ca regina, apoi scoți un pătrat
    Izolare,
    /// 6×6 în patru cadrane, cu butoane de rotire
    Rotire,
    /// 9×9 cu ziduri: pătrate + sloturi de zid între ele
    Coridor,
    /// 5×5 cu stive de pietre
    Drum,
    /// tablă hexagonală cu latura 5
    Tripierd,
    /// grămezi de bețe
    Nim,
}

pub fn kind_of(id: &str) -> Option<Kind> {
    Some(match id {
        "chess" | "crazyhouse" | "sah960" | "shatranj" | "chaturanga" | "sittuyin" => Kind::Chess,
        "draughts" | "shashki" | "damas" | "dame10" | "salta" | "dama" | "coloane" => {
            Kind::Draughts
        }
        "reversi" => Kind::Reversi,
        "connect4" => Kind::Connect4,
        "gomoku" | "pente" | "renju" | "tictactoe" => Kind::Gomoku,
        "go" => Kind::Go,
        "morris" => Kind::Morris,
        "xiangqi" => Kind::Xiangqi,
        "makruk" => Kind::Makruk,
        "janggi" => Kind::Janggi,
        "dara" => Kind::Dara,
        "morabaraba" => Kind::Morabaraba,
        "mancala" | "sungka" | "ayo" | "pallanguzhi" | "oware" | "kalah" | "mangala" => Kind::Pits,
        "shogi" => Kind::Shogi,
        "backgammon" => Kind::Backgammon,
        "ludo" | "fia" | "petitschevaux" => Kind::Ludo,
        "pachisi" => Kind::Pachisi,
        "hex" => Kind::Hex,
        "amazoane" => Kind::Amazons,
        "linii" => Kind::Loa,
        "konane" => Kind::Konane,
        "fanorona" | "alquerque" | "coganh" => Kind::Fanorona,
        "tigri" => Kind::Tigers,
        "surakarta" => Kind::Surakarta,
        "hasami" => Kind::Hasami,
        "puncte" => Kind::Puncte,
        "strapungere" => Kind::Strapungere,
        "izolare" => Kind::Izolare,
        "rotire" => Kind::Rotire,
        "coridor" => Kind::Coridor,
        "drum" => Kind::Drum,
        "tripierd" => Kind::Tripierd,
        "nim" => Kind::Nim,
        _ => return None,
    })
}

#[derive(Clone, Debug)]
pub struct Cell {
    /// numele folosit în mutări (`e2`, `d7`, sau coloana `4` la Patru în linie)
    pub name: String,
    pub col: usize,
    /// 0 = sus
    pub row: usize,
    /// caracterul din render (piesă, `.`, `+`, ` `)
    pub ch: char,
    /// număr de semințe (doar familia Mancala)
    pub num: i32,
}

/// Date suplimentare pentru tablele care nu sunt grile simple.
#[derive(Clone, Debug, PartialEq)]
pub enum Extra {
    None,
    Bg {
        bar: [u8; 2],
        off: [u8; 2],
        dice: Vec<u8>,
    },
    Race {
        ring: usize,
        home: usize,
        goal: u32,
        /// pătratele cu `sq % safe == 0` sunt castele (0 = niciunul)
        safe: usize,
        roll: Option<u32>,
    },
    /// Coridor: zidurile puse (colțul stânga-jos al fiecărui zid, `(x, y)` de la 0) și cele rămase
    Walls {
        h: Vec<(usize, usize)>,
        v: Vec<(usize, usize)>,
        left: [u8; 2],
    },
    /// Drum: conținutul fiecărei celule (de jos în sus), în ordinea `cells`
    Stacks(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct Board {
    pub kind: Kind,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Cell>,
    /// legături între puncte (doar Moara), indici în `cells`
    pub links: Vec<(usize, usize)>,
    /// doar Mancala: rândul gropilor jucătorului la mutare (celelalte nu se pot apăsa)
    pub active_row: Option<usize>,
    pub extra: Extra,
}

impl Board {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.cells.iter().position(|c| c.name == name)
    }
}

fn header_cols(lines: &[Vec<char>]) -> Option<(usize, Vec<(char, usize)>)> {
    for (li, l) in lines.iter().enumerate() {
        let toks: Vec<(char, usize)> = l
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.is_whitespace())
            .map(|(i, c)| (*c, i))
            .collect();
        if toks.len() >= 5 && toks.iter().all(|(c, _)| c.is_ascii_lowercase()) && toks[0].0 == 'a' {
            return Some((li, toks));
        }
    }
    None
}

fn parse_grid(kind: Kind, render: &str) -> Option<Board> {
    let lines: Vec<Vec<char>> = render.lines().map(|l| l.chars().collect()).collect();
    let (_hl, cols) = header_cols(&lines)?;
    let mut cells = Vec::new();
    let mut row = 0;
    for l in lines.iter() {
        let s: String = l.iter().collect();
        let first = s.split_whitespace().next().unwrap_or("");
        let Ok(label) = first.parse::<u32>() else {
            continue;
        };
        for (ci, (letter, idx)) in cols.iter().enumerate() {
            let ch = l.get(*idx).copied().unwrap_or(' ');
            cells.push(Cell {
                name: format!("{letter}{label}"),
                col: ci,
                row,
                ch,
                num: 0,
            });
        }
        row += 1;
    }
    if row == 0 {
        return None;
    }
    Some(Board {
        kind,
        cols: cols.len(),
        rows: row,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

fn parse_connect4(render: &str) -> Option<Board> {
    let mut cells = Vec::new();
    let mut row = 0;
    let mut ncols = 0;
    for l in render.lines() {
        let t = l.trim();
        if !t.starts_with('|') || !t.ends_with('|') || t.len() < 3 {
            continue;
        }
        let inner = &t[1..t.len() - 1];
        let toks: Vec<char> = inner
            .split_whitespace()
            .filter_map(|x| x.chars().next())
            .collect();
        ncols = ncols.max(toks.len());
        for (ci, ch) in toks.iter().enumerate() {
            cells.push(Cell {
                name: (ci + 1).to_string(),
                col: ci,
                row,
                ch: *ch,
                num: 0,
            });
        }
        row += 1;
    }
    if row == 0 || ncols == 0 {
        return None;
    }
    Some(Board {
        kind: Kind::Connect4,
        cols: ncols,
        rows: row,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

fn parse_morris(kind: Kind, render: &str) -> Option<Board> {
    let lines: Vec<Vec<char>> = render.lines().map(|l| l.chars().collect()).collect();
    let at = |y: usize, x: usize| -> char {
        lines
            .get(1 + y)
            .and_then(|l| l.get(2 + x))
            .copied()
            .unwrap_or(' ')
    };
    let mut cells = Vec::new();
    for y in (0..=12).step_by(2) {
        for f in 0..7 {
            let ch = at(y, 6 * f);
            if matches!(ch, 'X' | 'O' | '+') {
                let rank = 7 - y / 2;
                cells.push(Cell {
                    name: format!("{}{}", (b'a' + f as u8) as char, rank),
                    col: f,
                    row: y / 2,
                    ch,
                    num: 0,
                });
            }
        }
    }
    if cells.len() != 24 {
        return None;
    }
    let mut links = Vec::new();
    for i in 0..cells.len() {
        for j in 0..cells.len() {
            if i == j {
                continue;
            }
            let (a, b) = (&cells[i], &cells[j]);
            // doar vecinul imediat spre dreapta / în jos
            if a.row == b.row && b.col > a.col {
                let between = cells
                    .iter()
                    .any(|c| c.row == a.row && c.col > a.col && c.col < b.col);
                let ok = (6 * a.col + 1..6 * b.col).all(|x| at(a.row * 2, x) == '-');
                if !between && ok {
                    links.push((i, j));
                }
            } else if a.col == b.col && b.row > a.row {
                let between = cells
                    .iter()
                    .any(|c| c.col == a.col && c.row > a.row && c.row < b.row);
                let ok = (2 * a.row + 1..2 * b.row).all(|y| at(y, 6 * a.col) == '|');
                if !between && ok {
                    links.push((i, j));
                }
            }
        }
    }
    if kind == Kind::Morabaraba {
        // diagonale: caracterul `\` sau `/` la mijlocul segmentului dintre colțuri
        for i in 0..cells.len() {
            for j in 0..cells.len() {
                let (a, b) = (&cells[i], &cells[j]);
                if b.row == a.row + 1 && (b.col == a.col + 1 || a.col == b.col + 1) {
                    let want = if b.col > a.col { '\\' } else { '/' };
                    if at(a.row + b.row, 3 * (a.col + b.col)) == want {
                        links.push((i, j));
                    }
                }
            }
        }
    }
    Some(Board {
        kind,
        cols: 7,
        rows: 7,
        cells,
        links,
        active_row: None,
        extra: Extra::None,
    })
}

fn pit_nums(line: &str) -> Vec<i32> {
    line.split_whitespace()
        .filter_map(|t| t.trim_matches(|c| c == '[' || c == ']').parse::<i32>().ok())
        .collect()
}

/// Mancala și rudele: rândul 0 = jucătorul 2 (sus), rândul 1 = jucătorul 1.
/// Coloana 0 = depozitul din stânga, ultima = depozitul din dreapta.
fn parse_pits(render: &str) -> Option<Board> {
    let lines: Vec<&str> = render.lines().collect();
    let h = lines
        .iter()
        .position(|l| l.trim_start().starts_with(markers::PITS_P2))?;
    let top = pit_nums(lines.get(h + 1)?);
    let bot = pit_nums(lines.get(h + 2)?);
    if top.len() < 3 || top.len() != bot.len() {
        return None;
    }
    let n = top.len() - 1;
    let mut cells = Vec::new();
    // jos primul: la numele duplicate `find` întoarce gropile jucătorului 1
    for (j, &num) in bot.iter().enumerate().take(n) {
        cells.push(Cell {
            name: (j + 1).to_string(),
            col: j + 1,
            row: 1,
            ch: 'o',
            num,
        });
    }
    for j in 0..n {
        cells.push(Cell {
            name: (n - j).to_string(),
            col: j + 1,
            row: 0,
            ch: 'o',
            num: top[j + 1],
        });
    }
    cells.push(Cell {
        name: "depozit2".into(),
        col: 0,
        row: 0,
        ch: '[',
        num: top[0],
    });
    cells.push(Cell {
        name: "depozit1".into(),
        col: n + 1,
        row: 1,
        ch: '[',
        num: bot[n],
    });
    Some(Board {
        kind: Kind::Pits,
        cols: n + 2,
        rows: 2,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

// ---------------------------------------------------------------- Shogi

/// Ordinea pieselor în mână, de la stânga la dreapta (ca în `render`).
pub const SHOGI_HAND: [char; 7] = ['R', 'B', 'G', 'S', 'N', 'L', 'P'];

pub fn hand_counts(line: &str) -> [i32; 7] {
    let mut out = [0; 7];
    let after = line.split(markers::SHOGI_HAND).nth(1).unwrap_or("");
    for t in after.split_whitespace() {
        let mut ch = t.chars();
        let Some(p) = ch.next() else { continue };
        let n: String = ch.collect();
        if let Some(k) = SHOGI_HAND.iter().position(|&h| h == p) {
            out[k] = if n.is_empty() {
                1
            } else {
                n.parse().unwrap_or(1)
            };
        }
    }
    out
}

/// Tablă 9×9 în rândurile 1..=9; mâna lui gote în rândul 0, a lui sente în rândul 10.
/// Numele pătratelor: `7g`; numele pieselor din mână: `S:P*` / `G:P*` (prefixul
/// dispare pentru cel la mutare, vezi [`Board::with_mover`]). `num` = 1 pentru piesă promovată.
fn parse_shogi(render: &str) -> Option<Board> {
    let lines: Vec<Vec<char>> = render.lines().map(|l| l.chars().collect()).collect();
    let gote = render
        .lines()
        .find(|l| l.starts_with(markers::SHOGI_GOTE))?;
    let sente = render
        .lines()
        .find(|l| l.starts_with(markers::SHOGI_SENTE))?;
    let hi = lines.iter().position(|l| {
        let t: String = l.iter().collect();
        t.split_whitespace().collect::<Vec<_>>() == ["9", "8", "7", "6", "5", "4", "3", "2", "1"]
    })?;
    let mut cells = Vec::new();
    for r in 0..9usize {
        let l = lines.get(hi + 1 + r)?;
        for c in 0..9usize {
            let chunk: Vec<char> = (0..3)
                .map(|k| l.get(2 + 3 * c + k).copied().unwrap_or(' '))
                .collect();
            let promoted = chunk[0] == '+';
            let ch = chunk
                .iter()
                .copied()
                .find(|x| x.is_ascii_alphabetic() || *x == '.')
                .unwrap_or('.');
            cells.push(Cell {
                name: format!("{}{}", 9 - c, (b'a' + r as u8) as char),
                col: c,
                row: r + 1,
                ch,
                num: promoted as i32,
            });
        }
    }
    for (who, line, row) in [("G", gote, 0usize), ("S", sente, 10)] {
        let n = hand_counts(line);
        for (k, &p) in SHOGI_HAND.iter().enumerate() {
            let ch = if who == "S" {
                p
            } else {
                p.to_ascii_lowercase()
            };
            cells.push(Cell {
                name: format!("{who}:{p}*"),
                col: k + 1,
                row,
                ch,
                num: n[k],
            });
        }
    }
    Some(Board {
        kind: Kind::Shogi,
        cols: 9,
        rows: 11,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

// ------------------------------------------------------------ Backgammon

pub const BG_COLS: usize = 14;
pub const BG_ROWS: usize = 8;
pub const BG_BAR_COL: usize = 6;
pub const BG_OFF_COL: usize = 13;

fn bg_point_col(k: usize) -> usize {
    if k < 6 {
        k
    } else {
        k + 1
    }
}

fn parse_backgammon(render: &str) -> Option<Board> {
    let lines: Vec<&str> = render.lines().collect();
    let nums = |l: &str| -> Vec<u32> {
        l.replace('|', " ")
            .split_whitespace()
            .filter_map(|t| t.parse().ok())
            .collect()
    };
    let hi = lines
        .iter()
        .position(|l| nums(l) == (13..=24).collect::<Vec<u32>>())?;
    let mut cells = Vec::new();
    for (li, top) in [(hi + 1, true), (hi + 2, false)] {
        let l = lines.get(li)?.replace('|', " ");
        let toks: Vec<&str> = l.split_whitespace().collect();
        if toks.len() != 12 {
            return None;
        }
        for (k, t) in toks.iter().enumerate() {
            let (ch, num) = if *t == "." {
                ('.', 0)
            } else {
                let sym = t.chars().last()?;
                let n: i32 = t[..t.len() - 1].parse().ok()?;
                (sym, n)
            };
            let n = if top { 13 + k } else { 12 - k };
            cells.push(Cell {
                name: n.to_string(),
                col: bg_point_col(k),
                row: if top { 2 } else { 5 },
                ch,
                num,
            });
        }
    }
    let kv = |key: &str, line: &str| -> Option<u8> {
        let i = line.find(key)? + key.len();
        let d: String = line[i..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        d.parse().ok()
    };
    let st = lines
        .iter()
        .find(|l| l.starts_with(markers::BACKGAMMON_BAR))?;
    let (sc_i, _) = st.char_indices().find(|(_, c)| *c == 'S')?;
    let (bar_s, off_s) = st.split_at(sc_i);
    let bar = [kv("X=", bar_s)?, kv("O=", bar_s)?];
    let off = [kv("X=", off_s)?, kv("O=", off_s)?];
    let dice = lines
        .iter()
        .find(|l| l.contains(markers::BACKGAMMON_DICE_LEFT))
        .map(|l| {
            let tail = l.split(markers::BACKGAMMON_DICE_LEFT).nth(1).unwrap_or("");
            tail.split(|c: char| !c.is_ascii_digit())
                .filter_map(|t| t.parse::<u8>().ok())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    cells.push(Cell {
        name: "bar".into(),
        col: BG_BAR_COL,
        row: 3,
        ch: 'b',
        num: (bar[0] + bar[1]) as i32,
    });
    cells.push(Cell {
        name: "off".into(),
        col: BG_OFF_COL,
        row: 3,
        ch: 'f',
        num: (off[0] + off[1]) as i32,
    });
    Some(Board {
        kind: Kind::Backgammon,
        cols: BG_COLS,
        rows: BG_ROWS,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::Bg { bar, off, dice },
    })
}

// ------------------------------------------------------------- Cursă (Ludo/Pachisi)

/// Latura pătratului (pista e perimetrul unui pătrat `w × w`, `4(w-1)` pătrate).
pub fn race_w(ring: usize) -> usize {
    ring / 4 + 1
}

/// Poziția (col, rând) a pătratului absolut `sq` al pistei.
pub fn ring_xy(ring: usize, sq: usize) -> (usize, usize) {
    let w = race_w(ring);
    let pos = (sq + w / 2) % ring;
    let e = w - 1;
    if pos < e {
        (pos, 0)
    } else if pos < 2 * e {
        (e, pos - e)
    } else if pos < 3 * e {
        (e - (pos - 2 * e), e)
    } else {
        (0, e - (pos - 3 * e))
    }
}

/// Rotație de 180° (poziția celui de-al doilea jucător).
fn rot(w: usize, (c, r): (usize, usize)) -> (usize, usize) {
    (w - 1 - c, w - 1 - r)
}

/// Poziția pe tablă a pieselor jucătorului `pl` (0/1) cu progresul `q`;
/// `slot` = a câta piesă din bază (pentru q = 0).
pub fn race_pos(
    ring: usize,
    home: usize,
    goal: u32,
    pl: usize,
    q: u32,
    slot: usize,
) -> (usize, usize) {
    let w = race_w(ring);
    let lane = w / 2 - 1;
    let track_max = goal as usize - home - 1;
    let p1 = if q == 0 {
        (1 + slot % 2, 2 + slot / 2)
    } else if (q as usize) <= track_max {
        let start = if pl == 0 { 0 } else { ring / 2 };
        let sq = (start + q as usize - 1) % ring;
        return ring_xy(ring, sq);
    } else if q < goal {
        (lane, q as usize - track_max)
    } else {
        (lane, home + 1)
    };
    if pl == 0 {
        p1
    } else {
        rot(w, p1)
    }
}

fn digits_in(s: &str) -> Vec<u32> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter_map(|t| t.parse().ok())
        .collect()
}

fn num_after(line: &str, key: &str) -> Option<u32> {
    let i = line.find(key)? + key.len();
    let d: String = line[i..]
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    d.parse().ok()
}

/// Variante ale Ludo cu pista și scara de acasă date în text („pista de 56 pătrate … coloana de acasă 6”).
fn race_from_text(render: &str) -> Option<(usize, usize)> {
    let l = render.lines().find(|l| l.contains("pista de "))?;
    let ring = num_after(l, "pista de ")? as usize;
    let home = num_after(l, "acasă")? as usize;
    (ring.is_multiple_of(4) && ring >= 16 && (1..=8).contains(&home)).then_some((ring, home))
}

/// Nume piese: `1:12` / `2:12` (prefixul dispare pentru cel la mutare); `1:0` = în bază.
fn parse_race(kind: Kind, render: &str) -> Option<Board> {
    let (ring, home, goal, safe) = if kind == Kind::Ludo {
        match race_from_text(render) {
            Some((r, h)) => (r, h, (r + h + 1) as u32, 0usize),
            None => (40usize, 3usize, 44u32, 0usize),
        }
    } else {
        (48, 6, 54, 6)
    };
    let w = race_w(ring);
    let mut cells = Vec::new();
    let mut seen = 0;
    for l in render.lines() {
        if !l.contains(markers::RACE_BASE) || !(l.contains("(X)") || l.contains("(O)")) {
            continue;
        }
        let pl = if l.contains("(X)") { 0usize } else { 1 };
        let ch = if pl == 0 { 'X' } else { 'O' };
        let base = num_after(l, markers::RACE_BASE)?;
        let done = num_after(l, markers::RACE_DONE[0])
            .or_else(|| num_after(l, markers::RACE_DONE[1]))
            .unwrap_or(0);
        let inner = l
            .split('[')
            .nth(1)
            .and_then(|t| t.split(']').next())
            .unwrap_or("");
        let mut qs: Vec<u32> = vec![0; base as usize];
        qs.extend(digits_in(inner).into_iter().filter(|&q| q > 0 && q < goal));
        qs.extend(std::iter::repeat_n(goal, done as usize));
        let mut slot = 0;
        for q in qs {
            let (c, r) = race_pos(ring, home, goal, pl, q, slot);
            if q == 0 {
                slot += 1;
            }
            cells.push(Cell {
                name: format!("{}:{q}", pl + 1),
                col: c,
                row: r,
                ch,
                num: q as i32,
            });
        }
        seen += 1;
    }
    if seen != 2 {
        return None;
    }
    let roll_line = render
        .lines()
        .find(|l| l.contains(markers::RACE_DICE[0]) || l.contains(markers::RACE_DICE[1]));
    let roll = roll_line.and_then(|l| {
        num_after(
            l,
            if l.contains(markers::RACE_DICE[0]) {
                markers::RACE_DICE[0]
            } else {
                markers::RACE_DICE[1]
            },
        )
    });
    Some(Board {
        kind,
        cols: w,
        rows: w,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::Race {
            ring,
            home,
            goal,
            safe,
            roll,
        },
    })
}

/// Hex: rândurile (cifre) au `r` spații de indentare; fiecare rând are 11 celule.
fn parse_hex(render: &str) -> Option<Board> {
    let mut cells = Vec::new();
    let mut row = 0;
    for l in render.lines() {
        let mut it = l.split_whitespace();
        let Some(Ok(label)) = it.next().map(|t| t.parse::<u32>()) else {
            continue;
        };
        let toks: Vec<char> = it.filter_map(|t| t.chars().next()).collect();
        if toks.len() != 11 {
            continue;
        }
        for (ci, ch) in toks.into_iter().enumerate() {
            cells.push(Cell {
                name: format!("{}{}", (b'a' + ci as u8) as char, label),
                col: ci,
                row,
                ch,
                num: 0,
            });
        }
        row += 1;
    }
    if row != 11 {
        return None;
    }
    Some(Board {
        kind: Kind::Hex,
        cols: 11,
        rows: 11,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

// ------------------------------------------------- Puncte, Rotire, Coridor, Drum, Trei-pierde, Nim

pub const PUNCTE_D: usize = 6;
/// Raportul dintre grosimea unui „gol” (punct / loc de zid) și o celulă.
pub const GAP: f32 = 0.38;

fn letter(i: usize) -> char {
    (b'a' + i as u8) as char
}

/// Puncte și căsuțe: grilă dublată 11×11 (coloane impare = căsuțe / laturi orizontale).
/// Laturile au numele mutărilor (`oa1`, `va1`); punctele `~d..`, căsuțele `~b..`.
fn parse_puncte(render: &str) -> Option<Board> {
    let lines: Vec<Vec<char>> = render.lines().map(|l| l.chars().collect()).collect();
    let d = PUNCTE_D;
    let mut cells = Vec::new();
    let mut seen = 0;
    for (li, l) in lines.iter().enumerate() {
        let s: String = l.iter().collect();
        let first = s.split_whitespace().next().unwrap_or("");
        let Ok(label) = first.parse::<usize>() else {
            continue;
        };
        if !(1..=d).contains(&label) {
            continue;
        }
        seen += 1;
        let rt = d - label;
        for c in 0..d {
            cells.push(Cell {
                name: format!("~d{c}{rt}"),
                col: 2 * c,
                row: 2 * rt,
                ch: '+',
                num: 0,
            });
            if c < d - 1 {
                let drawn = l.get(5 + 4 * c) == Some(&'-');
                cells.push(Cell {
                    name: format!("o{}{}", letter(c), label),
                    col: 2 * c + 1,
                    row: 2 * rt,
                    ch: if drawn { '-' } else { ' ' },
                    num: 0,
                });
            }
        }
        if label > 1 {
            let nl = lines.get(li + 1)?;
            for c in 0..d {
                let drawn = nl.get(4 + 4 * c) == Some(&'|');
                cells.push(Cell {
                    name: format!("v{}{}", letter(c), label - 1),
                    col: 2 * c,
                    row: 2 * rt + 1,
                    ch: if drawn { '|' } else { ' ' },
                    num: 0,
                });
                if c < d - 1 {
                    let o = match nl.get(6 + 4 * c) {
                        Some('X') => 'X',
                        Some('O') => 'O',
                        _ => ' ',
                    };
                    cells.push(Cell {
                        name: format!("~b{c}{rt}"),
                        col: 2 * c + 1,
                        row: 2 * rt + 1,
                        ch: o,
                        num: 0,
                    });
                }
            }
        }
    }
    if seen != d {
        return None;
    }
    Some(Board {
        kind: Kind::Puncte,
        cols: 2 * d - 1,
        rows: 2 * d - 1,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

/// Rotire: 6×6 în rândurile/coloanele 1..=6 ale unei grile 8×8; marginea de sus/jos
/// are cele opt butoane `q<cadran><d|s>` (d = orar, s = antiorar).
fn parse_rotire(render: &str) -> Option<Board> {
    let mut cells = Vec::new();
    let mut seen = 0;
    for l in render.lines() {
        let mut it = l.split_whitespace();
        let Some(Ok(label)) = it.next().map(|t| t.parse::<usize>()) else {
            continue;
        };
        if !(1..=6).contains(&label) {
            continue;
        }
        let toks: Vec<char> = it
            .filter(|t| *t != "|")
            .filter_map(|t| t.chars().next())
            .collect();
        if toks.len() != 6 {
            return None;
        }
        for (ci, ch) in toks.iter().enumerate() {
            cells.push(Cell {
                name: format!("{}{}", letter(ci), label),
                col: 1 + ci,
                row: 1 + (6 - label),
                ch: *ch,
                num: 0,
            });
        }
        seen += 1;
    }
    if seen != 6 {
        return None;
    }
    for (q, (cx, top)) in [
        (1usize, (1usize, true)),
        (2, (4, true)),
        (3, (1, false)),
        (4, (4, false)),
    ] {
        for (k, dir) in ['s', 'd'].into_iter().enumerate() {
            cells.push(Cell {
                name: format!("q{q}{dir}"),
                col: cx + 2 * k,
                row: if top { 0 } else { 7 },
                ch: dir,
                num: q as i32,
            });
        }
    }
    Some(Board {
        kind: Kind::Rotire,
        cols: 8,
        rows: 8,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

/// Coridor: grilă dublată 17×17 (indici pari = pătrate, impari = goluri); la intersecția
/// dintre patru pătrate stă slotul de zid `w-d4` (apoi se alege `d4h` / `d4v`).
#[allow(clippy::needless_range_loop)]
fn parse_coridor(render: &str) -> Option<Board> {
    let lines: Vec<Vec<char>> = render.lines().map(|l| l.chars().collect()).collect();
    let mut cells = Vec::new();
    let mut show_v = [[false; 8]; 9]; // [y][x]
    let mut show_h = [[false; 9]; 8]; // [y][x] între rândurile y și y+1
    let mut rows_seen = 0;
    for (li, l) in lines.iter().enumerate() {
        let s: String = l.iter().collect();
        let first = s.split_whitespace().next().unwrap_or("");
        let Ok(label) = first.parse::<usize>() else {
            continue;
        };
        if !(1..=9).contains(&label) || l.len() < 18 {
            continue;
        }
        rows_seen += 1;
        let y = label - 1;
        for x in 0..9 {
            cells.push(Cell {
                name: format!("{}{}", letter(x), label),
                col: 2 * x,
                row: 2 * (8 - y),
                ch: l.get(2 + 2 * x).copied().unwrap_or('.'),
                num: 0,
            });
            if x < 8 {
                show_v[y][x] = l.get(3 + 2 * x) == Some(&'|');
            }
        }
        if y > 0 {
            if let Some(g) = lines.get(li + 1) {
                for x in 0..9 {
                    show_h[y - 1][x] = g.get(2 + 2 * x) == Some(&'-');
                }
            }
        }
    }
    if rows_seen != 9 {
        return None;
    }
    // zidurile se despart în perechi (nu se pot suprapune): de la stânga / de jos
    let mut h = Vec::new();
    let mut v = Vec::new();
    for (y, row) in show_h.iter().enumerate() {
        let mut x = 0;
        while x < 9 {
            if row[x] {
                h.push((x, y));
                x += 2;
            } else {
                x += 1;
            }
        }
    }
    for x in 0..8 {
        let mut y = 0;
        while y < 9 {
            if show_v[y][x] {
                v.push((x, y));
                y += 2;
            } else {
                y += 1;
            }
        }
    }
    for x in 0..8 {
        for y in 0..8 {
            cells.push(Cell {
                name: format!("w-{}{}", letter(x), y + 1),
                col: 2 * x + 1,
                row: 15 - 2 * y,
                ch: '+',
                num: 0,
            });
        }
    }
    let left = render
        .lines()
        .find(|l| l.starts_with(markers::CORRIDOR_WALLS))
        .map(|l| {
            let d = digits_in(l);
            [
                d.first().copied().unwrap_or(0) as u8,
                d.get(1).copied().unwrap_or(0) as u8,
            ]
        })
        .unwrap_or([0, 0]);
    Some(Board {
        kind: Kind::Coridor,
        cols: 17,
        rows: 17,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::Walls { h, v, left },
    })
}

/// Lățimea fixă a unei celule Drum în `render()` (`{:<8}`): o stivă de 8+ piese
/// depășește lățimea și se lipește de celula următoare.
const DRUM_CELL_W: usize = 8;

/// Împarte corpul unui rând Drum (după etichetă) în exact 5 stive. Cazul obișnuit:
/// 5 jetoane separate prin spații. Dacă jetoanele sunt lipite (stivă ≥ 8 piese),
/// se folosește rigla coloanelor: o celulă mai scurtă de 8 este urmată de exact
/// `8 - lungime` spații, deci ultima celulă a fiecărui jeton rezultă din spațiile
/// de după el; restul jetonului sunt celule lungi (≥ 8), deja lipite.
fn drum_split_row(body: &str) -> Option<Vec<String>> {
    // (jeton, spații după el)
    let mut toks: Vec<(&str, usize)> = Vec::new();
    let b = body.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b' ' {
            i += 1;
            continue;
        }
        let s = i;
        while i < b.len() && b[i] != b' ' {
            i += 1;
        }
        let e = i;
        while i < b.len() && b[i] == b' ' {
            i += 1;
        }
        toks.push((&body[s..e], i - e));
    }
    if toks.len() == 5 && toks.iter().all(|(t, _)| t.len() < DRUM_CELL_W) {
        return Some(toks.iter().map(|(t, _)| t.to_string()).collect());
    }
    // fiecare jeton = prefix de celule lungi + o celulă finală de lungime 8-k (1..=7),
    // sau (ultimul jeton, fără spații după) = restul de celule.
    let n_tok = toks.len();
    let mut parts: Vec<Vec<String>> = Vec::new();
    for (ti, (t, k)) in toks.iter().enumerate() {
        let last_open = ti + 1 == n_tok && *k == 0;
        let fin = if last_open || !(1..DRUM_CELL_W).contains(k) {
            None
        } else {
            Some(DRUM_CELL_W - k)
        };
        match fin {
            Some(f) if f <= t.len() => {
                let (pre, last) = t.split_at(t.len() - f);
                let mut v = Vec::new();
                if !pre.is_empty() {
                    if pre.len() < DRUM_CELL_W {
                        return None;
                    }
                    v.push(pre.to_string());
                }
                v.push(last.to_string());
                parts.push(v);
            }
            Some(_) => return None,
            None => parts.push(vec![t.to_string()]),
        }
    }
    let mut cells: Vec<String> = parts.concat();
    // un prefix ≥ 16 poate ascunde mai multe celule lungi lipite; completăm până la 5
    // sfărâmând cel mai lung prefix în celule de 8 (înălțimea totală rămâne corectă)
    while cells.len() < 5 {
        let (i, _) = cells
            .iter()
            .enumerate()
            .max_by_key(|(_, c)| c.len())
            .filter(|(_, c)| c.len() >= 2 * DRUM_CELL_W)?;
        let c = cells.remove(i);
        let (a, b2) = c.split_at(DRUM_CELL_W);
        cells.insert(i, b2.to_string());
        cells.insert(i, a.to_string());
    }
    if cells.len() == 5 {
        Some(cells)
    } else {
        None
    }
}

/// Drum: fiecare rând = etichetă + cinci stive (șiruri fără spații, de jos în sus;
/// vezi [`drum_split_row`] pentru stivele înalte, lipite).
fn parse_drum(render: &str) -> Option<Board> {
    let mut cells = Vec::new();
    let mut stacks = Vec::new();
    let mut seen = 0;
    for l in render.lines() {
        let Some((lab, body)) = l.split_once(' ') else {
            continue;
        };
        let Ok(label) = lab.parse::<usize>() else {
            continue;
        };
        if !(1..=5).contains(&label) {
            continue;
        }
        let Some(toks) = drum_split_row(body) else {
            continue;
        };
        for (x, t) in toks.iter().enumerate() {
            let st = if t == "." { "" } else { t.as_str() };
            cells.push(Cell {
                name: format!("{}{}", letter(x), label),
                col: x,
                row: 5 - label,
                ch: st.chars().last().unwrap_or('.'),
                num: st.chars().count() as i32,
            });
            stacks.push(st.to_string());
        }
        seen += 1;
    }
    if seen != 5 {
        return None;
    }
    Some(Board {
        kind: Kind::Drum,
        cols: 5,
        rows: 5,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::Stacks(stacks),
    })
}

/// Trei-pierde: rândurile `a`..`i` cu 5..9..5 celule; coloana = jumătăți de celulă
/// (`|r| + 2k`), vezi [`Mode::Hex`].
fn parse_tripierd(render: &str) -> Option<Board> {
    let mut cells = Vec::new();
    let mut seen = 0;
    for l in render.lines() {
        let mut it = l.split_whitespace();
        let Some(f) = it.next() else { continue };
        let mut fc = f.chars();
        let (Some(r), None) = (fc.next(), fc.next()) else {
            continue;
        };
        if !('a'..='i').contains(&r) {
            continue;
        }
        let toks: Vec<char> = it.filter_map(|t| t.chars().next()).collect();
        let i = (r as u8 - b'a') as usize;
        let want = 9 - i.abs_diff(4);
        if toks.len() != want || !toks.iter().all(|c| matches!(c, 'X' | 'O' | '.')) {
            continue;
        }
        for (k, ch) in toks.iter().enumerate() {
            cells.push(Cell {
                name: format!("{}{}", r, k + 1),
                col: i.abs_diff(4) + 2 * k,
                row: i,
                ch: *ch,
                num: 0,
            });
        }
        seen += 1;
    }
    if seen != 9 {
        return None;
    }
    Some(Board {
        kind: Kind::Tripierd,
        cols: 18,
        rows: 9,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

/// Nim: `a: | | | (3)`; băț `j` (de la stânga) al grămezii cu `h` bețe se numește
/// `<litera><h-j>` = mutarea care îl ia pe el și pe toate din dreapta lui.
fn parse_nim(render: &str) -> Option<Board> {
    let mut cells = Vec::new();
    let mut heaps = 0;
    let mut wide = 6;
    for l in render.lines() {
        let Some((lab, rest)) = l.split_once(':') else {
            continue;
        };
        let mut lc = lab.chars();
        let (Some(r), None) = (lc.next(), lc.next()) else {
            continue;
        };
        if !r.is_ascii_lowercase() {
            continue;
        }
        let h = rest.chars().filter(|c| *c == '|').count();
        wide = wide.max(h);
        for j in 0..h {
            cells.push(Cell {
                name: format!("{}{}", r, h - j),
                col: j,
                row: heaps,
                ch: '|',
                num: (h - j) as i32,
            });
        }
        heaps += 1;
    }
    if heaps == 0 {
        return None;
    }
    Some(Board {
        kind: Kind::Nim,
        cols: wide,
        rows: heaps,
        cells,
        links: vec![],
        active_row: None,
        extra: Extra::None,
    })
}

pub fn parse(kind: Kind, render: &str) -> Option<Board> {
    match kind {
        Kind::Hex => parse_hex(render),
        Kind::Connect4 => parse_connect4(render),
        Kind::Morris | Kind::Morabaraba => parse_morris(kind, render),
        Kind::Pits => parse_pits(render),
        Kind::Shogi => parse_shogi(render),
        Kind::Backgammon => parse_backgammon(render),
        Kind::Ludo | Kind::Pachisi => parse_race(kind, render),
        Kind::Puncte => parse_puncte(render),
        Kind::Rotire => parse_rotire(render),
        Kind::Coridor => parse_coridor(render),
        Kind::Drum => parse_drum(render),
        Kind::Tripierd => parse_tripierd(render),
        Kind::Nim => parse_nim(render),
        k => parse_grid(k, render),
    }
}

impl Board {
    /// La Mancala: doar gropile jucătorului la mutare se pot apăsa.
    pub fn with_mover(mut self, one: bool) -> Self {
        match self.kind {
            Kind::Pits => self.active_row = Some(if one { 1 } else { 0 }),
            Kind::Shogi => {
                let pre = if one { "S:" } else { "G:" };
                for c in &mut self.cells {
                    if let Some(rest) = c.name.strip_prefix(pre) {
                        c.name = rest.to_string();
                    }
                }
            }
            Kind::Ludo | Kind::Pachisi => {
                let goal = match self.extra {
                    Extra::Race { goal, .. } => goal as i32,
                    _ => i32::MAX,
                };
                let pre = if one { "1:" } else { "2:" };
                for c in &mut self.cells {
                    if c.num > 0 && c.num < goal {
                        if let Some(rest) = c.name.strip_prefix(pre) {
                            c.name = rest.to_string();
                        }
                    }
                }
                // piesele celui la mutare primele: câștigă la suprapuneri (hit-test)
                self.cells.sort_by_key(|c| c.name.contains(':'));
            }
            _ => {}
        }
        self
    }

    /// Nume în plus de evidențiat când mouse-ul stă peste celula `i` (laturi, sloturi,
    /// bețele care ar fi luate împreună cu cel de sub mouse).
    pub fn hover_names(&self, i: usize) -> Vec<String> {
        let c = &self.cells[i];
        match self.kind {
            Kind::Puncte | Kind::Coridor => vec![c.name.clone()],
            Kind::Nim => self
                .cells
                .iter()
                .filter(|o| o.row == c.row && o.col >= c.col)
                .map(|o| o.name.clone())
                .collect(),
            _ => vec![],
        }
    }

    pub fn clickable(&self, i: usize) -> bool {
        let c = &self.cells[i];
        match self.kind {
            Kind::Shogi => !c.name.contains(':') && !(c.name.ends_with('*') && c.num == 0),
            Kind::Ludo | Kind::Pachisi => !c.name.contains(':'),
            Kind::Puncte => matches!(c.name.as_bytes().first(), Some(b'o' | b'v')) && c.ch == ' ',
            Kind::Rotire => c.name.starts_with('q') || c.ch == '.',
            Kind::Strapungere
            | Kind::Izolare
            | Kind::Coridor
            | Kind::Drum
            | Kind::Tripierd
            | Kind::Nim => true,
            _ => match self.active_row {
                Some(r) => c.row == r && c.ch == 'o',
                None => true,
            },
        }
    }
}
