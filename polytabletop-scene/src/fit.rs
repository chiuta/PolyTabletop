//! Încadrare automată: o scenă construită la o lățime oarecare se scalează uniform pentru a umple
//! zona disponibilă (lățime ȘI înălțime), fără să depindă de lățimea maximă a constructorului.

use crate::scene::{Prim, Scene, Shape};

/// Cea mai mică / mai mare scară aplicată peste scena construită.
pub const MIN_K: f32 = 0.25;
pub const MAX_K: f32 = 6.0;
/// Cât din scara după lățime se păstrează când scena e prea înaltă pentru spațiu (restul se derulează).
pub const MIN_WIDTH_SHARE: f32 = 0.6;

impl Scene {
    /// Copie scalată uniform cu `k` (coordonate, mărimi, grosimi de contur, zone clicabile).
    pub fn scaled(&self, k: f32) -> Scene {
        let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
        let mut s = self.clone();
        s.w *= k;
        s.h *= k;
        let st = |o: &mut Option<crate::scene::Stroke>| {
            if let Some(x) = o {
                x.w *= k;
            }
        };
        for it in &mut s.items {
            match it {
                Prim::Rect {
                    x,
                    y,
                    w,
                    h,
                    r,
                    stroke,
                    shadow,
                    ..
                } => {
                    (*x, *y, *w, *h, *r, *shadow) =
                        (*x * k, *y * k, *w * k, *h * k, *r * k, *shadow * k);
                    st(stroke);
                }
                Prim::Circle {
                    x,
                    y,
                    r,
                    stroke,
                    shadow,
                    ..
                } => {
                    (*x, *y, *r, *shadow) = (*x * k, *y * k, *r * k, *shadow * k);
                    st(stroke);
                }
                Prim::Line {
                    x1, y1, x2, y2, w, ..
                } => (*x1, *y1, *x2, *y2, *w) = (*x1 * k, *y1 * k, *x2 * k, *y2 * k, *w * k),
                Prim::Poly {
                    pts,
                    stroke,
                    shadow,
                    ..
                } => {
                    for p in pts.iter_mut() {
                        *p = (p.0 * k, p.1 * k);
                    }
                    *shadow *= k;
                    st(stroke);
                }
                Prim::Text { x, y, size, .. } => (*x, *y, *size) = (*x * k, *y * k, *size * k),
                Prim::Card { x, y, w, h, .. } | Prim::Domino { x, y, w, h, .. } => {
                    (*x, *y, *w, *h) = (*x * k, *y * k, *w * k, *h * k)
                }
                Prim::Die { x, y, size, .. } => (*x, *y, *size) = (*x * k, *y * k, *size * k),
                Prim::Token { x, y, r, .. } => (*x, *y, *r) = (*x * k, *y * k, *r * k),
                Prim::Gauge { x, y, w, h, .. } | Prim::Panel { x, y, w, h, .. } => {
                    (*x, *y, *w, *h) = (*x * k, *y * k, *w * k, *h * k)
                }
            }
        }
        for h in &mut s.hits {
            h.shape = match h.shape {
                Shape::Rect(x, y, w, hh) => Shape::Rect(x * k, y * k, w * k, hh * k),
                Shape::Circle(x, y, r) => Shape::Circle(x * k, y * k, r * k),
            };
        }
        s
    }
}

/// Construiește scena la o lățime potrivită spațiului `avail` (lățime, înălțime) și o scalează astfel încât să
/// încapă întreagă și să umple cât mai mult din dimensiunea limitativă. `build(w)` construiește la lățimea `w`
/// (constructorul o limitează la 300..=1100). Cel mult trei construcții.
pub fn fit_scene(avail: (f32, f32), mut build: impl FnMut(f32) -> Scene) -> Scene {
    let (aw, ah) = (avail.0.max(1.0), avail.1.max(1.0));
    let k_of = |s: &Scene| (aw / s.w.max(1.0)).min(ah / s.h.max(1.0));
    let mut s = build(aw.clamp(300.0, 1100.0));
    let k = k_of(&s);
    // text lizibil: dacă trebuie micșorată sau mărită mult, se reconstruiește la lățimea țintă (aranjamentul se adaptează)
    if (k - 1.0).abs() > 0.03 {
        let target = (s.w * k).clamp(300.0, 1100.0);
        if (target - s.w).abs() > 1.0 {
            s = build(target);
            let k2 = k_of(&s);
            if (k2 - 1.0).abs() > 0.03 && (s.w * k2).clamp(300.0, 1100.0) != s.w {
                // a doua trecere: aranjamentul se schimbă cu lățimea, mai încercăm o dată
                let t2 = (s.w * k2).clamp(300.0, 1100.0);
                let s2 = build(t2);
                if k_of(&s2) >= k2 * 0.97 || (k_of(&s2) - 1.0).abs() < (k2 - 1.0).abs() {
                    s = s2;
                }
            }
        }
    }
    // o scenă mult mai înaltă decât spațiul nu se micșorează până nu se mai citește: păstrează cel puțin
    // `MIN_WIDTH_SHARE` din scara după lățime, iar restul se derulează
    let kw = aw / s.w.max(1.0);
    let k = if s.w <= 300.5 {
        k_of(&s).max(kw * MIN_WIDTH_SHARE)
    } else {
        k_of(&s)
    }
    .clamp(MIN_K, MAX_K);
    if (k - 1.0).abs() < 1e-3 {
        s
    } else {
        s.scaled(k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Paint, Theme};

    #[test]
    fn scaled_scales_everything() {
        let th = Theme::light();
        let mut s = Scene::new(100.0, 50.0, &th);
        s.rect(10.0, 10.0, 20.0, 10.0, 2.0, Paint::None);
        let t = s.scaled(2.0);
        assert_eq!((t.w, t.h), (200.0, 100.0));
        match &t.items[0] {
            Prim::Rect { x, w, r, .. } => assert_eq!((*x, *w, *r), (20.0, 40.0, 4.0)),
            _ => panic!(),
        }
    }

    #[test]
    fn fit_fills_the_limiting_dimension() {
        let th = Theme::light();
        let mk = |w: f32| Scene::new(w, w * 0.5, &th);
        for (aw, ah) in [
            (2000.0, 300.0),
            (400.0, 2000.0),
            (3000.0, 2000.0),
            (200.0, 200.0),
        ] {
            let s = fit_scene((aw, ah), mk);
            let fill = (s.w / aw).max(s.h / ah);
            assert!(
                fill > 0.97 && s.w <= aw + 0.5 && s.h <= ah + 0.5,
                "{aw}x{ah} -> {}x{}",
                s.w,
                s.h
            );
        }
    }
}
