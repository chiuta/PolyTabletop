//! Joc de la tastatură: un cursor se mută cu săgețile peste celulele / zonele clicabile (după poziție pe ecran),
//! `,` / `.` îl mută la precedenta / următoarea țintă, `Enter` / `Space` selectează. Funcții pure, testabile.

use eframe::egui::{self, Key, Modifiers, Pos2, Vec2};

/// Ce a cerut tastatura în acest cadru.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// săgeată (dx, dy) cu valori în {-1, 0, 1}
    Dir(i8, i8),
    Prev,
    Next,
    Select,
}

/// Citește (și consumă) tastele de joc. Nu face nimic cât se scrie într-un câmp de text.
/// `arrows` = săgețile mută cursorul (în 3D ele rotesc camera).
pub fn read(ctx: &egui::Context, arrows: bool) -> Option<Act> {
    if ctx.egui_wants_keyboard_input() {
        return None;
    }
    let k = |key: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    if arrows {
        for (key, d) in [
            (Key::ArrowLeft, (-1, 0)),
            (Key::ArrowRight, (1, 0)),
            (Key::ArrowUp, (0, -1)),
            (Key::ArrowDown, (0, 1)),
        ] {
            if k(key) {
                return Some(Act::Dir(d.0, d.1));
            }
        }
    }
    if k(Key::Comma) {
        return Some(Act::Prev);
    }
    if k(Key::Period) {
        return Some(Act::Next);
    }
    if k(Key::Enter) || k(Key::Space) {
        return Some(Act::Select);
    }
    None
}

/// Următorul / precedentul într-o listă circulară de `n` elemente (`None` → primul / ultimul).
pub fn cycle(n: usize, cur: Option<usize>, fwd: bool) -> Option<usize> {
    if n == 0 {
        return None;
    }
    Some(match (cur, fwd) {
        (None, true) => 0,
        (None, false) => n - 1,
        (Some(c), true) => (c.min(n - 1) + 1) % n,
        (Some(c), false) => (c.min(n - 1) + n - 1) % n,
    })
}

/// Ținta cea mai apropiată în direcția `(dx, dy)` față de punctul `from` (centrul cursorului); la margine sare pe
/// partea opusă. `pts[i]` = centrul țintei `i`. Fără cursor: ținta din colțul de la care „începe” direcția.
pub fn step(pts: &[Pos2], from: Option<Pos2>, dx: i8, dy: i8) -> Option<usize> {
    if pts.is_empty() {
        return None;
    }
    let Some(o) = from else {
        let key = |p: &Pos2| p.x * dx as f32 + p.y * dy as f32 + (p.x + p.y) * 1e-4;
        return (0..pts.len()).min_by(|a, b| key(&pts[*a]).total_cmp(&key(&pts[*b])));
    };
    let dir = Vec2::new(dx as f32, dy as f32);
    let rel = |p: Pos2| {
        let d = p - o;
        (
            d.x * dir.x + d.y * dir.y,
            (d.x * dir.y - d.y * dir.x).abs(),
            d.length(),
        )
    };
    // o țintă „în direcție” trebuie să fie mai mult în față decât alături
    let best = (0..pts.len())
        .filter_map(|i| {
            let (along, lateral, len) = rel(pts[i]);
            (len > 0.5 && along > 0.5 && lateral <= along * 1.2 + 1.0)
                .then_some((i, along + 2.5 * lateral))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i);
    if best.is_some() {
        return best;
    }
    // înfășurare: cea mai îndepărtată țintă pe partea opusă, cu cea mai mică abatere laterală
    (0..pts.len())
        .filter(|i| rel(pts[*i]).2 > 0.5)
        .min_by(|a, b| {
            let f = |i: &usize| {
                let (along, lateral, _) = rel(pts[*i]);
                lateral * 4.0 + along
            };
            f(a).total_cmp(&f(b))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(n: usize) -> Vec<Pos2> {
        (0..n * n)
            .map(|i| Pos2::new((i % n) as f32 * 40.0, (i / n) as f32 * 40.0))
            .collect()
    }

    #[test]
    fn arrows_walk_a_grid_and_wrap() {
        let g = grid(4);
        let at = |i: usize| Some(g[i]);
        assert_eq!(step(&g, at(5), 1, 0), Some(6));
        assert_eq!(step(&g, at(5), -1, 0), Some(4));
        assert_eq!(step(&g, at(5), 0, 1), Some(9));
        assert_eq!(step(&g, at(5), 0, -1), Some(1));
        // margine: sare pe partea opusă, pe același rând / coloană
        assert_eq!(step(&g, at(7), 1, 0), Some(4));
        assert_eq!(step(&g, at(13), 0, 1), Some(1));
        // pe un rând se vizitează doar rândul
        let mut c = 0;
        let mut seen = std::collections::HashSet::new();
        for _ in 0..16 {
            seen.insert(c);
            c = step(&g, Some(g[c]), 1, 0).unwrap();
        }
        assert_eq!(seen.len(), 4, "pe un rând se vizitează doar rândul");
    }

    #[test]
    fn every_target_is_reachable_by_arrows() {
        // hex / zig-zag: poziții neregulate
        let pts: Vec<Pos2> = (0..30)
            .map(|i| {
                Pos2::new(
                    (i % 7) as f32 * 31.0 + (i / 7 % 2) as f32 * 15.0,
                    (i / 7) as f32 * 27.0,
                )
            })
            .collect();
        let mut reach = std::collections::HashSet::new();
        let mut frontier = vec![0usize];
        while let Some(c) = frontier.pop() {
            if !reach.insert(c) {
                continue;
            }
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(n) = step(&pts, Some(pts[c]), d.0, d.1) {
                    frontier.push(n);
                }
            }
        }
        assert_eq!(reach.len(), pts.len());
    }

    #[test]
    fn first_cursor_and_cycle() {
        let g = grid(3);
        assert_eq!(step(&g, None, 1, 0), Some(0));
        assert_eq!(step(&g, None, -1, 0), Some(2));
        assert_eq!(step(&[], None, 1, 0), None);
        // cursorul pe o poziție în afara țintelor (piesa aleasă): cea mai apropiată în direcție
        assert_eq!(step(&g, Some(Pos2::new(-10.0, 0.0)), 1, 0), Some(0));
        assert_eq!(cycle(3, None, true), Some(0));
        assert_eq!(cycle(3, None, false), Some(2));
        assert_eq!(cycle(3, Some(2), true), Some(0));
        assert_eq!(cycle(3, Some(0), false), Some(2));
        assert_eq!(cycle(0, Some(0), true), None);
        assert_eq!(cycle(3, Some(99), true), Some(0));
    }
}
