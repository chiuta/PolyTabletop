#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::needless_range_loop,
    clippy::approx_constant,
    clippy::manual_clamp,
    clippy::if_same_then_else,
    clippy::collapsible_if,
    clippy::collapsible_else_if
)]
//! Scenă 2D independentă de backend pentru PolyTabletop.
//!
//! `build(&Input)` transformă textul `render()`, mutările legale și id-ul jocului într-o
//! [`Scene`]: primitive de desen în coordonate logice + zone clicabile care duc la mutări.
//! Crate-ul este Rust pur (fără egui / web) și compilează pentru `wasm32`.
pub mod access;
pub mod board;
pub mod cardart;
pub mod cards;
pub mod compose;
pub mod d3;
pub mod doc;
pub mod fit;
pub mod flat;
pub mod gfx;
pub mod json;
pub mod kinds;
pub mod layout;
pub mod layout_board;
pub mod layout_cards;
pub mod layout_d;
pub mod layout_dice;
pub mod layout_games;
pub mod layout_mini;
pub mod layout_special;
pub mod layout_strat;
pub mod layout_tcg;
pub mod layout_word;
pub mod markers;
pub mod pieces;
pub mod scene;
pub mod skin;
pub mod svg;
pub mod table;
pub mod tk;
pub mod tk_c;

pub use scene::*;

use layout::{Ctx, Cv, GridStyle};
use std::collections::{BTreeSet, HashSet};

/// Intrarea constructorului de scene.
pub struct Input<'a> {
    pub id: &'a str,
    /// categoria jocului (`Playable::category`), folosită doar ca indiciu de rezervă
    pub category: &'a str,
    /// titlul jocului (localizat) pentru banner; gol = se deduce din prima linie a textului
    pub title: &'a str,
    pub render: &'a str,
    pub legal: &'a [String],
    /// ultima mutare jucată (evidențiată), dacă există
    pub last_move: Option<&'a str>,
    /// selecția curentă (jetoane deja apăsate)
    pub pick: &'a [String],
    /// la mutare e J1 (necesar la Mancala etc.)
    pub mover_one: bool,
    pub dark: bool,
    /// lățimea logică disponibilă (px); 320..=1100
    pub width: f32,
    /// paletă sigură pentru daltonism
    pub palette: access::CbPalette,
    /// contrast înalt
    pub contrast: bool,
}

