//! Descompunerea unei mutări în „jetoane” clicabile (pătrate, cărți, numere).
use crate::board::Kind;
use crate::cards::{self, Part, Spec};
use crate::compose;

#[derive(Clone, Copy, Debug)]
pub struct Tk {
    pub kind: Option<Kind>,
    pub spec: Option<Spec>,
    /// bridge în licitație: „2c” este ofertă, nu carte
    pub no_cards: bool,
    /// jetoane extinse (vezi `tk_c`): 0 = generic, 1 = tcg
    pub ext: u8,
}

impl Tk {
    pub fn plain() -> Tk {
        Tk {
            kind: None,
            spec: None,
            no_cards: false,
            ext: 0,
        }
    }

    /// (jetoane, sufix). Jetoane goale = mutare „specială” (buton).
    pub fn tokens(&self, m: &str) -> (Vec<String>, String) {
        let t = m.trim();
        if self.ext == crate::tk_c::EXT_TCG {
            if let Some(r) = crate::tk_c::tcg(t) {
                return r;
            }
        }
        if self.ext == crate::tk_c::EXT_STRAT {
            if let Some(r) = crate::tk_c::strat(t) {
                return r;
            }
        }
        if self.ext == crate::tk_c::EXT_MINI {
            if let Some(r) = crate::tk_c::mini(t) {
                return r;
            }
        }
        if let (Some(spec), false) = (self.spec, self.no_cards) {
            if let Some(parts) = cards::parse_move(t, spec) {
                let toks: Vec<String> = parts
                    .iter()
                    .filter_map(|p| match p {
                        Part::Card(c) => Some(c.token()),
                        Part::Domino(a, b) => Some(format!("{a}-{b}")),
                        _ => None,
                    })
                    .collect();
                if !toks.is_empty() {
                    return (toks, String::new());
                }
            }
        }
        if self.kind.is_some() {
            let r = compose::tokenize_k(self.kind, t);
            if !r.0.is_empty() {
                return r;
            }
        }
        // domino „9-7”
        if is_pair(t) {
            return (vec![t.to_string()], String::new());
        }
        if t.contains(' ') || t.contains('@') {
            let mut toks = Vec::new();
            let mut suf = String::new();
            for w in t.split(|c: char| c == ' ' || c == '@') {
                let w = w.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '«' | '»'));
                if w.is_empty() {
                    continue;
                }
                if w.chars().any(|c| c.is_ascii_digit()) && w.chars().count() <= 8 {
                    toks.push(w.to_string());
                } else {
                    suf.push_str(w);
                }
            }
            if !toks.is_empty() {
                return (toks, suf);
            }
        }
        compose::tokenize_k(self.kind, t)
    }
}

fn is_pair(t: &str) -> bool {
    match t.split_once('-') {
        Some((a, b)) => {
            !a.is_empty()
                && !b.is_empty()
                && a.len() <= 2
                && b.len() <= 2
                && a.chars().all(|c| c.is_ascii_digit())
                && b.chars().all(|c| c.is_ascii_digit())
        }
        None => false,
    }
}
