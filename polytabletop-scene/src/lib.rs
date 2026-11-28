//! Scenă 2D independentă de backend pentru PolyTabletop.
//!
//! `build(&Input)` transformă textul `render()`, mutările legale și id-ul jocului într-o
//! [`Scene`]: primitive de desen în coordonate logice + zone clicabile care duc la mutări.
//! Crate-ul este Rust pur (fără egui / web) și compilează pentru `wasm32`.
pub mod board;
pub mod cards;
pub mod compose;
pub mod doc;
pub mod json;
pub mod kinds;
pub mod layout;
pub mod markers;
pub mod scene;
pub mod skin;
pub mod table;
pub mod tk;
pub mod tk_c;
pub mod gfx;
pub mod layout_tcg;
pub mod layout_mini;
pub mod layout_strat;

pub use scene::*;

use layout::{Cv, Ctx, GridStyle};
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
}

impl<'a> Input<'a> {
    pub fn new(id: &'a str, render: &'a str, legal: &'a [String]) -> Input<'a> {
        Input { id, category: "", title: "", render, legal, last_move: None, pick: &[], mover_one: true, dark: false, width: 760.0 }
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
    let th = if inp.dark { Theme::dark() } else { Theme::light() };
    let (fam, skin) = table::lookup(inp.id, inp.category);
    let pal = skin::pal(skin, &th);
    let tk = tk_for(inp.id, inp.render, fam);
    let width = inp.width.clamp(300.0, 1100.0);
    // jetoane
    let mut union: HashSet<String> = HashSet::new();
    for m in inp.legal {
        for t in tk.tokens(m).0 {
            union.insert(t);
        }
    }
    let next: BTreeSet<String> = compose::next_squares_f(&|m| tk.tokens(m), inp.legal, inp.pick);
    let last: HashSet<String> = inp.last_move.map(|m| tk.tokens(m).0.into_iter().collect()).unwrap_or_default();
    let style = match skin {
        "kaya" => GridStyle::Lines,
        "felt" | "candy" | "paper" | "parchment" | "neon" | "generic" => GridStyle::Plain,
        _ => GridStyle::Checker,
    };
    let cx = Ctx { tk, union, next, pick: inp.pick.to_vec(), last, th: &th, pal, fam, skin, style };
    let mut cv = Cv::new(width, &cx);
    let card_rows: Vec<cards::Row> = match tk.spec {
        Some(spec) => cards::rows(spec, inp.render),
        None => vec![],
    };
    let row_labels: HashSet<String> = card_rows.iter().map(|r| r.label.trim().to_string()).collect();
    let has_title = !inp.title.is_empty();
    // tablă dedicată (geometrie proprie)?
    let special = tk.kind.filter(|k| kinds::handles(*k)).and_then(|k| board::parse(k, inp.render).map(|b| b.with_mover(inp.mover_one)));
    if let Some(b) = special {
        if has_title {
            cv.title(inp.title);
        }
        kinds::draw(&mut cv, &b);
        let foot = kinds::footer(b.kind, inp.render);
        for blk in doc::parse_body(&foot) {
            emit(&mut cv, &blk, &tk, &row_labels);
        }
    } else if dedicated(&mut cv, fam, inp) {
        // scenă dedicată familiei (tcg / miniaturi / strategie)
    } else {
        // strategie: titlu + stare + graf + panouri de jucător dedicate, restul textului generic
        let strat_rest: Option<String> = if fam == "strategy" { Some(layout_strat::pre(&mut cv, inp.render, inp.title, inp.mover_one)) } else { None };
        let (render_s, parse_title, has_title) = match &strat_rest {
            Some(r) => (r.as_str(), true, false),
            None => (inp.render, has_title, has_title),
        };
        let blocks = if strat_rest.is_some() { doc::parse_body(render_s) } else { doc::parse(render_s, parse_title) };
        let mut cards_done = tk.spec.is_none();
        if has_title {
            cv.title(inp.title);
            if tk.spec.is_some() {
                cv.card_rows(&card_rows);
                cards_done = true;
            }
        }
        for b in &blocks {
            emit(&mut cv, b, &tk, &row_labels);
            if !cards_done && matches!(b, doc::Block::Title(_)) {
                cv.card_rows(&card_rows);
                cards_done = true;
            }
        }
        if !cards_done {
            cv.card_rows(&card_rows);
        }
    }
    // mutări neacoperite de zone de jeton
    let claimed = cv.claimed.clone();
    let rest: Vec<String> = inp
        .legal
        .iter()
        .filter(|m| {
            let (t, _) = tk.tokens(m);
            t.is_empty() || !t.iter().all(|x| claimed.contains(x))
        })
        .cloned()
        .collect();
    cv.chips(&rest, CHIP_CAP);
    let y = cv.y;
    let mut sc = cv.sc;
    sc.h = (y + 6.0).max(120.0);
    sc.family = fam;
    sc.skin = skin;
    sc.legal = inp.legal.to_vec();
    sc.tk = tk;
    sc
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
        doc::Block::Dice { label, values } => cv.dice(label, values),
        doc::Block::Stats { label, items } => cv.stats(label, items),
        doc::Block::Items { label, items } => cv.items(label, items),
        doc::Block::Art(lines) => cv.art(lines),
        doc::Block::Turn { who, text } => cv.turn(*who, text),
        doc::Block::Hint(t) => cv.hint(t),
        doc::Block::Note { label, text } => {
            if tk.spec.is_some() && row_labels.contains(label.trim()) {
                return;
            }
            cv.note(label, text)
        }
    }
}