impl<'a> Input<'a> {
    pub fn new(id: &'a str, render: &'a str, legal: &'a [String]) -> Input<'a> {
        Input {
            id,
            category: "",
            title: "",
            render,
            legal,
            last_move: None,
            pick: &[],
            mover_one: true,
            dark: false,
            width: 760.0,
            palette: access::CbPalette::Default,
            contrast: false,
        }
    }
}

fn tk_for(id: &str, render: &str, fam: &str) -> tk::Tk {
    tk::Tk {
        kind: board::kind_of(id),
        spec: cards::spec_for(id),
        no_cards: id == "bridge" && !render.contains("Contract:"),
        ext: match fam {
            "tcg" => tk_c::EXT_TCG,
            "mini" => tk_c::EXT_MINI,
            "strategy" => tk_c::EXT_STRAT,
            _ => tk_c::EXT_NONE,
        },
    }
}

const CHIP_CAP: usize = 48;

/// Construiește scena pentru o stare de joc.
pub fn build(inp: &Input) -> Scene {
    let th = if inp.dark {
        Theme::dark()
    } else {
        Theme::light()
    }
    .accessible(inp.palette, inp.contrast);
    let (fam, skin) = table::lookup(inp.id, inp.category);
    let pal = skin::pal(skin, &th);
    let tk = tk_for(inp.id, inp.render, fam);
    let width = if inp.width.is_finite() {
        inp.width.clamp(300.0, 1100.0)
    } else {
        760.0
    };
    // jetoane
    let mut union: HashSet<String> = HashSet::new();
    for m in inp.legal {
        for t in tk.tokens(m).0 {
            union.insert(t);
        }
    }
    let next: BTreeSet<String> = compose::next_squares_f(&|m| tk.tokens(m), inp.legal, inp.pick);
    let last: HashSet<String> = inp
        .last_move
        .map(|m| tk.tokens(m).0.into_iter().collect())
        .unwrap_or_default();
    let style = match skin {
        "kaya" => GridStyle::Lines,
        "felt" | "candy" | "paper" | "parchment" | "neon" | "generic" => GridStyle::Plain,
        _ => GridStyle::Checker,
    };
    let cx = Ctx {
        tk,
        union,
        next,
        pick: inp.pick.to_vec(),
        last,
        th: &th,
        pal,
        fam,
        skin,
        style,
    };
    let mut cv = Cv::new(width, &cx);
    let card_rows: Vec<cards::Row> = match tk.spec {
        Some(spec) => cards::rows(spec, inp.render),
        None => vec![],
    };
    let row_labels: HashSet<String> = card_rows
        .iter()
        .map(|r| r.label.trim().to_string())
        .collect();
    let has_title = !inp.title.is_empty();
    // tablă dedicată (geometrie proprie)?
    let mut sheet_handled: Vec<String> = vec![];
    let mut decor_d = false;
    let special = tk
        .kind
        .filter(|k| kinds::handles(*k))
        .and_then(|k| board::parse(k, inp.render).map(|b| b.with_mover(inp.mover_one)));
    // table recunoscute după id (Sudoku, Bătălia navală, rânduri de gropi)
    let mut by_id: Option<String> = None;
    if special.is_none() && layout_games::handles(inp.id) {
        let (n0, h0, y0) = (cv.sc.items.len(), cv.sc.hits.len(), cv.y);
        if has_title {
            cv.title(inp.title);
        }
        by_id = layout_games::draw(&mut cv, inp.id, inp.render, inp.legal);
        if by_id.is_none() {
            cv.sc.items.truncate(n0);
            cv.sc.hits.truncate(h0);
            cv.y = y0;
        }
    }
    if let Some(foot) = by_id {
        for blk in doc::parse_body(&foot) {
            emit(&mut cv, &blk, &tk, &row_labels);
        }
    } else if let Some(b) = special {
        if has_title {
            cv.title(inp.title);
        }
        kinds::draw(&mut cv, &b);
        let foot = kinds::footer(b.kind, inp.render);
        for blk in doc::parse_body(&foot) {
            emit(&mut cv, &blk, &tk, &row_labels);
        }
    } else if layout_word::handles(inp.id) {
        if has_title {
            cv.title(inp.title);
        }
        let (rest_txt, handled) = layout_word::draw(&mut cv, inp.id, inp.render, inp.legal);
        sheet_handled = handled;
        for blk in doc::parse_body(&rest_txt) {
            emit(&mut cv, &blk, &tk, &row_labels);
        }
    } else if dedicated(&mut cv, fam, inp) {
        // scenă dedicată familiei (tcg / miniaturi)
    } else {
        // strategie: titlu + stare + graf + panouri de jucător dedicate, restul textului generic
        let strat_rest: Option<String> = if fam == "strategy" {
            Some(layout_strat::pre(
                &mut cv,
                inp.render,
                inp.title,
                inp.mover_one,
            ))
        } else {
            None
        };
        let sheet = if fam == "dice" {
            layout_dice::extract_sheet(inp.render)
        } else {
            None
        };
        let fam_d = layout_d::handles(fam) && tk.spec.is_none();
        if fam_d && has_title {
            layout_d::title(&mut cv, fam, inp.title);
        }
        let render_d: String = if fam_d {
            layout_d::pre(&mut cv, fam, inp.render)
        } else {
            String::new()
        };
        decor_d = fam_d;
        let body: String = match (&strat_rest, &sheet) {
            (Some(r), _) => r.clone(),
            (None, Some(sh)) => sh.rest.clone(),
            _ if fam_d => render_d.clone(),
            _ => inp.render.to_string(),
        };
        let (parse_title, has_title) = if strat_rest.is_some() {
            (true, false)
        } else {
            (has_title, has_title)
        };
        let blocks = if strat_rest.is_some() {
            doc::parse_body(&body)
        } else {
            doc::parse(&body, parse_title)
        };
        let mut cards_done = tk.spec.is_none();
        if has_title {
            if !fam_d {
                cv.title(inp.title);
            }
            if let Some(sh) = &sheet {
                sheet_handled = layout_dice::sheet(&mut cv, sh, inp.legal);
            }
            if tk.spec.is_some() {
                draw_rows(&mut cv, &card_rows, inp, fam);
                cards_done = true;
            }
        }
        for b in &blocks {
            emit(&mut cv, b, &tk, &row_labels);
            if !cards_done && matches!(b, doc::Block::Title(_)) {
                draw_rows(&mut cv, &card_rows, inp, fam);
                cards_done = true;
            }
        }
        if !cards_done {
            draw_rows(&mut cv, &card_rows, inp, fam);
        }
    }
    // mutări neacoperite de zone de jeton
    let claimed = cv.claimed.clone();
    let rest: Vec<String> = inp
        .legal
        .iter()
        .filter(|m| {
            let (t, _) = tk.tokens(m);
            (t.is_empty() || !t.iter().all(|x| claimed.contains(x))) && !sheet_handled.contains(m)
        })
        .cloned()
        .collect();
    let rest = if fam == "dice" {
        layout_dice::move_groups(&mut cv, rest)
    } else {
        rest
    };
    cv.chips(&rest, CHIP_CAP);
    let y = cv.y;
    let mut sc = cv.sc;
    sc.h = (y + 6.0).max(120.0);
    if decor_d {
        let dec = layout_d::decor(fam, sc.w, sc.h, &th);
        sc.items.splice(0..0, dec);
    }
    sc.family = fam;
    sc.skin = skin;
    sc.legal = inp.legal.to_vec();
    sc.tk = tk;
    sc
}

/// Rândurile de cărți: masă de cărți dedicată pentru familia „cards”, altfel rândurile generice.
fn draw_rows(cv: &mut Cv, rows: &[cards::Row], inp: &Input, fam: &str) {
    if fam == "cards" && !rows.is_empty() {
        layout_cards::card_table(cv, rows, inp.render, inp.id);
    } else {
        cv.card_rows(rows);
    }
}

/// Scene dedicate pe familii (fiecare în fișierul ei `layout_*.rs`).
fn dedicated(cv: &mut Cv, fam: &str, inp: &Input) -> bool {
    match fam {
        "tcg" => layout_tcg::draw(cv, inp.render, inp.title, inp.mover_one),
        "mini" => layout_mini::draw(cv, inp.render, inp.title, inp.mover_one),
        _ => false,
    }
}

fn emit(cv: &mut Cv, b: &doc::Block, tk: &tk::Tk, row_labels: &HashSet<String>) {
    match b {
        doc::Block::Title(t) => cv.title(t),
        doc::Block::Grid(g) => cv.grid(g),
        doc::Block::Strip { label, chars } => cv.strip(label, chars),
        doc::Block::Tiles { label, toks } => {
            if cv.cx.fam == "dice" && layout_dice::dice_tiles(cv, label, toks) {
                return;
            }
            if tk.spec.is_some() && (row_labels.contains(label.trim()) || label.is_empty()) {
                return;
            }
            cv.tiles(label, toks)
        }
        doc::Block::Dominoes { label, pairs } => {
            if tk.spec.is_some() && row_labels.contains(label.trim()) {
                return;
            }
            cv.dominoes(label, pairs)
        }
        doc::Block::Dice { label, values } => {
            if cv.cx.fam == "dice" {
                layout_dice::tray(cv, label, values)
            } else {
                cv.dice(label, values)
            }
        }
        doc::Block::Stats { label, items } => cv.stats(label, items),
        doc::Block::Items { label, items } => cv.items(label, items),
        doc::Block::Art(lines) => cv.art(lines),
        doc::Block::Turn { who, text } => cv.turn(*who, text),
        doc::Block::Hint(t) => cv.hint(t),
        doc::Block::Note { label, text } => {
            if tk.spec.is_some()
                && (row_labels.contains(label.trim()) || layout_cards::redundant_note(label, text))
            {
                return;
            }
            if cv.cx.fam == "dice" {
                let full = if label.is_empty() {
                    text.clone()
                } else {
                    format!("{label}: {text}")
                };
                if let Some((head, vals)) = layout_dice::inline_dice(&full) {
                    layout_dice::tray(cv, &head, &vals);
                    return;
                }
            }
            cv.note(label, text)
        }
    }
}
