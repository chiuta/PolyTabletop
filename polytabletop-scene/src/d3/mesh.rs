#![allow(clippy::should_implement_trait)]
//! Geometrie 3D minimală: vectori, fețe, prisme, învelitoare convexă, elipsa unui cerc proiectat.
use super::camera::Proj;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l > 1e-9 {
            self.mul(1.0 / l)
        } else {
            v3(0.0, 0.0, 1.0)
        }
    }
}

/// Față plană convexă cu normala spre exterior.
#[derive(Clone, Debug)]
pub struct Face {
    pub pts: Vec<V3>,
    pub n: V3,
}

impl Face {
    pub fn centre(&self) -> V3 {
        let mut c = V3::default();
        for p in &self.pts {
            c = c.add(*p);
        }
        c.mul(1.0 / self.pts.len().max(1) as f32)
    }
}

/// Aria cu semn (pozitivă = sens trigonometric în coordonate matematice).
pub fn area2(p: &[[f32; 2]]) -> f32 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let q = p[(i + 1) % p.len()];
        a += p[i][0] * q[1] - q[0] * p[i][1];
    }
    a * 0.5
}

/// Prismă dreaptă peste amprenta `foot` între `z0` și `z1`: fețele laterale + fața de sus.
/// Fața de jos se omite (nu se vede niciodată de deasupra mesei).
/// Întoarce `(laterale, sus)`.
pub fn prism(foot: &[[f32; 2]], z0: f32, z1: f32) -> (Vec<Face>, Face) {
    let ccw = area2(foot) > 0.0;
    let n = foot.len();
    let mut sides = Vec::with_capacity(n);
    for i in 0..n {
        let a = foot[i];
        let b = foot[(i + 1) % n];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-6 {
            continue;
        }
        // normala în planul xy: pentru amprentă ccw (în coordonate matematice) exteriorul e la dreapta muchiei
        let (nx, ny) = if ccw {
            (dy / l, -dx / l)
        } else {
            (-dy / l, dx / l)
        };
        sides.push(Face {
            pts: vec![
                v3(a[0], a[1], z0),
                v3(b[0], b[1], z0),
                v3(b[0], b[1], z1),
                v3(a[0], a[1], z1),
            ],
            n: v3(nx, ny, 0.0),
        });
    }
    let top = Face {
        pts: foot.iter().map(|p| v3(p[0], p[1], z1)).collect(),
        n: v3(0.0, 0.0, 1.0),
    };
    (sides, top)
}

pub fn rect_pts(x: f32, y: f32, w: f32, h: f32) -> Vec<[f32; 2]> {
    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
}

/// Dreptunghi cu colțuri rotunjite (raza `r`, `n` segmente pe colț).
pub fn rrect_pts(x: f32, y: f32, w: f32, h: f32, r: f32, n: usize) -> Vec<[f32; 2]> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 0.5 || n == 0 {
        return rect_pts(x, y, w, h);
    }
    let mut v = Vec::with_capacity(4 * (n + 1));
    let cs = [
        (x + w - r, y + r, -90.0f32),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, 90.0),
        (x + r, y + r, 180.0),
    ];
    for (cx, cy, a0) in cs {
        for i in 0..=n {
            let a = (a0 + 90.0 * i as f32 / n as f32).to_radians();
            v.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    v
}

pub fn circle_pts(cx: f32, cy: f32, r: f32, n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}

/// Învelitoarea convexă (lanț monoton), sens trigonometric.
pub fn hull(mut p: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    p.retain(|q| q[0].is_finite() && q[1].is_finite());
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cr = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut h: Vec<[f32; 2]> = Vec::with_capacity(p.len() * 2);
    for &q in &p {
        while h.len() >= 2 && cr(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
            h.pop();
        }
        h.push(q);
    }
    let lo = h.len() + 1;
    for &q in p.iter().rev().skip(1) {
        while h.len() >= lo && cr(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
            h.pop();
        }
        h.push(q);
    }
    h.pop();
    h
}

/// Elipsa pe ecran a unui cerc orizontal (centru `cx,cy`, înălțime `z`, rază `r`).
/// Întoarce `(sx, sy, rx, ry, rot)` cu `rx >= ry`.
pub fn circle_ellipse(
    pr: &Proj,
    cx: f32,
    cy: f32,
    z: f32,
    r: f32,
) -> Option<(f32, f32, f32, f32, f32)> {
    let l = pr.project(v3(cx - r, cy, z))?;
    let rr = pr.project(v3(cx + r, cy, z))?;
    let u = pr.project(v3(cx, cy - r, z))?;
    let d = pr.project(v3(cx, cy + r, z))?;
    let (ax, ay) = ((rr[0] - l[0]) * 0.5, (rr[1] - l[1]) * 0.5);
    let (bx, by) = ((d[0] - u[0]) * 0.5, (d[1] - u[1]) * 0.5);
    let sx = (l[0] + rr[0] + u[0] + d[0]) * 0.25;
    let sy = (l[1] + rr[1] + u[1] + d[1]) * 0.25;
    let a = ax * ax + bx * bx;
    let c = ay * ay + by * by;
    let b = ax * ay + bx * by;
    let m = (a + c) * 0.5;
    let q = (((a - c) * 0.5).powi(2) + b * b).sqrt();
    let rx = (m + q).max(0.0).sqrt();
    let ry = (m - q).max(0.0).sqrt();
    let rot = 0.5 * (2.0 * b).atan2(a - c);
    if !(sx.is_finite() && sy.is_finite() && rx.is_finite() && ry.is_finite() && rot.is_finite()) {
        return None;
    }
    Some((sx, sy, rx, ry.max(0.05), rot))
}

/// Puncte pe elipsă (pentru învelitoarea corpului unui cilindru).
pub fn ellipse_pts(e: (f32, f32, f32, f32, f32), n: usize) -> Vec<[f32; 2]> {
    let (cx, cy, rx, ry, rot) = e;
    let (s, c) = rot.sin_cos();
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            let (px, py) = (rx * a.cos(), ry * a.sin());
            [cx + px * c - py * s, cy + px * s + py * c]
        })
        .collect()
}

/// Rotație în jurul axei x printr-un pivot (pentru înclinarea cărților).
pub fn rot_x(p: V3, pivot: V3, ang: f32) -> V3 {
    let (s, c) = ang.sin_cos();
    let d = p.sub(pivot);
    v3(
        pivot.x + d.x,
        pivot.y + d.y * c - d.z * s,
        pivot.z + d.y * s + d.z * c,
    )
}
pub fn rot_x_dir(d: V3, ang: f32) -> V3 {
    let (s, c) = ang.sin_cos();
    v3(d.x, d.y * c - d.z * s, d.y * s + d.z * c)
}
