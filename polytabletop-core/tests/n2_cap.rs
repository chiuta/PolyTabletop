//! n2: fixed-depth alpha-beta and fixed-iteration MCTS are bounded by the search cap, so a
//! slow game at a high level cannot "hang" the AI.
use polytabletop_core::ai::{best_move, set_fixed_search_cap_ms};
use polytabletop_core::{AiStyle, Game, Outcome, Player};
use std::time::{Duration, Instant};

#[derive(Clone)]
struct Wide {
    n: u32,
    h: u64,
    style: u8,
}

impl Game for Wide {
    type Move = u8;
    fn to_move(&self) -> Player {
        if self.n.is_multiple_of(2) {
            Player::One
        } else {
            Player::Two
        }
    }
    fn legal_moves(&self) -> Vec<u8> {
        if self.n >= 60 {
            Vec::new()
        } else {
            (0..25).collect()
        }
    }
    fn apply(&mut self, m: &u8) {
        self.n += 1;
        self.h = self.h.wrapping_mul(31).wrapping_add(*m as u64 + 1);
    }
    fn outcome(&self) -> Option<Outcome> {
        (self.n >= 60).then_some(Outcome::Draw)
    }
    fn evaluate(&self, _p: Player) -> i32 {
        (self.h % 1000) as i32
    }
    fn render(&self) -> String {
        format!("n={}", self.n)
    }
    fn format_move(&self, m: &u8) -> String {
        m.to_string()
    }
    fn ai_style(&self) -> AiStyle {
        if self.style == 0 {
            AiStyle::AlphaBeta(9)
        } else {
            AiStyle::Mcts(u32::MAX)
        }
    }
}

#[test]
fn fixed_searches_stop_at_the_cap() {
    set_fixed_search_cap_ms(Some(150));
    for style in [0u8, 1] {
        let g = Wide { n: 0, h: 7, style };
        let t = Instant::now();
        let m = best_move(&g, 3);
        let d = t.elapsed();
        assert!(
            m.is_some_and(|m| g.legal_moves().contains(&m)),
            "style {style}"
        );
        assert!(d < Duration::from_secs(5), "style {style}: {d:?}");
    }
    set_fixed_search_cap_ms(None);
}
