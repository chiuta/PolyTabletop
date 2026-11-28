//! Paletele „skin” (identitate vizuală per familie), derivate din temă (luminos/întunecat).
use crate::scene::{Color, Theme};

/// Paleta efectivă a unei scene.
#[derive(Clone, Debug)]
pub struct Pal {
    pub bg_top: Color,
    pub bg_bot: Color,
    /// pătrat deschis / întunecat al tablei
    pub sq_a: Color,
    pub sq_b: Color,
    pub frame: Color,
    pub panel: Color,
    pub panel_edge: Color,
    pub accent: Color,
    pub ink: Color,
    pub dim: Color,
    pub grid_line: Color,
    pub p1: Color,
    pub p2: Color,
}

/// Toate numele de skin acceptate.
pub const SKINS: &[&str] = &[
    "wood",
    "marble",
    "kaya",
    "felt",
    "parchment",
    "slate",
    "ember",
    "ocean",
    "forest",
    "candy",
    "paper",
    "neon",
    "generic",
];

struct Base {
    bg_top: u32,
    bg_bot: u32,
    a: u32,
    b: u32,
    frame: u32,
    accent: u32,
}

fn base(skin: &str) -> Base {
    let h = |bt, bb, a, b, f, ac| Base {
        bg_top: bt,
        bg_bot: bb,
        a,
        b,
        frame: f,
        accent: ac,
    };
    match skin {
        "wood" => h(0xf1e6cf, 0xe4d2ae, 0xe9cf9b, 0xb98649, 0x6b4421, 0xb3261e),
        "marble" => h(0xeef0f0, 0xd9dfe0, 0xeeeae0, 0x7f9aa0, 0x3f5459, 0x1f6f5c),
        "kaya" => h(0xf0e3c2, 0xe0c88c, 0xe3b860, 0xe3b860, 0x7a5217, 0x2a2118),
        "felt" => h(0x2f6b4f, 0x1f4a37, 0x2f6b4f, 0x2a6247, 0x4a2e14, 0xe0b24a),
        "parchment" => h(0xf3e9d0, 0xe6d3a8, 0xf6edd6, 0xe9d9b4, 0x8a6d3b, 0x8b2e1d),
        "slate" => h(0xe6e9ee, 0xcfd5de, 0xdfe4ec, 0x9aa7ba, 0x3b4a5a, 0x2d5f9e),
        "ember" => h(0xf6e3d3, 0xeabf9d, 0xf2cfae, 0xc9704a, 0x6e2a14, 0xb3261e),
        "ocean" => h(0xe0f0f2, 0xb9dbe2, 0xcfe8ee, 0x5f9fb4, 0x1d4a5c, 0x1b7a8f),
        "forest" => h(0xe3efd8, 0xc2d9ad, 0xd5e6c0, 0x7da05a, 0x2e4a1f, 0x2e7d4f),
        "candy" => h(0xfde6ef, 0xf8cadc, 0xfff0f5, 0xf3a6c3, 0x9c3566, 0xd0457a),
        "paper" => h(0xf7f2e6, 0xece3cd, 0xf9f5ea, 0xe7dcc2, 0x9a8c6c, 0x3b5f9e),
        "neon" => h(0xe9e4f7, 0xcfc6ee, 0xe3ddf6, 0x9d8fd6, 0x3a2f6e, 0x7a3fc4),
        _ => h(0xf3ecde, 0xe6dac0, 0xf0e4c8, 0xcdbf9f, 0x7a6b52, 0xb3261e),
    }
}

pub fn pal(skin: &str, th: &Theme) -> Pal {
    let b = base(skin);
    let c = Color::hex;
    if !th.dark {
        let felt = skin == "felt";
        return Pal {
            bg_top: c(b.bg_top),
            bg_bot: c(b.bg_bot),
            sq_a: c(b.a),
            sq_b: c(b.b),
            frame: c(b.frame),
            panel: if felt { c(0x2a5e45) } else { c(0xfffaf0) },
            panel_edge: if felt {
                c(0x173a2a)
            } else {
                c(b.frame).lighten(0.55)
            },
            accent: c(b.accent),
            ink: if felt { c(0xf5ecd9) } else { th.ink },
            dim: if felt { c(0xc3d8c9) } else { th.dim },
            grid_line: c(b.frame).a(200),
            p1: th.p1,
            p2: th.p2,
        };
    }
    // întunecat: fundaluri adânci, tablă ușor mai întunecată, accent mai luminos
    let d = |x: u32, t: f32| c(x).darken(t);
    let ac = c(b.accent).lighten(0.28);
    Pal {
        bg_top: d(b.bg_top, 0.86),
        bg_bot: d(b.bg_bot, 0.9),
        sq_a: d(b.a, 0.32),
        sq_b: d(b.b, 0.45),
        frame: d(b.frame, 0.15).lighten(0.1),
        panel: d(b.bg_top, 0.8).lighten(0.04),
        panel_edge: d(b.frame, 0.2).lighten(0.15),
        accent: ac,
        ink: th.ink,
        dim: th.dim,
        grid_line: c(b.frame).lighten(0.35).a(200),
        p1: th.p1,
        p2: th.p2,
    }
}
