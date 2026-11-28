//! Marcatorii din textul `render()` (în română) după care `board.rs` și `session.rs`
//! decupează tablele grafice și liniile de subsol. Un singur loc: dacă `render()` din
//! `polytabletop-games` se schimbă, testul `render_markers_present` pică și arată
//! exact ce marcator a dispărut. (Randarea nu e localizată: ține de limba sursă.)

/// Mancala și rudele: rândul „Jucător 2” (sus), apoi cel al lui „Jucător 1” (jos).
pub const PITS_P2: &str = "Jucător 2";
pub const PITS_P1: &str = "Jucător 1";
/// Shogi: începutul liniilor cu mâinile și cuvântul dinaintea pieselor din mână.
pub const SHOGI_GOTE: &str = "gote";
pub const SHOGI_SENTE: &str = "sente";
pub const SHOGI_HAND: &str = "mână:";
/// Table: linia barei/ieșirilor și zarurile rămase.
pub const BACKGAMMON_BAR: &str = "Bară";
pub const BACKGAMMON_DICE_LEFT: &str = "Rămase";
/// Puncte: linia cu scorul căsuțelor.
pub const PUNCTE_BOXES: &str = "Căsuțe";
/// Ludo/Pachisi: liniile jucătorilor („… (X) … bază N … [..] … terminate/acasă N”),
/// liniile de pistă / legendă (excluse din subsol) și zarul.
pub const RACE_BASE: &str = "bază";
pub const RACE_DONE: [&str; 2] = ["terminate", "acasă"];
pub const RACE_TRACK: &str = "Pista";
pub const RACE_LEGEND: &str = "X/O =";
pub const RACE_DICE: [&str; 2] = ["Zar:", "a aruncat"];
/// Coridor: linia cu zidurile rămase.
pub const CORRIDOR_WALLS: &str = "Ziduri";

