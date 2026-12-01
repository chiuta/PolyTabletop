//! Varianta 2D „plată” a cărților, zarurilor și pieselor de domino (vedere de sus, ca pe o planșă tipărită):
//! fișe crem cu contur gros, indice mari, fără umbre, lustru sau gradiente. Aceeași înfățișare ca în
//! `docs/play/scene.js` (`flatCard` / `flatDie` / `flatDomino`), ca să arate la fel în aplicație și în browser.
//! Vederea 3D și randarea „bogată” din `cards.rs` rămân neschimbate.

use crate::cards::{draw_suit, CardState, INK, RED};
use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use polytabletop_scene::cards::{Card, Rank};
use std::sync::atomic::{AtomicBool, Ordering};

const PAPER: Color32 = Color32::from_rgb(0xff, 0xfd, 0xf8);
const BACK: Color32 = Color32::from_rgb(0x7a, 0x2f, 0x27);
const BACK_LINE: Color32 = Color32::from_rgb(0xf0, 0xd9, 0xa8);
const PURPLE: Color32 = Color32::from_rgb(0x3b, 0x2a, 0x5e);
const HINT: Color32 = Color32::from_rgb(0xd4, 0x93, 0x2a);
const SELECT: Color32 = Color32::from_rgb(0xe0, 0x9a, 0x1a);

/// Accente generice pentru cărțile fără rang recunoscut (aceeași listă ca în browser).
pub const TINTS: [Color32; 8] = [
    Color32::from_rgb(0xb3, 0x26, 0x1e),
    Color32::from_rgb(0x1f, 0x6f, 0x5c),
    Color32::from_rgb(0xc8, 0x83, 0x2a),
    Color32::from_rgb(0x3b, 0x5f, 0x9e),
    Color32::from_rgb(0x7a, 0x4a, 0x8c),
    Color32::from_rgb(0x8a, 0x6d, 0x1d),
    Color32::from_rgb(0x2a, 0x7f, 0x8f),
    Color32::from_rgb(0x8d, 0x4b, 0x3a),
];

static FLAT: AtomicBool = AtomicBool::new(false);

/// Dacă `draw_card` / `draw_die` / `draw_domino` / `draw_back` din `cards.rs` desenează plat.
pub fn is_flat() -> bool {
    FLAT.load(Ordering::Relaxed)
}

/// Se setează în fiecare cadru: plat în vederea 2D, bogat în rest.
pub fn set_flat(on: bool) {
    FLAT.store(on, Ordering::Relaxed);
}

/// Inel de stare în jurul unei piese plate.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ring {
    None,
    Hint(Color32),
    Selected(Color32),
    Last(Color32),
}

impl Ring {
    pub fn of(st: CardState) -> Ring {
        match st {
            CardState::Hover => Ring::Hint(HINT),
            CardState::Selected => Ring::Selected(SELECT),
            CardState::Normal | CardState::Disabled => Ring::None,
        }
    }
    pub fn scene(st: polytabletop_scene::State, mk: &[polytabletop_scene::Color; 5]) -> Ring {
        use polytabletop_scene::State;
        let c = |i: usize| Color32::from_rgba_unmultiplied(mk[i].0, mk[i].1, mk[i].2, mk[i].3);
        match st {
            State::Hint => Ring::Hint(c(0)),
            State::Selected => Ring::Selected(c(1)),
            State::Last => Ring::Last(c(2)),
            State::Normal | State::Dim => Ring::None,
        }
    }
}

fn ring(p: &Painter, r: Rect, rad: f32, ring: Ring) {
    match ring {
        Ring::None => {}
        Ring::Hint(c) => {
            p.rect_filled(r, rad, c.gamma_multiply(0.16));
            p.rect_stroke(
                r.expand(2.0),
                rad + 2.0,
                Stroke::new(3.0, c),
                StrokeKind::Middle,
            );
        }
        Ring::Selected(c) => {
            p.rect_stroke(
                r.expand(2.5),
                rad + 2.5,
                Stroke::new(4.0, c),
                StrokeKind::Middle,
            );
        }
        Ring::Last(c) => {
            // linie întreruptă
            let r = r.expand(2.0);
            let s = Stroke::new(3.0, c);
            let seg = |a: Pos2, b: Pos2| {
                p.add(eframe::egui::Shape::dashed_line(&[a, b], s, 5.0, 3.0));
            };
            seg(r.left_top(), r.right_top());
            seg(r.right_top(), r.right_bottom());
            seg(r.right_bottom(), r.left_bottom());
            seg(r.left_bottom(), r.left_top());
        }
    }
}

