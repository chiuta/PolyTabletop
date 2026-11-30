//! Camera orbitală liberă (yaw 360°, pitch -90°..+90° inclusiv sub masă) și proiecția perspectivă.
use super::mesh::{v3, V3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MIN_DIST: f32 = 0.06;
pub const MAX_DIST: f32 = 12.0;
/// Deplasarea maximă (px) luată în calcul dintr-un singur eveniment de orbitare: un salt uriaș
/// de pointer (lag, tab în fundal, NaN) nu mai poate arunca camera într-o singură mișcare.
pub const MAX_ORBIT_STEP: f32 = 90.0;
/// Sub această înălțime unghiulară (rad) masa acționează ca opritor: un singur eveniment nu poate trece
/// camera de deasupra mesei la dedesubt; se poate coborî sub masă doar prin drag repetat, intenționat.
pub const HORIZON: f32 = 0.03;
/// Limita absolută a pan-ului (unități de masă).
const PAN_LIM: f32 = 1.0e5;

/// Zoom implicit (1 = masa umple cadrul, calculat pe proiecția reală).
pub const DEFAULT_DIST: f32 = 1.0;

/// Înclinarea implicită „de bază” (rad); vederea de pornire reală se alege per joc și viewport cu [`home_pitch`].
pub const DEFAULT_PITCH: f32 = 0.95;
/// Limitele înclinării de pornire: destul de joasă ca să rămână 3D (≈46°), destul de înaltă ca o planșă înaltă să
/// folosească tot ecranul (≈69°).
pub const HOME_PITCH_MIN: f32 = 0.8;
pub const HOME_PITCH_MAX: f32 = 1.2;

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
            dist: DEFAULT_DIST,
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
    /// Vedere de sus încadrată pentru `table` și `vp` (de sus masa e mai înaltă pe ecran decât din vederea de pornire,
    /// deci `dist` se ajustează ca să încapă tot).
    pub fn top_down_for(table: (f32, f32), vp: (f32, f32)) -> Camera {
        let fov = Camera::default().fov;
        let table = (table.0.max(1.0), table.1.max(1.0));
        let vp = (vp.0.max(1.0), vp.1.max(1.0));
        let home = fit_dist(fov, table, vp);
        let top = fit_dist_at(fov, FRAC_PI_2, table, vp);
        Camera {
            dist: (top / home).clamp(MIN_DIST, MAX_DIST),
            ..Camera::top_down()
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
    /// Vederea de pornire „încadrată” pentru o masă `table` și un viewport: înclinare aleasă după raportul de
    /// aspect (portret → mai de sus, peisaj → mai lateral), `dist = 1` (masa încape întreagă, cu margine), fără pan.
    /// `dist` e relativ la distanța de încadrare, deci rămâne corect la orice redimensionare.
    pub fn home(table: (f32, f32), vp: (f32, f32)) -> Camera {
        let fov = Camera::default().fov;
        let table = (table.0.max(1.0), table.1.max(1.0));
        let vp = (vp.0.max(1.0), vp.1.max(1.0));
        let pitch = home_pitch_for(fov, table, vp);
        let (_, delta) = fit_at(fov, pitch, table, vp);
        Camera {
            pitch,
            pan: (0.0, delta),
            ..Camera::default()
        }
    }
    /// Orbitare liberă: `dx` → yaw, `dy` → pitch (în pixeli; 0.008 rad/px).
    ///
    /// Robust: valorile nefinite se ignoră, deplasarea unui eveniment e plafonată la
    /// [`MAX_ORBIT_STEP`] px, iar trecerea de la deasupra la dedesubtul mesei nu se face într-un
    /// singur eveniment (camera se oprește la [`HORIZON`]).
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        let d = Camera::default();
        if !self.yaw.is_finite() {
            self.yaw = d.yaw;
        }
        if !self.pitch.is_finite() {
            self.pitch = d.pitch;
        }
        let cl = |v: f32| {
            if v.is_nan() {
                0.0
            } else {
                v.clamp(-MAX_ORBIT_STEP, MAX_ORBIT_STEP)
            }
        };
        let (dx, dy) = (cl(dx), cl(dy));
        self.yaw = wrap(self.yaw - dx * 0.008);
        let old = self.pitch.clamp(-FRAC_PI_2, FRAC_PI_2);
        let mut p = old + dy * 0.008;
        if old > HORIZON && p < HORIZON {
            p = HORIZON;
        }
        self.pitch = p.clamp(-FRAC_PI_2, FRAC_PI_2);
    }
    /// Zoom multiplicativ (`f < 1` apropie, `f > 1` depărtează).
    pub fn zoom(&mut self, f: f32) {
        if f.is_finite() && f > 0.0 {
            let d = if self.dist.is_finite() {
                self.dist
            } else {
                1.0
            };
            self.dist = (d * f.clamp(0.01, 100.0)).clamp(MIN_DIST, MAX_DIST);
        }
    }
    /// Pan în unități de masă.
    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        if dx.is_finite() && dy.is_finite() {
            self.pan.0 = (self.pan.0 + dx).clamp(-PAN_LIM, PAN_LIM);
            self.pan.1 = (self.pan.1 + dy).clamp(-PAN_LIM, PAN_LIM);
        }
    }
    /// Pan din mișcare de pixeli pe ecran (drag cu click dreapta / două degete).
    pub fn pan_px(&mut self, dx: f32, dy: f32, table: (f32, f32), vp: (f32, f32)) {
        let ok = |v: f32| v.is_finite();
        if !(ok(dx) && ok(dy) && ok(table.0) && ok(table.1) && ok(vp.0) && ok(vp.1)) {
            return;
        }
        let (dx, dy) = (dx.clamp(-1.0e4, 1.0e4), dy.clamp(-1.0e4, 1.0e4));
        let c = self.sanitized();
        self.pan = c.pan;
        let fit = fit_dist(c.fov, table, vp) * c.dist;
        let per_px = 2.0 * fit * (c.fov * 0.5).tan() / vp.1.max(1.0);
        let (sy, cy) = c.yaw.sin_cos();
        let (right, fwd) = ((cy, -sy), (-sy, -cy));
        let k = per_px / c.pitch.abs().sin().max(0.35);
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
            dist: f(self.dist, d.dist).clamp(MIN_DIST, MAX_DIST),
            fov: f(self.fov, d.fov).clamp(0.2, 1.8),
            pan: (
                f(self.pan.0, 0.0).clamp(-PAN_LIM, PAN_LIM),
                f(self.pan.1, 0.0).clamp(-PAN_LIM, PAN_LIM),
            ),
        }
    }
    /// Pregătește proiecția pentru o masă `table = (w, h)` și un viewport.
    pub fn proj(&self, table: (f32, f32), vp: (f32, f32)) -> Proj {
        let c = self.sanitized();
        let vp = (vp.0.max(1.0), vp.1.max(1.0));
        let table = (table.0.max(1.0), table.1.max(1.0));
        let d = fit_dist(c.fov, table, vp) * c.dist;
        build_proj(&c, table, vp, d)
    }
}

