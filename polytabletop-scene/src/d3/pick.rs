//! Alegerea unei zone clicabile din pixeli de ecran (rază → planul mesei → zonele 2D).
use super::camera::Camera;
use super::lower::plan;
use crate::scene::{Prim, Scene};

/// Indicele zonei clicabile (`Scene::hits`) aflate sub pixelul `(x, y)`, ca pentru `Scene::click`.
/// Piesele ridicate (jetoane, zaruri, cărți, domino) se testează întâi pe fața lor de sus;
/// altfel raza se intersectează cu planul mesei. Privită de dedesubt, masa nu poate fi apăsată.
pub fn pick(scene: &Scene, cam: &Camera, viewport: (f32, f32), x: f32, y: f32) -> Option<usize> {
    if !(x.is_finite() && y.is_finite()) {
        return None;
    }
    let vp = (viewport.0.max(1.0), viewport.1.max(1.0));
    let pr = cam.proj((scene.w.max(1.0), scene.h.max(1.0)), vp);
    if pr.below_table() {
        return None;
    }
    let (o, d) = pr.ray(x, y);
    let info = plan(scene);
    let mut best: Option<(f32, usize)> = None;
    for (i, p) in scene.items.iter().enumerate() {
        if !matches!(
            p,
            Prim::Token { .. } | Prim::Die { .. } | Prim::Card { .. } | Prim::Domino { .. }
        ) {
            continue;
        }
        let f = &info[i];
        if f.th < 1.5 {
            continue;
        }
        let h = f.z0 + f.th;
        if d.z.abs() < 1e-6 {
            continue;
        }
        let t = (h - o.z) / d.z;
        if t <= 0.0 {
            continue;
        }
        let (px, py) = (o.x + d.x * t, o.y + d.y * t);
        if f.shape.contains(px, py) {
            if let Some(hi) = scene.hit_at(f.cx, f.cy) {
                if best.is_none_or(|b| t < b.0) {
                    best = Some((t, hi));
                }
            }
        }
    }
    if let Some((_, hi)) = best {
        return Some(hi);
    }
    let (gx, gy) = pr.ray_plane(x, y, 0.0)?;
    scene.hit_at(gx, gy)
}
