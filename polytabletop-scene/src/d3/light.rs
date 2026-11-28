//! Iluminare: o lumină direcțională + ambient, umbrire pe față, highlight speculativ.
use super::mesh::{v3, V3};

#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// direcția spre lumină (unitară)
    pub dir: V3,
    pub ambient: f32,
    pub diffuse: f32,
    pub spec: f32,
}

impl Light {
    pub fn new(dark: bool) -> Light {
        let dir = v3(-0.45, -0.55, 0.9).norm();
        if dark {
            Light {
                dir,
                ambient: 0.42,
                diffuse: 0.5,
                spec: 0.35,
            }
        } else {
            Light {
                dir,
                ambient: 0.5,
                diffuse: 0.6,
                spec: 0.6,
            }
        }
    }
    /// Factor de luminozitate al unei fețe (fața de sus ≈ 1.0).
    pub fn shade(&self, n: V3) -> f32 {
        self.ambient + self.diffuse * n.dot(self.dir).max(0.0)
    }
    /// Intensitatea highlight-ului (Blinn–Phong) pentru normala `n` văzută din `to_eye`.
    pub fn specular(&self, n: V3, to_eye: V3) -> f32 {
        let h = self.dir.add(to_eye.norm()).norm();
        n.dot(h).max(0.0).powf(24.0) * self.spec
    }
}

/// Înmulțește RGB cu `k` (k>1 luminează spre alb).
pub fn tone(c: [u8; 4], k: f32) -> [u8; 4] {
    let f = |v: u8| {
        let x = v as f32;
        let y = if k <= 1.0 {
            x * k
        } else {
            x + (255.0 - x) * (k - 1.0).min(1.0)
        };
        y.clamp(0.0, 255.0) as u8
    };
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}

pub fn mix(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).clamp(0.0, 255.0) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2]), m(a[3], b[3])]
}

pub fn lum(c: [u8; 4]) -> f32 {
    c[0] as f32 * 0.3 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11
}
