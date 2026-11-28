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
pub mod layout;
pub mod markers;
pub mod scene;
pub mod skin;
pub mod table;
pub mod tk;

pub use scene::*;

use layout::{Cv, Ctx, GridStyle};
use std::collections::{BTreeSet, HashSet};

/// Intrarea constructorului de scene.
pub struct Input<'a> {
    pub id: &'a str,
    /// categoria jocului (`Playable::category`), folosită doar ca indiciu de rezervă
    pub category: &'a str,
    pub render: &'a str,
    pub legal: &'a [String],
    /// ultima mutare jucată (evidențiată), dacă există
    pub last_move: Option<&'a str>,
    /// selecția curentă (jetoane deja apăsate)
    pub pick: &'a [String],
    pub dark: bool,
    /// lățimea logică disponibilă (px); 320..=1100
    pub width: f32,
}

impl<'a> Input<'a> {
    pub fn new(id: &'a str, render: &'a str, legal: &'a [String]) -> Input<'a> {
        Input { id, category: "", render, legal, last_move: None, pick: &[], dark: false, width: 760.0 }
    }
}

fn tk_for(id: &str, render: &str) -> tk::Tk {
    tk::Tk {
        kind: board::kind_of(id),
        spec: cards::spec_for(id),
        no_cards: id == "bridge" && !render.contains("Contract:"),
    }
}

const CHIP_CAP: usize = 48;

/// Construiește scena pentru o stare de joc.
pub fn build(inp: &Input) -> Scene {
    let th = if inp.dark { Theme::dark() } else { Theme::light() };
    let (fam, skin) = table::lookup(inp.id, inp.category);
    let pal = skin::pal(skin, &th);
    let tk = tk_for(inp.id, inp.render);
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
    let blocks = doc::parse(inp.render);
    // rânduri de cărți recunoscute (jocuri cu specificație)
    let card_rows: Vec<cards::Row> = match tk.spec {
        Some(spec) => cards::rows(spec, inp.render),
        None => vec![],
    };
    let row_labels: HashSet<String> = card_rows.iter().map(|r| r.label.trim().to_string()).collect();
    let mut cards_done = tk.spec.is_none();
    for b in &blocks {
        match b {
            doc::Block::Title(t) => cv.title(t),
            doc::Block::Grid(g) => cv.grid(g),
            doc::Block::Strip { label, chars } => cv.strip(label, chars),
            doc::Block::Tiles { label, toks } => {
                if tk.spec.is_some() && (row_labels.contains(label.trim()) || label.is_empty()) {
                    continue;
                }
                cv.tiles(label, toks)
            }
            doc::Block::Dominoes { label, pairs } => {
                if tk.spec.is_some() && row_labels.contains(label.trim()) {
                    continue;
                }
                cv.dominoes(label, pairs)
            }
            doc::Block::Dice { label, values } => cv.dice(label, values),
            doc::Block::Stats { label, items } => cv.stats(label, items),
            doc::Block::Items { label, items } => cv.items(label, items),
            doc::Block::Art(lines) => cv.art(lines),
            doc::Block::Note { label, text } => {
                if tk.spec.is_some() && row_labels.contains(label.trim()) {
                    continue;
                }
                cv.note(label, text)
            }
        }
        if !cards_done && matches!(b, doc::Block::Title(_)) {
            cv.card_rows(&card_rows);
            cards_done = true;
        }
    }
    if !cards_done {
        cv.card_rows(&card_rows);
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
