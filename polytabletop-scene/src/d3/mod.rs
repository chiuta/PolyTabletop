//! Prezentare 3D pentru toate jocurile: scena 2D (planul mesei, z = 0) este extrudată în
//! primitive 3D simple, proiectate în perspectivă și emise ca operații 2D desenate din spate spre față.
//!
//! Rust pur, fără dependențe, compilează pentru `wasm32`. Backend-urile (canvas JS, egui) desenează
//! doar [`Op3`]. Vezi secțiunea „3D” din `README.md` pentru contractul operațiilor.
pub mod camera;
pub mod light;
pub mod lower;
pub mod mesh;
pub mod pick;

pub use camera::{home_pitch, Camera, Proj};
pub use lower::MAX_OPS;
pub use pick::pick;

use crate::scene::Scene;

/// Operație de desen 2D produsă de randarea 3D (coordonate de ecran în pixeli).
#[derive(Clone, Debug, PartialEq)]
pub enum Op3 {
    Poly {
        pts: Vec<[f32; 2]>,
        fill: [u8; 4],
        stroke: Option<([u8; 4], f32)>,
    },
    Ellipse {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        rot: f32,
        fill: [u8; 4],
        stroke: Option<([u8; 4], f32)>,
    },
    /// Text lipit de masă. Backend: `translate(x,y); rotate(rot); transform(skew[1],0,skew[0],1,0,0)`,
    /// font `size` px, aliniere `align` (0 stânga, 1 centru, 2 dreapta), baseline la mijloc.
    Text {
        x: f32,
        y: f32,
        s: String,
        size: f32,
        color: [u8; 4],
        bold: bool,
        align: u8,
        rot: f32,
        skew: [f32; 2],
    },
    /// Umbră moale de contact (poligon negru cu alfa și estompare în px).
    Shadow {
        pts: Vec<[f32; 2]>,
        alpha: u8,
        blur: f32,
    },
}

/// Un cadru 3D: operații în ordinea desenării + gradientul de fundal (sus, jos).
#[derive(Clone, Debug, PartialEq)]
pub struct Frame3 {
    pub w: f32,
    pub h: f32,
    pub ops: Vec<Op3>,
    pub bg: [[u8; 4]; 2],
}

/// Lățimea logică la care se construiește scena pentru un viewport 3D `(w, h)`: scena are aproape aceeași formă ca
/// ecranul (înălțimea ×1,3, ținând cont de scurtarea de perspectivă), nu mereu lățimea ecranului. Pe un ecran lat o
/// tablă de șah de 540 px ar rămâne altfel mică într-o masă de 1100 px lățime.
pub fn scene_width(viewport: (f32, f32)) -> f32 {
    let cap = if viewport.0.is_finite() {
        viewport.0.clamp(300.0, 1100.0)
    } else {
        760.0
    };
    let h = if viewport.1.is_finite() {
        viewport.1
    } else {
        600.0
    };
    (h * 1.3).max(360.0).min(cap)
}

/// Camera de pornire a unei scene într-un viewport: încadrează întreaga masă (cu margine și înălțimea pieselor), cu o
/// înclinare aleasă după aspect. Se recalculează la start de joc și la redimensionare (`dist = 1` e relativ la ea).
pub fn home_camera(scene: &Scene, viewport: (f32, f32)) -> Camera {
    Camera::home((scene.w.max(1.0), scene.h.max(1.0)), viewport)
}

/// Vederea de sus încadrată (vezi [`Camera::top_down_for`]).
pub fn top_camera(scene: &Scene, viewport: (f32, f32)) -> Camera {
    Camera::top_down_for((scene.w.max(1.0), scene.h.max(1.0)), viewport)
}

/// Randează scena din perspectiva camerei. `time` (secunde) animă ușor piesele selectabile.
pub fn render3(scene: &Scene, cam: &Camera, viewport: (f32, f32), time: f32, dark: bool) -> Frame3 {
    let vp = (viewport.0.max(1.0), viewport.1.max(1.0));
    let pr = cam.proj((scene.w.max(1.0), scene.h.max(1.0)), vp);
    lower::lower(scene, pr, vp, time, dark)
}

fn n(v: f32) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let r = (v * 100.0).round() / 100.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        format!("{r}")
    }
}

fn n4(v: f32) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let r = (v * 10000.0).round() / 10000.0;
    format!("{r}")
}

fn col(c: [u8; 4]) -> String {
    format!("[{},{},{},{}]", c[0], c[1], c[2], c[3])
}

fn stroke(s: &Option<([u8; 4], f32)>) -> String {
    match s {
        Some((c, w)) => format!("[{},{}]", col(*c), n(*w)),
        None => "0".into(),
    }
}

fn pts(p: &[[f32; 2]]) -> String {
    let mut s = String::with_capacity(p.len() * 12 + 2);
    s.push('[');
    for (i, q) in p.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&n(q[0]));
        s.push(',');
        s.push_str(&n(q[1]));
    }
    s.push(']');
    s
}

/// JSON compact pentru backend-ul canvas. Operațiile sunt tablouri cu primul element tipul:
/// `["p",[x,y,...],fill,stroke]`, `["e",cx,cy,rx,ry,rot,fill,stroke]`,
/// `["t",x,y,"text",size,color,bold,align,rot,skx,sx]`, `["s",[x,y,...],alpha,blur]`.
/// `fill`/`color` = `[r,g,b,a]`; `stroke` = `0` sau `[[r,g,b,a],width]`.
pub fn frame_json(f: &Frame3) -> String {
    let mut s = String::with_capacity(f.ops.len() * 64 + 128);
    s.push_str(&format!(
        "{{\"w\":{},\"h\":{},\"bg\":[{},{}],\"ops\":[",
        n(f.w),
        n(f.h),
        col(f.bg[0]),
        col(f.bg[1])
    ));
    for (i, o) in f.ops.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        match o {
            Op3::Poly {
                pts: p,
                fill,
                stroke: st,
            } => {
                s.push_str(&format!("[\"p\",{},{},{}]", pts(p), col(*fill), stroke(st)));
            }
            Op3::Ellipse {
                cx,
                cy,
                rx,
                ry,
                rot,
                fill,
                stroke: st,
            } => {
                s.push_str(&format!(
                    "[\"e\",{},{},{},{},{},{},{}]",
                    n(*cx),
                    n(*cy),
                    n(*rx),
                    n(*ry),
                    n4(*rot),
                    col(*fill),
                    stroke(st)
                ));
            }
            Op3::Text {
                x,
                y,
                s: t,
                size,
                color,
                bold,
                align,
                rot,
                skew,
            } => {
                s.push_str(&format!(
                    "[\"t\",{},{},{},{},{},{},{},{},{},{}]",
                    n(*x),
                    n(*y),
                    crate::json::jstr(t),
                    n(*size),
                    col(*color),
                    if *bold { 1 } else { 0 },
                    align,
                    n4(*rot),
                    n4(skew[0]),
                    n4(skew[1])
                ));
            }
            Op3::Shadow {
                pts: p,
                alpha,
                blur,
            } => {
                s.push_str(&format!("[\"s\",{},{},{}]", pts(p), alpha, n(*blur)));
            }
        }
    }
    s.push_str("]}");
    s
}