fn faded(p: &Painter, st: CardState) -> Painter {
    let mut q = p.clone();
    if st == CardState::Disabled {
        q.multiply_opacity(0.5);
    }
    q
}

fn text(p: &Painter, at: Pos2, a: Align2, s: &str, size: f32, col: Color32) {
    p.text(at, a, s, FontId::proportional(size), col);
}

/// Poziții de puncte pentru fețele 0..=6 în [-1,1]².
fn pips(n: u8) -> &'static [(f32, f32)] {
    match n {
        1 => &[(0.0, 0.0)],
        2 => &[(-1.0, -1.0), (1.0, 1.0)],
        3 => &[(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0)],
        4 => &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)],
        5 => &[
            (-1.0, -1.0),
            (1.0, -1.0),
            (0.0, 0.0),
            (-1.0, 1.0),
            (1.0, 1.0),
        ],
        6 => &[
            (-1.0, -1.0),
            (1.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (-1.0, 1.0),
            (1.0, 1.0),
        ],
        _ => &[],
    }
}

fn draw_pips(p: &Painter, area: Rect, n: u8, radius: f32) {
    let s = area.width().min(area.height());
    for (x, y) in pips(n) {
        p.circle_filled(
            Pos2::new(
                area.center().x + x * s * 0.27,
                area.center().y + y * s * 0.27,
            ),
            radius,
            INK,
        );
    }
}

/// Eticheta mare a unei cărți.
fn rank_label(c: &Card) -> String {
    match c.rank {
        Rank::Joker => "Jk".into(),
        Rank::Excuse => "Ex".into(),
        _ => c.label(),
    }
}

/// Fața unei cărți standard, plat.
pub fn card(p: &Painter, rect: Rect, c: &Card, st: CardState, rg: Ring) {
    let q = faded(p, st);
    let (w, h) = (rect.width(), rect.height());
    let rad = (w.min(h) * 0.08).max(2.0);
    q.rect_filled(rect, rad, PAPER);
    q.rect_stroke(rect, rad, Stroke::new(1.6, INK), StrokeKind::Inside);
    let col = match (c.rank, c.suit) {
        (Rank::Trump(_) | Rank::Excuse, _) => PURPLE,
        (_, Some(s)) => match s {
            polytabletop_scene::cards::Suit::Hearts
            | polytabletop_scene::cards::Suit::Diamonds
            | polytabletop_scene::cards::Suit::Cups => RED,
            _ => INK,
        },
        (_, None) => {
            if c.rank == Rank::Joker {
                RED
            } else {
                INK
            }
        }
    };
    let lab = rank_label(c);
    let fs = (w * if lab.chars().count() > 1 { 0.3 } else { 0.38 }).max(11.0);
    text(
        &q,
        rect.min + Vec2::new(w * 0.09, h * 0.03),
        Align2::LEFT_TOP,
        &lab,
        fs,
        col,
    );
    match c.suit {
        Some(s) => draw_suit(
            &q,
            Pos2::new(rect.center().x, rect.min.y + h * 0.66),
            (w * 0.3).min(h * 0.22),
            s,
            false,
        ),
        None => text(
            &q,
            Pos2::new(rect.center().x, rect.min.y + h * 0.62),
            Align2::CENTER_CENTER,
            &lab,
            w * 0.4,
            col,
        ),
    }
    ring(p, rect, rad, rg);
}

/// Carte generică (text scurt + accent), plat.
pub fn generic(p: &Painter, rect: Rect, txt: &str, tint: u8, st: CardState, rg: Ring) {
    let q = faded(p, st);
    let (w, h) = (rect.width(), rect.height());
    let rad = (w.min(h) * 0.08).max(2.0);
    q.rect_filled(rect, rad, PAPER);
    q.rect_stroke(rect, rad, Stroke::new(1.6, INK), StrokeKind::Inside);
    let band = Rect::from_min_size(
        rect.min + Vec2::splat(3.0),
        Vec2::new((w - 6.0).max(1.0), (h * 0.16).max(6.0)),
    );
    q.rect_filled(band, rad * 0.7, TINTS[tint as usize % 8]);
    // textul lung se micșorează să încapă în lățimea cărții
    let n = txt.chars().count().max(1) as f32;
    let size = (w * 0.34).min(22.0).min(w * 0.88 / (n * 0.55));
    text(
        &q,
        Pos2::new(rect.center().x, rect.min.y + h * 0.6),
        Align2::CENTER_CENTER,
        txt,
        size.max(8.0),
        INK,
    );
    ring(p, rect, rad, rg);
}

