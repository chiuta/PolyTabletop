//! Teme accesibile pentru scenă: paletă sigură pentru daltonism (Okabe–Ito) și contrast înalt.

use crate::scene::{Color, Theme};

/// Paleta pieselor / marcajelor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CbPalette {
    /// culorile implicite
    #[default]
    Default,
    /// roșu-verde (deuteranopie / protanopie): albastru + portocaliu
    RedGreen,
    /// albastru-galben (tritanopie): roșu + turcoaz
    BlueYellow,
    /// monocrom: doar luminozitate (se bazează pe modele / hașuri)
    Mono,
}

impl CbPalette {
    pub const ALL: [CbPalette; 4] = [
        CbPalette::Default,
        CbPalette::RedGreen,
        CbPalette::BlueYellow,
        CbPalette::Mono,
    ];
    pub fn code(self) -> &'static str {
        match self {
            CbPalette::Default => "default",
            CbPalette::RedGreen => "rg",
            CbPalette::BlueYellow => "by",
            CbPalette::Mono => "mono",
        }
    }
    pub fn parse(s: &str) -> Option<CbPalette> {
        CbPalette::ALL.into_iter().find(|p| p.code() == s.trim())
    }
}

impl Theme {
    /// Aplică paleta sigură pentru daltonism și/sau contrastul înalt peste tema de bază.
    pub fn accessible(mut self, pal: CbPalette, contrast: bool) -> Theme {
        let h = Color::hex;
        match pal {
            CbPalette::Default => {}
            CbPalette::RedGreen => {
                self.p1 = h(0xf0e442);
                self.p2 = h(0x0072b2);
                self.hint = h(0x56b4e9);
                self.last = h(0xe69f00);
                self.accent = h(0xd55e00);
                self.accent2 = h(0x0072b2);
                self.good = h(0x0072b2);
                self.bad = h(0xd55e00);
            }
            CbPalette::BlueYellow => {
                self.p1 = h(0xffe0e8);
                self.p2 = h(0x00796b);
                self.hint = h(0x00bcd4);
                self.last = h(0xd81b60);
                self.accent = h(0xd81b60);
                self.accent2 = h(0x00796b);
                self.good = h(0x00796b);
                self.bad = h(0xd81b60);
            }
            CbPalette::Mono => {
                self.p1 = h(0xffffff);
                self.p2 = h(0x000000);
                self.hint = h(0x888888);
                self.last = h(0x444444);
                self.accent = h(0x333333);
                self.accent2 = h(0x777777);
                self.good = h(0x555555);
                self.bad = h(0x222222);
            }
        }
        if contrast {
            if self.dark {
                self.bg = h(0x000000);
                self.panel = h(0x000000);
                self.panel2 = h(0x0a0a0a);
                self.ink = h(0xffffff);
                self.dim = h(0xe0e0e0);
                self.line = h(0xffffff);
                self.gold = h(0xffe14d);
                if pal == CbPalette::Default {
                    self.hint = h(0x00ff7f);
                    self.last = h(0xffd400);
                    self.p1 = h(0xffffff);
                    self.p2 = h(0x000000);
                }
            } else {
                self.bg = h(0xffffff);
                self.panel = h(0xffffff);
                self.panel2 = h(0xf0f0f0);
                self.ink = h(0x000000);
                self.dim = h(0x1a1a1a);
                self.line = h(0x000000);
                self.gold = h(0x8a5a00);
                if pal == CbPalette::Default {
                    self.hint = h(0x005c2e);
                    self.last = h(0x8a5a00);
                    self.p1 = h(0xffffff);
                    self.p2 = h(0x000000);
                }
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: Color) -> f32 {
        let f = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
    }

    fn ratio(a: Color, b: Color) -> f32 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn high_contrast_ink_on_background_is_aaa() {
        for dark in [true, false] {
            let t = if dark { Theme::dark() } else { Theme::light() };
            let a = t.accessible(CbPalette::Default, true);
            assert!(ratio(a.ink, a.bg) >= 7.0);
            assert!(ratio(a.p1, a.p2) >= 7.0);
        }
    }

    #[test]
    fn palettes_keep_the_two_players_apart() {
        for pal in CbPalette::ALL {
            for dark in [true, false] {
                let t = if dark { Theme::dark() } else { Theme::light() };
                let a = t.accessible(pal, false);
                assert!(ratio(a.p1, a.p2) >= 3.0, "{pal:?} dark={dark}");
            }
        }
    }

    #[test]
    fn codes_round_trip() {
        for p in CbPalette::ALL {
            assert_eq!(CbPalette::parse(p.code()), Some(p));
        }
        assert_eq!(CbPalette::parse("x"), None);
    }
}
