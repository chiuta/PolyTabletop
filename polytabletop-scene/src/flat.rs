//! Varianta 2D „plată” a scenei: vedere de sus, ca pe o planșă tipărită (fără umbre, gradiente, bizoturi).
//!
//! Vederea 3D extrudează aceeași [`Scene`] în modele cu perspectivă, lumină și umbre; vederea 2D trebuie să fie
//! altceva, nu aceeași masă cu altă cameră. [`flatten`] face scena plată pentru toate jocurile deodată:
//!
//! * fiecare umplere (și fundalul) devine culoare plină (fără gradient vertical / radial), nicio umbră, nici umbrele
//!   „desenate” sub jetoane; colțurile prea rotunjite ale panourilor se strâng;
//! * etichetele mici sunt ridicate la un minim lizibil;
//! * `Scene::flat = true`: backend-urile (canvas JS, egui) desenează jetoanele ca simboluri plate (disc / formă cu
//!   contur gros și glif contrastant), cărțile ca fișe cu indice mare, zarurile ca pătrate cu puncte, panourile ca
//!   casete cu chenar subțire.
//!
//! Zonele clicabile (`hits`) și ordinea primitivelor rămân neschimbate, deci click-ul funcționează identic.
use crate::scene::*;

/// Dimensiunea minimă a textului în varianta plată (px logici).
pub const MIN_TEXT: f32 = 10.5;

fn solid(p: Paint) -> Paint {
    match p {
        Paint::None => Paint::None,
        Paint::Solid(c) => Paint::Solid(c),
        Paint::VGrad(..) | Paint::Radial(..) => Paint::Solid(p.base()),
    }
}

/// Culoare de umbră falsă: aproape neagră și foarte translucidă.
fn fake_shadow(p: Paint) -> bool {
    matches!(p, Paint::Solid(Color(r, g, b, a)) if r <= 12 && g <= 12 && b <= 12 && (1..=80).contains(&a))
}

/// Transformă scena în varianta plată (idempotent).
pub fn flatten(s: &mut Scene) {
    s.flat = true;
    // fundalul rămâne culoarea de bază a stilului (textul scenei e ales pentru el), doar fără gradient
    s.bg = solid(s.bg);
    for it in &mut s.items {
        match it {
            Prim::Rect {
                fill, shadow, r, ..
            } => {
                *fill = solid(*fill);
                *shadow = 0.0;
                *r = r.min(6.0);
            }
            Prim::Circle {
                fill,
                shadow,
                stroke,
                ..
            } => {
                *fill = solid(*fill);
                *shadow = 0.0;
                // umbra „desenată” de aranjament sub un jeton (cerc negru translucid, fără contur) nu are ce căuta pe o planșă plată
                if stroke.is_none() && fake_shadow(*fill) {
                    *fill = Paint::None;
                }
            }
            Prim::Poly { fill, shadow, .. } => {
                *fill = solid(*fill);
                *shadow = 0.0;
            }
            Prim::Panel { fill, .. } => *fill = solid(*fill),
            Prim::Text { size, .. } => *size = size.max(MIN_TEXT),
            _ => {}
        }
    }
}

/// Copie plată a scenei.
pub fn flattened(s: &Scene) -> Scene {
    let mut c = s.clone();
    flatten(&mut c);
    c
}