/// Spatele unei cărți, plat.
pub fn back(p: &Painter, rect: Rect, st: CardState, rg: Ring) {
    let q = faded(p, st);
    let (w, h) = (rect.width(), rect.height());
    let rad = (w.min(h) * 0.08).max(2.0);
    q.rect_filled(rect, rad, BACK);
    q.rect_stroke(rect, rad, Stroke::new(1.6, INK), StrokeKind::Inside);
    q.rect_stroke(
        Rect::from_min_size(
            rect.min + Vec2::splat(w * 0.1),
            Vec2::new(w * 0.8, (h - w * 0.2).max(1.0)),
        ),
        rad,
        Stroke::new(1.4, BACK_LINE),
        StrokeKind::Inside,
    );
    let r = w.min(h) * 0.22;
    let c = rect.center();
    q.add(eframe::egui::Shape::convex_polygon(
        vec![
            Pos2::new(c.x, c.y - r),
            Pos2::new(c.x + r, c.y),
            Pos2::new(c.x, c.y + r),
            Pos2::new(c.x - r, c.y),
        ],
        BACK_LINE,
        Stroke::NONE,
    ));
    ring(p, rect, rad, rg);
}

/// Zar, plat: pătrat alb cu contur gros și puncte.
pub fn die(p: &Painter, rect: Rect, value: u8, st: CardState, rg: Ring) {
    let q = faded(p, st);
    let s = rect.width().min(rect.height());
    let rad = s * 0.14;
    q.rect_filled(rect, rad, PAPER);
    q.rect_stroke(rect, rad, Stroke::new(2.0, INK), StrokeKind::Inside);
    draw_pips(&q, rect, value, s * 0.09);
    ring(p, rect, rad, rg);
}

/// Domino, plat (orizontal dacă lățimea ≥ înălțimea).
pub fn domino(p: &Painter, rect: Rect, a: u8, b: u8, st: CardState, rg: Ring) {
    let q = faded(p, st);
    let horizontal = rect.width() >= rect.height();
    let short = rect.width().min(rect.height());
    let rad = short * 0.14;
    q.rect_filled(rect, rad, PAPER);
    q.rect_stroke(rect, rad, Stroke::new(1.8, INK), StrokeKind::Inside);
    let (h0, h1, m1, m2) = if horizontal {
        let hw = rect.width() / 2.0;
        (
            Rect::from_min_size(rect.min, Vec2::new(hw, rect.height())),
            Rect::from_min_size(
                Pos2::new(rect.min.x + hw, rect.min.y),
                Vec2::new(hw, rect.height()),
            ),
            Pos2::new(rect.center().x, rect.min.y + short * 0.12),
            Pos2::new(rect.center().x, rect.max.y - short * 0.12),
        )
    } else {
        let hh = rect.height() / 2.0;
        (
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), hh)),
            Rect::from_min_size(
                Pos2::new(rect.min.x, rect.min.y + hh),
                Vec2::new(rect.width(), hh),
            ),
            Pos2::new(rect.min.x + short * 0.12, rect.center().y),
            Pos2::new(rect.max.x - short * 0.12, rect.center().y),
        )
    };
    q.line_segment([m1, m2], Stroke::new(1.8, INK));
    for (v, hr) in [(a, h0), (b, h1)] {
        if v <= 6 {
            draw_pips(&q, hr, v, hr.width().min(hr.height()) * 0.085);
        } else {
            text(
                &q,
                hr.center(),
                Align2::CENTER_CENTER,
                &v.to_string(),
                hr.width().min(hr.height()) * 0.55,
                INK,
            );
        }
    }
    ring(p, rect, rad, rg);
}

#[cfg(test)]
mod tests {
    use super::*;
    use polytabletop_scene::cards::{Deck, Suit};

    fn run(f: impl Fn(&Painter)) -> usize {
        let ctx = eframe::egui::Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            f(ui.painter());
        });
        out.textures_delta.clear();
        out.shapes.len()
    }

    #[test]
    fn flat_pieces_draw_something_in_every_state() {
        let r = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(58.0, 84.0));
        let c = Card {
            rank: Rank::Num(7),
            suit: Some(Suit::Hearts),
            deck: Deck::French,
        };
        for st in [
            CardState::Normal,
            CardState::Hover,
            CardState::Selected,
            CardState::Disabled,
        ] {
            assert!(run(|p| card(p, r, &c, st, Ring::of(st))) > 2);
            assert!(run(|p| die(p, r, 5, st, Ring::of(st))) > 2);
            assert!(run(|p| domino(p, r, 3, 9, st, Ring::of(st))) > 2);
            assert!(run(|p| back(p, r, st, Ring::of(st))) > 2);
            assert!(run(|p| generic(p, r, "Foarte lung", 3, st, Ring::of(st))) > 2);
        }
    }
}