fn build_proj(c: &Camera, table: (f32, f32), vp: (f32, f32), d: f32) -> Proj {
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

/// Cât din viewport poate ocupa masa la `dist = 1` (restul = margine).
const FILL: f32 = 0.94;

/// Distanța la care masa (`table`) umple viewportul în vederea implicită (yaw 0, pitch implicit),
/// calculată pe proiecția reală (perspectiva lărgește marginea apropiată). Nu depinde de orientarea
/// curentă a camerei, deci orbitarea nu schimbă mărimea mesei.
fn fit_dist(fov: f32, table: (f32, f32), vp: (f32, f32)) -> f32 {
    fit_dist_at(fov, home_pitch_for(fov, table, vp), table, vp)
}

/// Înălțimea (unități de masă) până la care piesele pot urca peste masă; intră în încadrare ca vârfurile pieselor
/// (pioni, zaruri, cărți ridicate) să nu iasă din cadru.
fn lift_z(table: (f32, f32)) -> f32 {
    (0.03 * table.0.max(table.1)).clamp(4.0, 30.0)
}

/// Distanța de încadrare pentru o înclinare dată.
fn fit_dist_at(fov: f32, pitch: f32, table: (f32, f32), vp: (f32, f32)) -> f32 {
    fit_at(fov, pitch, table, vp).0
}

/// `(distanța, deplasarea pe y a țintei)` care încadrează masa la înclinarea `pitch`. Deplasarea țintei spre marginea
/// apropiată echilibrează marginile sus / jos (perspectiva face marginea apropiată mai mare decât cea îndepărtată),
/// deci masa ocupă mai mult din ecran.
fn fit_at(fov: f32, pitch: f32, table: (f32, f32), vp: (f32, f32)) -> (f32, f32) {
    let aspect = vp.0 / vp.1.max(1.0);
    let half = (table.1 * 0.5)
        .max(table.0 * 0.5 / aspect.max(0.05))
        .max(1.0);
    let fov = fov.clamp(0.2, 1.8);
    let hi0 = half / (fov * 0.5).tan() * 1.4;
    let zt = lift_z(table);
    let focal = (vp.1 * 0.5) / (fov * 0.5).tan();
    let proj_at = |d: f32, delta: f32| {
        let c = Camera {
            fov,
            pitch,
            dist: 1.0,
            pan: (0.0, delta),
            ..Camera::default()
        };
        build_proj(&c, table, vp, d)
    };
    let corners = [
        (0.0, 0.0),
        (table.0, 0.0),
        (table.0, table.1),
        (0.0, table.1),
    ];
    let fits = |d: f32, delta: f32| -> bool {
        let pr = proj_at(d, delta);
        let (hx, hy) = (vp.0 * 0.5 * FILL, vp.1 * 0.5 * FILL);
        for (x, y) in corners {
            for z in [0.0, zt] {
                match pr.project(v3(x, y, z)) {
                    Some(q) => {
                        if (q[0] - pr.cx).abs() > hx || (q[1] - pr.cy).abs() > hy {
                            return false;
                        }
                    }
                    None => return false,
                }
            }
        }
        true
    };
    // bisecție pe distanță: `lo` nu încape, `hi` încape (crește până încape)
    let solve = |delta: f32| -> f32 {
        let mut hi = hi0;
        let mut n = 0;
        while !fits(hi, delta) && n < 8 {
            hi *= 1.6;
            n += 1;
        }
        let mut lo = hi * 0.1;
        for _ in 0..22 {
            let mid = 0.5 * (lo + hi);
            if fits(mid, delta) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        hi
    };
    let lim = 0.45 * table.1;
    let mut delta = 0.0_f32;
    let mut d = solve(delta);
    for _ in 0..3 {
        // centrul vertical al casetei proiectate față de centrul ecranului → deplasare a țintei pe sol
        let pr = proj_at(d, delta);
        let (mut y0, mut y1) = (f32::MAX, f32::MIN);
        for (x, y) in corners {
            for z in [0.0, zt] {
                if let Some(q) = pr.project(v3(x, y, z)) {
                    y0 = y0.min(q[1]);
                    y1 = y1.max(q[1]);
                }
            }
        }
        if y0 > y1 {
            break;
        }
        let ymid = 0.5 * (y0 + y1) - pr.cy;
        delta = (delta + ymid * d / (focal * pitch.sin().max(0.3))).clamp(-lim, lim);
        d = solve(delta);
    }
    (d, delta)
}

fn home_pitch_for(fov: f32, table: (f32, f32), vp: (f32, f32)) -> f32 {
    let fov = fov.clamp(0.2, 1.8);
    let table = (table.0.max(1.0), table.1.max(1.0));
    let vp = (vp.0.max(1.0), vp.1.max(1.0));
    // aria masei pe ecran la fiecare înclinare candidată: (scara pe orizontală 1/d) × (scara pe verticală sin(p)/d).
    // Masa lată într-un viewport înalt (telefon) câștigă înălțime pe ecran când înclinarea crește; masa înaltă într-un
    // viewport lat e limitată pe verticală, deci înclinarea joasă o lărgește
    let n = 9;
    let sc: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let p = HOME_PITCH_MIN + (HOME_PITCH_MAX - HOME_PITCH_MIN) * i as f32 / (n - 1) as f32;
            {
                let d = fit_dist_at(fov, p, table, vp);
                (p, p.sin() / (d * d))
            }
        })
        .collect();
    let best = sc.iter().map(|x| x.1).fold(0.0_f32, f32::max);
    // cea mai joasă (cea mai „3D”) înclinare care pierde cel mult 15% din aria maximă: vederea rămâne vizibil în
    // perspectivă (nu aproape de sus ca în 2D), iar masa tot ocupă aproape tot ecranul
    sc.iter()
        .find(|x| x.1 >= 0.85 * best)
        .map(|x| x.0)
        .unwrap_or(DEFAULT_PITCH)
}

/// Înclinarea de pornire pentru o masă și un viewport (vezi [`Camera::home`]).
pub fn home_pitch(table: (f32, f32), vp: (f32, f32)) -> f32 {
    home_pitch_for(Camera::default().fov, table, vp)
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
