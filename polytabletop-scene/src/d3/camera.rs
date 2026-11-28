//! Camera orbitală liberă (yaw 360°, pitch -90°..+90° inclusiv sub masă) și proiecția perspectivă.
use super::mesh::{v3, V3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MIN_DIST: f32 = 0.06;
pub const MAX_DIST: f32 = 12.0;

/// Camera orbitează în jurul centrului mesei. `dist` este un multiplicator al distanței
/// la care masa încape în viewport (1.0 = încape). `pitch > 0` = deasupra mesei,
/// `pitch < 0` = sub masă. Orientarea se calculează analitic (fără roll, fără blocaj gimbal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub fov: f32,
    pub pan: (f32, f32),
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            yaw: 0.0,
            pitch: 0.95,
            dist: 1.0,
            fov: 0.7,
            pan: (0.0, 0.0),
        }
    }
}

fn wrap(a: f32) -> f32 {
    let t = a.rem_euclid(TAU);
    if t > std::f32::consts::PI {
        t - TAU
    } else {
        t
    }
}

fn lerp_ang(a: f32, b: f32, t: f32) -> f32 {
    a + wrap(b - a) * t
}

impl Camera {
    /// Vedere de sus, cu partea de sus a tablei în sus pe ecran (ca în 2D).
    pub fn top_down() -> Camera {
        Camera {
            pitch: FRAC_PI_2,
            ..Camera::default()
        }
    }
    /// Vedere de dedesubt (privind masa din jos).
    pub fn bottom_up() -> Camera {
        Camera {
            pitch: -FRAC_PI_2,
            ..Camera::default()
        }
    }
    /// Revenire la vederea implicită (dublu-click).
    pub fn reset(&mut self) {
        *self = Camera::default();
    }
    /// Orbitare liberă: `dx` → yaw, `dy` → pitch (în pixeli; 0.008 rad/px).
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw = wrap(self.yaw - dx * 0.008);
        self.pitch = (self.pitch + dy * 0.008).clamp(-FRAC_PI_2, FRAC_PI_2);
    }
    /// Zoom multiplicativ (`f < 1` apropie, `f > 1` depărtează).
    pub fn zoom(&mut self, f: f32) {
        if f.is_finite() && f > 0.0 {
            self.dist = (self.dist * f).clamp(MIN_DIST, MAX_DIST);
        }
    }
    /// Pan în unități de masă.
    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        self.pan.0 += dx;
        self.pan.1 += dy;
    }
    /// Pan din mișcare de pixeli pe ecran (drag cu click dreapta / două degete).
    pub fn pan_px(&mut self, dx: f32, dy: f32, table: (f32, f32), vp: (f32, f32)) {
        let fit = fit_dist(self.fov, table, vp) * self.dist;
        let per_px = 2.0 * fit * (self.fov * 0.5).tan() / vp.1.max(1.0);
        let (sy, cy) = self.yaw.sin_cos();
        let (right, fwd) = ((cy, -sy), (-sy, -cy));
        let k = per_px / self.pitch.abs().sin().max(0.35);
        self.pan.0 -= right.0 * dx * per_px - fwd.0 * dy * k;
        self.pan.1 -= right.1 * dx * per_px - fwd.1 * dy * k;
        let lim = table.0.max(table.1) * 1.5;
        self.pan.0 = self.pan.0.clamp(-lim, lim);
        self.pan.1 = self.pan.1.clamp(-lim, lim);
    }
    /// Interpolare (yaw pe drumul cel mai scurt).
    pub fn lerp(&self, o: &Camera, t: f32) -> Camera {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Camera {
            yaw: wrap(lerp_ang(self.yaw, o.yaw, t)),
            pitch: l(self.pitch, o.pitch),
            dist: (self.dist.max(1e-3).ln() * (1.0 - t) + o.dist.max(1e-3).ln() * t).exp(),
            fov: l(self.fov, o.fov),
            pan: (l(self.pan.0, o.pan.0), l(self.pan.1, o.pan.1)),
        }
    }
    /// Valori finite și în limite (le repară pe cele nevalide).
    pub fn sanitized(&self) -> Camera {
        let d = Camera::default();
        let f = |v: f32, dv: f32| if v.is_finite() { v } else { dv };
        Camera {
            yaw: wrap(f(self.yaw, d.yaw)),
            pitch: f(self.pitch, d.pitch).clamp(-FRAC_PI_2, FRAC_PI_2),
            dist: f(self.dist, 1.0).clamp(MIN_DIST, MAX_DIST),
            fov: f(self.fov, d.fov).clamp(0.2, 1.8),
            pan: (f(self.pan.0, 0.0), f(self.pan.1, 0.0)),
        }
    }
    /// Pregătește proiecția pentru o masă `table = (w, h)` și un viewport.
    pub fn proj(&self, table: (f32, f32), vp: (f32, f32)) -> Proj {
        let c = self.sanitized();
        let vp = (vp.0.max(1.0), vp.1.max(1.0));
        let d = fit_dist(c.fov, table, vp) * c.dist * 1.12;
        let t = v3(table.0 * 0.5 + c.pan.0, table.1 * 0.5 + c.pan.1, 0.0);
        let (sy, cy) = c.yaw.sin_cos();
        let (sp, cp) = c.pitch.sin_cos();
        let eye = t.add(v3(sy * cp, cy * cp, sp).mul(d));
        let f = t.sub(eye).norm();
        let r = v3(cy, -sy, 0.0);
        let u = f.cross(r).norm();
        Proj {
            eye,
            r,
            u,
            f,
            focal: (vp.1 * 0.5) / (c.fov * 0.5).tan(),
            cx: vp.0 * 0.5,
            cy: vp.1 * 0.5,
            near: (d * 0.02).max(0.5),
        }
    }
}

