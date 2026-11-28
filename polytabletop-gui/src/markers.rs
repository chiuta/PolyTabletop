pub use polytabletop_scene::markers::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{kind_of, Kind};
    use polytabletop_core::rng::Rng;
    use polytabletop_games::playable;

    fn lines_of(r: &str) -> Vec<&str> {
        r.lines().map(str::trim_start).collect()
    }

    /// Marcatorii cerând prezență în randarea inițială (obligatorii) și, pe parcursul
    /// unei partide aleatoare, cei care apar doar în anumite stări (opționali).
    fn check_kind(kind: Kind, r: &str, seen_opt: &mut Vec<&'static str>) {
        let ls = lines_of(r);
        let starts = |m: &str| ls.iter().any(|l| l.starts_with(m));
        let has = |m: &str| r.contains(m);
        match kind {
            Kind::Pits => {
                assert!(starts(PITS_P2) && starts(PITS_P1), "pits:\n{r}");
            }
            Kind::Shogi => {
                assert!(
                    r.lines().any(|l| l.starts_with(SHOGI_GOTE))
                        && r.lines().any(|l| l.starts_with(SHOGI_SENTE)),
                    "shogi:\n{r}"
                );
                if has(SHOGI_HAND) {
                    seen_opt.push("shogi-hand");
                }
            }
            Kind::Backgammon => {
                assert!(r.lines().any(|l| l.starts_with(BACKGAMMON_BAR)), "{r}");
                if has(BACKGAMMON_DICE_LEFT) {
                    seen_opt.push("bg-dice");
                }
            }
            Kind::Puncte => {
                assert!(r.lines().any(|l| l.starts_with(PUNCTE_BOXES)), "{r}");
            }
            Kind::Ludo | Kind::Pachisi => {
                assert!(
                    r.lines()
                        .any(|l| l.contains(RACE_BASE) && l.contains("(X)")),
                    "{r}"
                );
                assert!(
                    r.lines()
                        .any(|l| l.contains(RACE_BASE) && l.contains("(O)")),
                    "{r}"
                );
                assert!(starts(RACE_TRACK), "{r}");
                if kind == Kind::Pachisi {
                    assert!(starts(RACE_LEGEND), "{r}");
                }
                if RACE_DONE.iter().any(|m| has(m)) {
                    seen_opt.push("race-done");
                }
                if RACE_DICE.iter().any(|m| has(m)) {
                    seen_opt.push("race-dice");
                }
            }
            Kind::Coridor => {
                assert!(r.lines().any(|l| l.starts_with(CORRIDOR_WALLS)), "{r}");
            }
            _ => {}
        }
    }

    /// Toate cele 36 de jocuri cu tablă grafică: randarea (inițială + o partidă scurtă
    /// aleatoare) conține marcatorii pe care îi folosesc parserele.
    #[test]
    fn render_markers_present() {
        let mut graphic = 0;
        let mut opt: Vec<&'static str> = Vec::new();
        for p in playable() {
            let Some(kind) = kind_of(p.id) else { continue };
            graphic += 1;
            let mut g = (p.make)();
            // alias-uri adăugate de motorul de scene: le desenează scena, nu tabla grafică veche
            if [
                "crazyhouse",
                "sah960",
                "shatranj",
                "chaturanga",
                "sittuyin",
                "shashki",
                "damas",
                "dame10",
                "salta",
                "dama",
                "coloane",
                "pente",
                "renju",
                "tictactoe",
                "oware",
                "kalah",
                "mangala",
                "fia",
                "petitschevaux",
                "alquerque",
                "coganh",
            ]
            .contains(&p.id)
            {
                graphic -= 1;
                continue;
            }
            let mut rng = Rng::new(7);
            let mut n = 0;
            while g.outcome().is_none() && n < 120 {
                let r = g.render();
                check_kind(kind, &r, &mut opt);
                assert!(
                    crate::board::parse(kind, &r).is_some(),
                    "{}: parsare eșuată la ply {n}\n{r}",
                    p.id
                );
                let legal = g.legal_moves();
                let m = legal[rng.below(legal.len())].clone();
                g.play(&m).unwrap();
                n += 1;
            }
        }
        assert_eq!(graphic, 36, "numărul de jocuri cu tablă grafică");
        for want in ["shogi-hand", "bg-dice", "race-dice"] {
            assert!(
                opt.contains(&want),
                "marcator opțional niciodată văzut: {want}"
            );
        }
    }
}