fn fit_dist(fov: f32, table: (f32, f32), vp: (f32, f32)) -> f32 {
    let aspect = vp.0 / vp.1.max(1.0);
    let half = (table.1 * 0.5)
        .max(table.0 * 0.5 / aspect.max(0.05))
        .max(1.0);
    half / (fov.clamp(0.2, 1.8) * 0.5).tan()
}

/// Proiecție perspectivă pregătită.
#[derive(Clone, Copy, Debug)]
pub struct Proj {
    pub eye: V3,
    pub r: V3,
    pub u: V3,
    pub f: V3,
    pub focal: f32,
    pub cx: f32,
    pub cy: f32,
    pub near: f32,
}

impl Proj {
    /// `[sx, sy, adâncime]` sau `None` dacă punctul e în spatele planului apropiat.
    pub fn project(&self, p: V3) -> Option<[f32; 3]> {
        let v = p.sub(self.eye);
        let zc = v.dot(self.f);
        if zc < self.near {
            return None;
        }
        let k = self.focal / zc;
        Some([self.cx + v.dot(self.r) * k, self.cy - v.dot(self.u) * k, zc])
    }
    /// Proiectează un poligon 3D tăindu-l la planul apropiat (Sutherland–Hodgman).
    pub fn project_poly(&self, pts: &[V3]) -> Vec<[f32; 2]> {
        let cam: Vec<[f32; 3]> = pts
            .iter()
            .map(|p| {
                let v = p.sub(self.eye);
                [v.dot(self.r), v.dot(self.u), v.dot(self.f)]
            })
            .collect();
        let mut out: Vec<[f32; 3]> = Vec::with_capacity(cam.len() + 2);
        for i in 0..cam.len() {
            let a = cam[i];
            let b = cam[(i + 1) % cam.len()];
            let (ia, ib) = (a[2] >= self.near, b[2] >= self.near);
            if ia {
                out.push(a);
            }
            if ia != ib {
                let t = (self.near - a[2]) / (b[2] - a[2]);
                out.push([
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    self.near,
                ]);
            }
        }
        out.iter()
            .map(|c| {
                let k = self.focal / c[2];
                [self.cx + c[0] * k, self.cy - c[1] * k]
            })
            .collect()
    }
    /// Raza prin pixelul `(x, y)`: `(origine, direcție)`.
    pub fn ray(&self, x: f32, y: f32) -> (V3, V3) {
        let dx = (x - self.cx) / self.focal;
        let dy = -(y - self.cy) / self.focal;
        (
            self.eye,
            self.f.add(self.r.mul(dx)).add(self.u.mul(dy)).norm(),
        )
    }
    /// Intersecția razei cu planul `z = h` (doar în fața camerei).
    pub fn ray_plane(&self, x: f32, y: f32, h: f32) -> Option<(f32, f32)> {
        let (o, d) = self.ray(x, y);
        if d.z.abs() < 1e-6 {
            return None;
        }
        let t = (h - o.z) / d.z;
        if t <= 0.0 || !t.is_finite() {
            return None;
        }
        let p = o.add(d.mul(t));
        (p.x.is_finite() && p.y.is_finite()).then_some((p.x, p.y))
    }
    /// Ochiul e sub planul mesei?
    pub fn below_table(&self) -> bool {
        self.eye.z < 0.5
    }
}
