//! Coborârea scenei 2D în operații 3D desenate din spate spre față (algoritmul pictorului).
use super::camera::Proj;
use super::light::{lum, mix, tone, Light};
use super::mesh::*;
use super::{Frame3, Op3};
use crate::scene::*;
use crate::skin;

/// Plafonul de operații dintr-un cadru.
pub const MAX_OPS: usize = 60_000;

fn c4(c: Color) -> [u8; 4] {
    [c.0, c.1, c.2, c.3]
}

pub(crate) fn paint4(p: Paint) -> [u8; 4] {
    c4(p.base())
}

/// Informații de stivuire ale unei primitive (calculate o singură dată pe scenă).
#[derive(Clone, Debug)]
pub struct Info {
    pub bb: [f32; 4],
    pub cx: f32,
    pub cy: f32,
    pub th: f32,
    pub supp: bool,
    pub decal: bool,
    pub z0: f32,
    pub level: u32,
    pub shape: Shape,
}

fn alpha_of(p: Paint) -> u8 {
    match p {
        Paint::None => 0,
        _ => p.base().3,
    }
}

fn token_height(shape: TokenShape, r: f32) -> f32 {
    match shape {
        TokenShape::Disc => (r * 0.32).max(1.5),
        TokenShape::Piece => r * 1.25,
        TokenShape::Meeple => r * 1.15,
        TokenShape::Cube => r * 0.9,
        TokenShape::Hex => r * 0.4,
        TokenShape::Diamond => r * 0.6,
        TokenShape::Star(_) => r * 0.4,
        TokenShape::Tri => r * 0.6,
    }
}

/// `(bbox, grosime, suportă altele?, decal?)`.
fn measure(p: &Prim) -> ([f32; 4], f32, bool, bool) {
    match p {
        Prim::Rect {
            x, y, w, h, fill, ..
        } => {
            let d = alpha_of(*fill) < 200;
            (
                [*x, *y, x + w, y + h],
                if d {
                    0.05
                } else {
                    (w.min(*h) * 0.03).clamp(0.4, 1.0)
                },
                !d,
                d,
            )
        }
        Prim::Circle { x, y, r, fill, .. } => {
            let d = alpha_of(*fill) < 200;
            (
                [x - r, y - r, x + r, y + r],
                if d { 0.05 } else { (r * 0.12).clamp(0.6, 3.0) },
                !d,
                d,
            )
        }
        Prim::Poly { pts, fill, .. } => {
            let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            for q in pts {
                b = [b[0].min(q.0), b[1].min(q.1), b[2].max(q.0), b[3].max(q.1)];
            }
            if pts.is_empty() {
                b = [0.0; 4];
            }
            let d = alpha_of(*fill) < 200;
            let e = (b[2] - b[0]).max(b[3] - b[1]);
            (b, if d { 0.05 } else { (e * 0.05).clamp(0.5, 1.5) }, !d, d)
        }
        Prim::Line { x1, y1, x2, y2, .. } => (
            [x1.min(*x2), y1.min(*y2), x1.max(*x2), y1.max(*y2)],
            0.05,
            false,
            true,
        ),
        Prim::Text { x, y, .. } => ([*x, *y, *x, *y], 0.05, false, true),
        Prim::Card { x, y, w, h, .. } => ([*x, *y, x + w, y + h], 0.7, true, false),
        Prim::Die { x, y, size, .. } => ([*x, *y, x + size, y + size], *size, true, false),
        Prim::Domino { x, y, w, h, .. } => ([*x, *y, x + w, y + h], 1.0, true, false),
        Prim::Token { x, y, r, shape, .. } => (
            [x - r, y - r, x + r, y + r],
            token_height(*shape, *r),
            true,
            false,
        ),
        Prim::Gauge { x, y, w, h, .. } => ([*x, *y, x + w, y + h], 1.0, true, false),
        Prim::Panel { x, y, w, h, .. } => ([*x, *y, x + w, y + h], 2.5, true, false),
    }
}

struct Grid {
    cs: f32,
    nx: usize,
    ny: usize,
    cells: Vec<Vec<u32>>,
    big: Vec<u32>,
}

impl Grid {
    fn new(w: f32, h: f32) -> Grid {
        let cs = 48.0;
        let nx = ((w / cs).ceil() as usize).clamp(1, 64);
        let ny = ((h / cs).ceil() as usize).clamp(1, 64);
        Grid {
            cs,
            nx,
            ny,
            cells: vec![Vec::new(); nx * ny],
            big: Vec::new(),
        }
    }
    fn cell(&self, x: f32, y: f32) -> (usize, usize) {
        let cx = ((x / self.cs).floor().max(0.0) as usize).min(self.nx - 1);
        let cy = ((y / self.cs).floor().max(0.0) as usize).min(self.ny - 1);
        (cx, cy)
    }
    fn insert(&mut self, i: u32, bb: [f32; 4]) {
        let (x0, y0) = self.cell(bb[0], bb[1]);
        let (x1, y1) = self.cell(bb[2], bb[3]);
        if (x1 - x0 + 1) * (y1 - y0 + 1) > 120 {
            self.big.push(i);
            return;
        }
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                self.cells[yy * self.nx + xx].push(i);
            }
        }
    }
}

/// Calculează z-ul de bază și nivelul de stivuire al fiecărei primitive.
pub fn plan(sc: &Scene) -> Vec<Info> {
    let mut g = Grid::new(sc.w, sc.h);
    let mut v: Vec<Info> = Vec::with_capacity(sc.items.len());
    for (i, p) in sc.items.iter().enumerate() {
        let (bb, th, supp, decal) = measure(p);
        let (cx, cy) = ((bb[0] + bb[2]) * 0.5, (bb[1] + bb[3]) * 0.5);
        let shape = match p {
            Prim::Circle { x, y, r, .. } | Prim::Token { x, y, r, .. } => Shape::Circle(*x, *y, *r),
            _ => Shape::Rect(bb[0], bb[1], bb[2] - bb[0], bb[3] - bb[1]),
        };
        let (mut z0, mut level) = (0.0f32, 0u32);
        let (gx, gy) = g.cell(cx, cy);
        for &j in g.cells[gy * g.nx + gx].iter().chain(g.big.iter()) {
            let o: &Info = &v[j as usize];
            if o.shape.contains(cx, cy) {
                z0 = z0.max(o.z0 + o.th);
                level = level.max(o.level + 1);
            }
        }
        v.push(Info {
            bb,
            cx,
            cy,
            th,
            supp,
            decal,
            z0: z0.min(10.0),
            level,
            shape,
        });
        if supp {
            g.insert(i as u32, bb);
        }
    }
    v
}

fn lift_of(st: State, x: f32, y: f32, size: f32, time: f32) -> f32 {
    let k = (size / 20.0).clamp(0.6, 1.8);
    let ph = x * 0.07 + y * 0.11;
    match st {
        State::Hint => (1.2 + 0.8 * (0.5 + 0.5 * (time * 2.4 + ph).sin())) * k,
        State::Selected => (4.0 + 0.5 * (time * 3.0 + ph).sin()) * k,
        _ => 0.0,
    }
}

pub struct Lower<'a> {
    sc: &'a Scene,
    pr: Proj,
    lt: Light,
    time: f32,
    dark: bool,
    lod: u8,
    vp: (f32, f32),
    pal: skin::Pal,
    pub out: Vec<Op3>,
}

type Stroke4 = Option<([u8; 4], f32)>;

impl<'a> Lower<'a> {
    pub fn new(sc: &'a Scene, pr: Proj, vp: (f32, f32), time: f32, dark: bool) -> Lower<'a> {
        let th = if dark { Theme::dark() } else { Theme::light() };
        let n = sc.items.len();
        Lower {
            sc,
            pr,
            lt: Light::new(dark),
            time: if time.is_finite() { time } else { 0.0 },
            dark,
            lod: if n <= 1500 {
                2
            } else if n <= 4000 {
                1
            } else {
                0
            },
            vp,
            pal: skin::pal(sc.skin, &th),
            out: Vec::new(),
        }
    }

    pub fn room(&self) -> [[u8; 4]; 2] {
        let f = c4(self.pal.frame);
        if self.dark {
            [
                tone(c4(self.pal.bg_top), 0.8),
                tone(c4(self.pal.bg_bot), 0.55),
            ]
        } else {
            [tone(f, 0.55), tone(f, 0.32)]
        }
    }

    fn scale_at(&self, p: V3) -> f32 {
        let z = p.sub(self.pr.eye).dot(self.pr.f);
        if z > self.pr.near {
            self.pr.focal / z
        } else {
            0.0
        }
    }

    fn push(&mut self, o: Op3) {
        self.out.push(o);
    }

    fn poly3(&mut self, pts: &[V3], fill: [u8; 4], stroke: Stroke4) {
        let q = self.pr.project_poly(pts);
        if q.len() >= 3 {
            self.push(Op3::Poly {
                pts: q,
                fill,
                stroke,
            });
        }
    }

    /// Poligon plat din puncte 2D la înălțimea `z`.
    fn flat(&mut self, pts: &[[f32; 2]], z: f32, fill: [u8; 4], stroke: Stroke4) {
        let p3: Vec<V3> = pts.iter().map(|p| v3(p[0], p[1], z)).collect();
        let s = if let Some((c, w)) = stroke {
            let c3 = pts
                .iter()
                .fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]);
            let k = self.scale_at(v3(
                c3[0] / pts.len().max(1) as f32,
                c3[1] / pts.len().max(1) as f32,
                z,
            ));
            Some((c, (w * k).clamp(0.5, 6.0)))
        } else {
            None
        };
        self.poly3(&p3, fill, s);
    }

    fn stroke_px(&self, st: &Option<Stroke>, at: V3) -> Stroke4 {
        st.as_ref()
            .map(|s| (c4(s.color), (s.w * self.scale_at(at)).clamp(0.5, 6.0)))
    }

    fn shadow(&mut self, foot: &[[f32; 2]], zg: f32, h: f32) {
        if self.lod == 0 || h < 1.0 {
            return;
        }
        let (ox, oy) = (0.5 * h, 0.61 * h);
        let mut all: Vec<[f32; 2]> = foot.to_vec();
        all.extend(foot.iter().map(|p| [p[0] + ox, p[1] + oy]));
        let hl = hull(all);
        if hl.len() < 3 {
            return;
        }
        let p3: Vec<V3> = hl.iter().map(|p| v3(p[0], p[1], zg + 0.03)).collect();
        let c = p3[0];
        let k = self.scale_at(c);
        let q = self.pr.project_poly(&p3);
        if q.len() >= 3 && k > 0.0 {
            let a = if self.dark { 120.0 } else { 78.0 } * (1.0 - (h / 60.0).min(0.4));
            self.push(Op3::Shadow {
                pts: q,
                alpha: a as u8,
                blur: ((1.5 + h * 0.5) * k).clamp(0.5, 24.0),
            });
        }
    }

    /// Emite un solid convex: laterale (de la spate spre față) apoi fața de sus.
    fn solid(
        &mut self,
        sides: &[Face],
        top: &Face,
        side_col: [u8; 4],
        top_col: [u8; 4],
        stroke: Stroke4,
    ) {
        let eye = self.pr.eye;
        let mut vis: Vec<(f32, &Face)> = sides
            .iter()
            .filter(|f| f.n.dot(eye.sub(f.centre())) > 0.0)
            .map(|f| (f.centre().sub(eye).len(), f))
            .collect();
        vis.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, f) in vis {
            let fill = tone(side_col, self.lt.shade(f.n));
            self.poly3(&f.pts, fill, Some((fill, 0.7)));
        }
        if top.n.dot(eye.sub(top.centre())) > 0.0 {
            let fill = tone(top_col, self.lt.shade(top.n));
            self.poly3(&top.pts, fill, stroke);
        }
    }

    fn dimmed(&self, c: [u8; 4], st: State) -> [u8; 4] {
        if st == State::Dim {
            mix(c, c4(self.sc.bg.base()), 0.5)
        } else {
            c
        }
    }

    fn mark(&self, st: State) -> Option<[u8; 4]> {
        match st {
            State::Hint => Some(c4(self.sc.marks[0])),
            State::Last => Some(c4(self.sc.marks[1])),
            State::Selected => Some(c4(self.sc.marks[2])),
            _ => None,
        }
    }

    fn ring_circle(&mut self, cx: f32, cy: f32, z: f32, r: f32, st: State) {
        if let Some(c) = self.mark(st) {
            if let Some((sx, sy, rx, ry, rot)) =
                circle_ellipse(&self.pr, cx, cy, z + 0.05, r * 1.18)
            {
                let w = (2.0 * self.scale_at(v3(cx, cy, z))).clamp(1.0, 5.0);
                self.push(Op3::Ellipse {
                    cx: sx,
                    cy: sy,
                    rx,
                    ry,
                    rot,
                    fill: [c[0], c[1], c[2], 60],
                    stroke: Some((c, w)),
                });
            }
        }
    }

    fn ring_rect(&mut self, x: f32, y: f32, w: f32, h: f32, z: f32, st: State) {
        if let Some(c) = self.mark(st) {
            let m = w.min(h) * 0.08;
            let f = rrect_pts(x - m, y - m, w + 2.0 * m, h + 2.0 * m, w.min(h) * 0.2, 2);
            self.flat(&f, z + 0.05, [c[0], c[1], c[2], 60], Some((c, 2.0)));
        }
    }

    /// Cilindru (disc cu grosime): corp = învelitoarea a două elipse.
    fn cyl(
        &mut self,
        cx: f32,
        cy: f32,
        z0: f32,
        z1: f32,
        r: f32,
        top: [u8; 4],
        side: [u8; 4],
        stroke: Stroke4,
        shiny: bool,
    ) {
        let (Some(eb), Some(et)) = (
            circle_ellipse(&self.pr, cx, cy, z0, r),
            circle_ellipse(&self.pr, cx, cy, z1, r),
        ) else {
            return;
        };
        let n = if self.lod >= 2 { 16 } else { 10 };
        let mut pts = ellipse_pts(eb, n);
        pts.extend(ellipse_pts(et, n));
        let hl = hull(pts);
        let sk = self.lt.shade(v3(0.6, 0.6, 0.0).norm());
        let sc = tone(side, sk);
        if hl.len() >= 3 {
            self.push(Op3::Poly {
                pts: hl,
                fill: sc,
                stroke: Some((tone(side, 0.4), 0.7)),
            });
        }
        if self.lod >= 1 {
            // bandă luminată pe partea dinspre lumină
            let (lx, ly) = (self.lt.dir.x, self.lt.dir.y);
            let (a, b) = (
                circle_ellipse(&self.pr, cx + lx * r * 0.5, cy + ly * r * 0.5, z0, r * 0.45),
                circle_ellipse(&self.pr, cx + lx * r * 0.5, cy + ly * r * 0.5, z1, r * 0.45),
            );
            if let (Some(a), Some(b)) = (a, b) {
                let mut pts = ellipse_pts(a, 8);
                pts.extend(ellipse_pts(b, 8));
                let hl = hull(pts);
                if hl.len() >= 3 {
                    self.push(Op3::Poly {
                        pts: hl,
                        fill: tone(side, sk * 1.18),
                        stroke: None,
                    });
                }
            }
        }
        if self.pr.eye.z > z1 {
            let tc = tone(top, self.lt.shade(v3(0.0, 0.0, 1.0)));
            self.push(Op3::Ellipse {
                cx: et.0,
                cy: et.1,
                rx: et.2,
                ry: et.3,
                rot: et.4,
                fill: tc,
                stroke,
            });
            if shiny && self.lod >= 1 {
                let hx = cx + self.lt.dir.x * r * 0.32;
                let hy = cy + self.lt.dir.y * r * 0.32;
                if let Some(e) = circle_ellipse(&self.pr, hx, hy, z1 + 0.02, r * 0.38) {
                    let a = (70.0 * self.lt.spec / 0.6).min(110.0) as u8;
                    self.push(Op3::Ellipse {
                        cx: e.0,
                        cy: e.1,
                        rx: e.2,
                        ry: e.3,
                        rot: e.4,
                        fill: [255, 255, 255, a],
                        stroke: None,
                    });
                }
            }
        }
    }

    /// Sferă (capul pionilor): discuri suprapuse cu lumină.
    fn sphere(&mut self, cx: f32, cy: f32, z: f32, r: f32, col: [u8; 4]) {
        let Some(p) = self.pr.project(v3(cx, cy, z)) else {
            return;
        };
        let k = self.scale_at(v3(cx, cy, z));
        let sr = r * k;
        self.push(Op3::Ellipse {
            cx: p[0],
            cy: p[1],
            rx: sr,
            ry: sr,
            rot: 0.0,
            fill: tone(col, 0.72),
            stroke: Some((tone(col, 0.4), 0.7)),
        });
        if self.lod >= 1 {
            let o = sr * 0.22;
            self.push(Op3::Ellipse {
                cx: p[0] - o,
                cy: p[1] - o,
                rx: sr * 0.72,
                ry: sr * 0.72,
                rot: 0.0,
                fill: tone(col, 1.05),
                stroke: None,
            });
            self.push(Op3::Ellipse {
                cx: p[0] - sr * 0.34,
                cy: p[1] - sr * 0.38,
                rx: sr * 0.26,
                ry: sr * 0.2,
                rot: -0.6,
                fill: [255, 255, 255, (110.0 * self.lt.spec / 0.6) as u8],
                stroke: None,
            });
        }
    }

    /// Text lipit de un plan: `map` duce coordonate de plan în lume.
    fn text_on(
        &mut self,
        map: &dyn Fn(f32, f32) -> V3,
        x: f32,
        y: f32,
        s: &str,
        size: f32,
        color: [u8; 4],
        bold: bool,
        align: u8,
    ) {
        if s.is_empty() || size <= 0.0 {
            return;
        }
        let st = (size * 0.5).max(1.0);
        let (p0, pu, pv) = (
            self.pr.project(map(x, y)),
            self.pr.project(map(x + st, y)),
            self.pr.project(map(x, y + st)),
        );
        let (Some(p0), Some(pu), Some(pv)) = (p0, pu, pv) else {
            return;
        };
        let (mut a, mut b) = ((pu[0] - p0[0]) / st, (pu[1] - p0[1]) / st);
        let (mut c, mut d) = ((pv[0] - p0[0]) / st, (pv[1] - p0[1]) / st);
        if a * d - b * c <= 1e-9 {
            return; // văzut pe dos (oglindit): nu se desenează
        }
        let mut al = align;
        if a < -1e-4 {
            // întoarce textul cu fața spre cameră (rotație 180° în jurul ancorei)
            (a, b, c, d) = (-a, -b, -c, -d);
            al = match align {
                0 => 2,
                2 => 0,
                o => o,
            };
        }
        let rot = b.atan2(a);
        let sx = (a * a + b * b).sqrt();
        let (sr, cr) = rot.sin_cos();
        let c2 = c * cr + d * sr;
        let d2 = -c * sr + d * cr;
        let dd = d2.max(0.12 * sx).max(1e-4);
        let ps = size * dd;
        if ps < 2.5
            || p0[0] < -80.0
            || p0[1] < -80.0
            || p0[0] > self.vp.0 + 80.0
            || p0[1] > self.vp.1 + 80.0
        {
            return;
        }
        self.push(Op3::Text {
            x: p0[0],
            y: p0[1],
            s: s.to_string(),
            size: ps,
            color,
            bold,
            align: al,
            rot,
            skew: [c2 / dd, sx / dd],
        });
    }

    fn text_flat(
        &mut self,
        x: f32,
        y: f32,
        z: f32,
        s: &str,
        size: f32,
        color: [u8; 4],
        bold: bool,
        align: u8,
    ) {
        self.text_on(&|u, v| v3(u, v, z), x, y, s, size, color, bold, align);
    }

    fn pips(
        &mut self,
        map: &dyn Fn(f32, f32) -> V3,
        n: u8,
        u0: f32,
        v0: f32,
        su: f32,
        sv: f32,
        rad: f32,
        col: [u8; 4],
    ) {
        const P: [[(f32, f32); 6]; 6] = [
            [(0.5, 0.5), (0., 0.), (0., 0.), (0., 0.), (0., 0.), (0., 0.)],
            [
                (0.27, 0.27),
                (0.73, 0.73),
                (0., 0.),
                (0., 0.),
                (0., 0.),
                (0., 0.),
            ],
            [
                (0.25, 0.25),
                (0.5, 0.5),
                (0.75, 0.75),
                (0., 0.),
                (0., 0.),
                (0., 0.),
            ],
            [
                (0.27, 0.27),
                (0.73, 0.27),
                (0.27, 0.73),
                (0.73, 0.73),
                (0., 0.),
                (0., 0.),
            ],
            [
                (0.27, 0.27),
                (0.73, 0.27),
                (0.5, 0.5),
                (0.27, 0.73),
                (0.73, 0.73),
                (0., 0.),
            ],
            [
                (0.27, 0.25),
                (0.73, 0.25),
                (0.27, 0.5),
                (0.73, 0.5),
                (0.27, 0.75),
                (0.73, 0.75),
            ],
        ];
        if n == 0 || n > 6 {
            return;
        }
        let m = if self.lod >= 2 { 8 } else { 6 };
        for i in 0..n as usize {
            let (px, py) = P[n as usize - 1][i];
            let (cu, cv) = (u0 + px * su, v0 + py * sv);
            let pts: Vec<V3> = (0..m)
                .map(|k| {
                    let a = std::f32::consts::TAU * k as f32 / m as f32;
                    map(cu + rad * a.cos(), cv + rad * a.sin())
                })
                .collect();
            self.poly3(&pts, col, None);
        }
    }

    // ───── primitive ─────

    fn prism_prim(
        &mut self,
        foot: &[[f32; 2]],
        z0: f32,
        th: f32,
        fill: [u8; 4],
        stroke: &Option<Stroke>,
        shadow: f32,
    ) {
        if foot.len() < 3 {
            return;
        }
        if shadow > 0.0 {
            self.shadow(foot, z0, th + shadow * 0.5);
        }
        let (sides, top) = prism(foot, z0, z0 + th);
        let c = top.centre();
        let sp = self.stroke_px(stroke, c);
        self.solid(&sides, &top, tone(fill, 0.8), fill, sp);
    }

    fn token(
        &mut self,
        x: f32,
        y: f32,
        r: f32,
        shape: TokenShape,
        color: Color,
        glyph: &str,
        st: State,
        z0: f32,
        lift: f32,
    ) {
        let col = self.dimmed(c4(color), st);
        let zb = z0 + lift;
        let h = token_height(shape, r);
        self.ring_circle(x, y, z0, r, st);
        self.shadow(&circle_pts(x, y, r, 10), z0, h + lift);
        let edge = Some((tone(col, 0.45), 1.0f32));
        let glyph_col = if lum(col) > 140.0 {
            [30, 24, 16, 255]
        } else {
            [250, 244, 230, 255]
        };
        match shape {
            TokenShape::Disc => {
                self.cyl(x, y, zb, zb + h, r, col, col, edge, true);
                self.glyph_top(x, y, zb + h, r, glyph, glyph_col);
            }
            TokenShape::Piece => {
                self.cyl(x, y, zb, zb + h * 0.3, r, col, col, edge, true);
                self.cyl(x, y, zb + h * 0.3, zb + h, r * 0.72, col, col, edge, true);
                self.glyph_top(x, y, zb + h, r * 0.72, glyph, glyph_col);
            }
            TokenShape::Meeple => {
                self.cyl(x, y, zb, zb + h * 0.22, r * 0.85, col, col, edge, false);
                self.cyl(
                    x,
                    y,
                    zb + h * 0.22,
                    zb + h * 0.7,
                    r * 0.55,
                    col,
                    col,
                    edge,
                    true,
                );
                self.sphere(x, y, zb + h * 0.82, r * 0.42, col);
            }
            TokenShape::Cube => {
                let foot = rrect_pts(x - r * 0.85, y - r * 0.85, r * 1.7, r * 1.7, r * 0.18, 2);
                let (sides, top) = prism(&foot, zb, zb + h);
                self.solid(&sides, &top, col, col, edge);
                self.glyph_top(x, y, zb + h, r * 0.8, glyph, glyph_col);
            }
            TokenShape::Hex | TokenShape::Diamond | TokenShape::Star(_) | TokenShape::Tri => {
                let foot: Vec<[f32; 2]> = match shape {
                    TokenShape::Hex => circle_pts(x, y, r, 6),
                    TokenShape::Diamond => {
                        vec![[x, y - r], [x + r * 0.75, y], [x, y + r], [x - r * 0.75, y]]
                    }
                    TokenShape::Tri => (0..3)
                        .map(|i| {
                            let a = std::f32::consts::TAU * i as f32 / 3.0
                                - std::f32::consts::FRAC_PI_2;
                            [x + r * a.cos(), y + r * a.sin()]
                        })
                        .collect(),
                    TokenShape::Star(n) => {
                        let n = n.clamp(3, 12) as usize;
                        (0..2 * n)
                            .map(|i| {
                                let a = std::f32::consts::PI * i as f32 / n as f32
                                    - std::f32::consts::FRAC_PI_2;
                                let rr = if i % 2 == 0 { r } else { r * 0.45 };
                                [x + rr * a.cos(), y + rr * a.sin()]
                            })
                            .collect()
                    }
                    _ => unreachable!(),
                };
                let (sides, top) = prism(&foot, zb, zb + h);
                self.solid(&sides, &top, col, col, edge);
                self.glyph_top(x, y, zb + h, r * 0.8, glyph, glyph_col);
            }
        }
    }

    fn glyph_top(&mut self, x: f32, y: f32, z: f32, r: f32, glyph: &str, col: [u8; 4]) {
        if glyph.is_empty() || self.pr.eye.z <= z {
            return;
        }
        let n = glyph.chars().count().max(1) as f32;
        let size = (r * 1.15).min(r * 2.0 / (n * 0.62)).max(r * 0.5);
        self.text_flat(x, y, z + 0.05, glyph, size, col, true, 1);
    }

    fn card(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        face: &CardFace,
        st: State,
        z0: f32,
        lift: f32,
    ) {
        let zb = z0 + lift;
        let th = 0.7;
        let tilt = match st {
            State::Selected => 0.16,
            State::Hint => 0.04 + 0.02 * (self.time * 2.4 + x * 0.07).sin(),
            _ => 0.0,
        };
        self.ring_rect(x, y, w, h, z0, st);
        let foot = rrect_pts(x, y, w, h, w.min(h) * 0.1, 2);
        self.shadow(&foot, z0, th + lift + 1.0);
        let pivot = v3(x + w * 0.5, y + h * 0.5, zb);
        let (mut sides, mut top) = prism(&foot, zb, zb + th);
        for f in sides.iter_mut().chain(std::iter::once(&mut top)) {
            for p in f.pts.iter_mut() {
                *p = rot_x(*p, pivot, tilt);
            }
            f.n = rot_x_dir(f.n, tilt);
        }
        let ztop = zb + th;
        let map = move |u: f32, v: f32| rot_x(v3(u, v, ztop + 0.03), pivot, tilt);
        let back = matches!(face, CardFace::Back);
        let top_col = if back {
            [64, 28, 24, 255]
        } else {
            [250, 244, 230, 255]
        };
        let top_col = self.dimmed(top_col, st);
        let edge = Some(([140, 120, 90, 255], 0.8));
        self.solid(&sides, &top, [214, 204, 182, 255], top_col, edge);
        if top.n.dot(self.pr.eye.sub(top.centre())) <= 0.0 {
            return;
        }
        let ink = [34, 28, 18, 255];
        match face {
            CardFace::Back => {
                if self.lod >= 1 {
                    let m = w * 0.08;
                    let ins = rrect_pts(x + m, y + m, w - 2.0 * m, h - 2.0 * m, w * 0.07, 2);
                    let p3: Vec<V3> = ins.iter().map(|p| map(p[0], p[1])).collect();
                    let k = self.lt.shade(top.n);
                    self.poly3(
                        &p3,
                        tone([132, 52, 42, 255], k),
                        Some(([232, 180, 90, 255], 1.0)),
                    );
                    let d = [
                        [x + w * 0.5, y + h * 0.5 - w * 0.2],
                        [x + w * 0.5 + w * 0.2, y + h * 0.5],
                        [x + w * 0.5, y + h * 0.5 + w * 0.2],
                        [x + w * 0.5 - w * 0.2, y + h * 0.5],
                    ];
                    let p3: Vec<V3> = d.iter().map(|p| map(p[0], p[1])).collect();
                    self.poly3(&p3, [232, 180, 90, 255], None);
                }
            }
            CardFace::Std(c) => {
                let red = matches!(
                    c.suit,
                    Some(crate::cards::Suit::Hearts)
                        | Some(crate::cards::Suit::Diamonds)
                        | Some(crate::cards::Suit::Coins)
                );
                let col = if red { [178, 38, 30, 255] } else { ink };
                let lab = c.label();
                let sym = match c.suit {
                    Some(crate::cards::Suit::Hearts) => "\u{2665}",
                    Some(crate::cards::Suit::Diamonds) => "\u{2666}",
                    Some(crate::cards::Suit::Clubs) => "\u{2663}",
                    Some(crate::cards::Suit::Spades) => "\u{2660}",
                    Some(crate::cards::Suit::Coins) => "\u{25CF}",
                    Some(crate::cards::Suit::Cups) => "U",
                    Some(crate::cards::Suit::Swords) => "\u{2020}",
                    Some(crate::cards::Suit::Batons) => "|",
                    None => "",
                };
                self.text_on(
                    &map,
                    x + w * 0.14,
                    y + h * 0.13,
                    &lab,
                    w * 0.3,
                    col,
                    true,
                    0,
                );
                self.text_on(
                    &map,
                    x + w * 0.5,
                    y + h * 0.55,
                    sym,
                    w * 0.55,
                    col,
                    false,
                    1,
                );
            }
            CardFace::Generic { text, tint } => {
                let th2 = Theme::light();
                let tc = c4(th2.tint(*tint as usize));
                let band = rrect_pts(x + w * 0.08, y + w * 0.08, w * 0.84, h * 0.22, w * 0.06, 2);
                let p3: Vec<V3> = band.iter().map(|p| map(p[0], p[1])).collect();
                let k = self.lt.shade(top.n);
                self.poly3(&p3, tone(tc, k), None);
                let n = text.chars().count().max(1) as f32;
                let fs = (w * 0.34).min(w * 0.84 / (n * 0.6));
                self.text_on(&map, x + w * 0.5, y + h * 0.55, text, fs, ink, true, 1);
            }
        }
    }

    fn die(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        value: u8,
        st: State,
        tint: Color,
        z0: f32,
        lift: f32,
    ) {
        let zb = z0 + lift;
        let col = self.dimmed(mix([255, 252, 244, 255], c4(tint), 0.3), st);
        self.ring_rect(x, y, size, size, z0, st);
        let foot = rrect_pts(x, y, size, size, size * 0.12, 2);
        self.shadow(&foot, z0, size + lift);
        let (sides, top) = prism(&foot, zb, zb + size);
        self.solid(&sides, &top, col, col, Some(([80, 60, 30, 200], 0.8)));
        if self.lod == 0 {
            return;
        }
        let ink = [30, 24, 16, 255];
        let ztop = zb + size;
        let eye = self.pr.eye;
        if value == 0 || value > 6 {
            if eye.z > ztop {
                self.text_flat(
                    x + size * 0.5,
                    y + size * 0.5,
                    ztop + 0.05,
                    &value.to_string(),
                    size * 0.5,
                    ink,
                    true,
                    1,
                );
            }
            return;
        }
        if eye.z > ztop {
            let map = move |u: f32, v: f32| v3(u, v, ztop + 0.03);
            self.pips(&map, value, x, y, size, size, size * 0.085, ink);
        }
        let others: Vec<u8> = (1..=6).filter(|&f| f != value && f != 7 - value).collect();
        let (p, q) = (others[0], others[1]);
        let cyc = [p, q, 7 - p, 7 - q];
        // fețe: +y, +x, -y, -x
        let normals = [(0.0f32, 1.0f32), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)];
        let ctr = v3(x + size * 0.5, y + size * 0.5, zb + size * 0.5);
        for (i, (nx, ny)) in normals.iter().enumerate() {
            let (nx, ny) = (*nx, *ny);
            let n = v3(nx, ny, 0.0);
            if n.dot(eye.sub(ctr.add(n.mul(size * 0.5)))) <= 0.0 {
                continue;
            }
            let mapf = move |u: f32, v: f32| {
                let o = size * 0.5 + 0.03;
                v3(
                    ctr.x + nx * o + ny * (u - 0.5) * size,
                    ctr.y + ny * o - nx * (u - 0.5) * size,
                    zb + size - v * size,
                )
            };
            self.pips(&mapf, cyc[i], 0.0, 0.0, 1.0, 1.0, 0.085, ink);
        }
    }

    fn domino(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        a: u8,
        b: u8,
        st: State,
        z0: f32,
        lift: f32,
    ) {
        let zb = z0 + lift;
        let th = 1.0;
        self.ring_rect(x, y, w, h, z0, st);
        let foot = rrect_pts(x, y, w, h, w.min(h) * 0.2, 2);
        self.shadow(&foot, z0, th + lift + 1.0);
        let col = self.dimmed([246, 238, 216, 255], st);
        let (sides, top) = prism(&foot, zb, zb + th);
        self.solid(&sides, &top, col, col, Some(([138, 122, 88, 255], 1.0)));
        if self.lod == 0 || self.pr.eye.z <= zb + th {
            return;
        }
        let zt = zb + th + 0.03;
        let map = move |u: f32, v: f32| v3(u, v, zt);
        let ink = [30, 24, 16, 255];
        if h >= w {
            self.line_flat(
                x + w * 0.12,
                y + h * 0.5,
                x + w * 0.88,
                y + h * 0.5,
                1.0,
                [138, 122, 88, 255],
                zt,
            );
            let s = w.min(h * 0.5);
            self.pips(
                &map,
                a,
                x + (w - s) * 0.5,
                y,
                s,
                h * 0.5,
                s * 0.085 / 1.0,
                ink,
            );
            self.pips(
                &map,
                b,
                x + (w - s) * 0.5,
                y + h * 0.5,
                s,
                h * 0.5,
                s * 0.085,
                ink,
            );
        } else {
            self.line_flat(
                x + w * 0.5,
                y + h * 0.12,
                x + w * 0.5,
                y + h * 0.88,
                1.0,
                [138, 122, 88, 255],
                zt,
            );
            let s = h.min(w * 0.5);
            self.pips(&map, a, x, y + (h - s) * 0.5, w * 0.5, s, s * 0.085, ink);
            self.pips(
                &map,
                b,
                x + w * 0.5,
                y + (h - s) * 0.5,
                w * 0.5,
                s,
                s * 0.085,
                ink,
            );
        }
    }

    fn line_flat(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, col: [u8; 4], z: f32) {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-4 {
            return;
        }
        let hw = (w * 0.5).max(0.3);
        let (nx, ny) = (-dy / l * hw, dx / l * hw);
        self.flat(
            &[
                [x1 + nx, y1 + ny],
                [x2 + nx, y2 + ny],
                [x2 - nx, y2 - ny],
                [x1 - nx, y1 - ny],
            ],
            z,
            col,
            None,
        );
    }

    fn gauge(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        value: f32,
        max: f32,
        color: Color,
        label: &str,
        z0: f32,
    ) {
        let foot = rrect_pts(x, y, w, h, h * 0.3, 2);
        self.shadow(&foot, z0, 2.0);
        let (sides, top) = prism(&foot, z0, z0 + 1.0);
        let track = if self.dark {
            [40, 36, 30, 255]
        } else {
            [210, 200, 178, 255]
        };
        self.solid(&sides, &top, track, track, Some(([0, 0, 0, 70], 0.8)));
        let f = if max > 0.0 {
            (value / max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let top_z = z0 + 1.0;
        if f > 0.01 {
            let m = h * 0.14;
            let fw = ((w - 2.0 * m) * f).max(h * 0.2);
            let bar = rrect_pts(x + m, y + m, fw, h - 2.0 * m, h * 0.2, 2);
            let (s2, t2) = prism(&bar, top_z, top_z + 2.4);
            let c = c4(color);
            self.solid(&s2, &t2, c, c, Some((tone(c, 0.5), 0.8)));
        }
        if !label.is_empty() && self.pr.eye.z > top_z + 2.4 {
            let ink = c4(self.sc.marks[3]);
            self.text_flat(
                x + w * 0.5,
                y + h * 0.5,
                top_z + 2.5,
                label,
                (h * 0.62).min(16.0),
                ink,
                true,
                1,
            );
        }
    }

    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, fill: Paint, z0: f32) {
        let foot = rrect_pts(x, y, w, h, 12.0f32.min(w.min(h) * 0.3), 3);
        let col = paint4(fill);
        let col = [col[0], col[1], col[2], 255];
        self.shadow(&foot, z0, 6.0);
        let (sides, top) = prism(&foot, z0, z0 + 2.5);
        let edge = Some(([0, 0, 0, 60], 1.0f32));
        self.solid(&sides, &top, tone(col, 0.85), col, edge);
        if self.lod >= 1 && self.pr.eye.z > z0 + 2.5 {
            let m = 2.5;
            let ins = rrect_pts(
                x + m,
                y + m,
                (w - 2.0 * m).max(1.0),
                (h - 2.0 * m).max(1.0),
                10.0f32.min(w.min(h) * 0.3),
                3,
            );
            self.flat(
                &ins,
                z0 + 2.53,
                tone(col, 1.06 * self.lt.shade(v3(0.0, 0.0, 1.0))),
                Some(([255, 255, 255, 50], 1.0)),
            );
        }
        if !title.is_empty() && self.pr.eye.z > z0 + 2.5 {
            let ink = c4(self.sc.marks[3]);
            self.text_flat(x + 12.0, y + 16.0, z0 + 2.6, title, 13.0, ink, true, 0);
        }
    }

    fn table(&mut self) {
        let (w, h) = (self.sc.w, self.sc.h);
        let m = 0.1 * w.max(h);
        let foot = rect_pts(-m, -m, w + 2.0 * m, h + 2.0 * m);
        let wood = c4(self.pal.frame);
        let depth = 0.04 * w.max(h);
        let eye = self.pr.eye;
        // picioare
        let lw = 0.035 * w.max(h);
        let lh = 0.32 * w.max(h);
        let ins = m * 0.45;
        let corners = [
            (-m + ins, -m + ins),
            (w + m - ins - lw, -m + ins),
            (-m + ins, h + m - ins - lw),
            (w + m - ins - lw, h + m - ins - lw),
        ];
        let mut legs: Vec<(f32, Vec<Face>, Face)> = Vec::new();
        for (lx, ly) in corners {
            let (s, t) = prism(&rect_pts(lx, ly, lw, lw), -depth - lh, -depth);
            let d = v3(lx + lw * 0.5, ly + lw * 0.5, -depth - lh * 0.5)
                .sub(eye)
                .len();
            legs.push((d, s, t));
        }
        legs.sort_by(|a, b| b.0.total_cmp(&a.0));
        let legs_first = eye.z >= -depth;
        if legs_first {
            for (_, s, t) in &legs {
                self.solid(s, t, tone(wood, 0.8), tone(wood, 0.8), None);
            }
        }
        let (mut sides, top) = prism(&foot, -depth, 0.0);
        // fața de jos (se vede doar de dedesubt)
        let bottom = Face {
            pts: foot.iter().rev().map(|p| v3(p[0], p[1], -depth)).collect(),
            n: v3(0.0, 0.0, -1.0),
        };
        if eye.z < -depth {
            self.solid(
                &[],
                &bottom,
                wood,
                tone(wood, 0.7),
                Some((tone(wood, 0.4), 1.0)),
            );
        }
        let rim = tone(wood, 1.12);
        sides.retain(|f| f.n.dot(eye.sub(f.centre())) > 0.0);
        self.solid(&sides, &top, tone(wood, 1.0), rim, None);
        if !legs_first {
            for (_, s, t) in &legs {
                // văzute de jos: fața de jos a piciorului
                let bot = Face {
                    pts: t
                        .pts
                        .iter()
                        .rev()
                        .map(|p| v3(p.x, p.y, -depth - lh))
                        .collect(),
                    n: v3(0.0, 0.0, -1.0),
                };
                self.solid(s, &bot, tone(wood, 0.8), tone(wood, 0.6), None);
            }
        }
        if eye.z >= 0.5 {
            let cloth = paint4(self.sc.bg);
            let cloth = [cloth[0], cloth[1], cloth[2], 255];
            let (cs, ct) = prism(&rect_pts(0.0, 0.0, w, h), -0.01, 0.02);
            let _ = cs;
            let fill = tone(cloth, self.lt.shade(ct.n));
            self.poly3(&ct.pts, fill, Some((tone(wood, 0.6), 1.0)));
        }
    }

    fn visible(&self, inf: &Info, zmax: f32) -> bool {
        let (w, h) = self.vp;
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let pad = 24.0;
        for &(x, y) in &[
            (inf.bb[0], inf.bb[1]),
            (inf.bb[2], inf.bb[1]),
            (inf.bb[2], inf.bb[3]),
            (inf.bb[0], inf.bb[3]),
        ] {
            for z in [inf.z0, zmax] {
                match self.pr.project(v3(x, y, z)) {
                    Some(p) => {
                        x0 = x0.min(p[0]);
                        x1 = x1.max(p[0]);
                        y0 = y0.min(p[1]);
                        y1 = y1.max(p[1]);
                    }
                    None => return true,
                }
            }
        }
        !(x1 < -pad || y1 < -pad || x0 > w + pad || y0 > h + pad)
    }

    pub fn run(&mut self) {
        self.table();
        if self.pr.below_table() {
            return; // privit de sub masă: piesele sunt ascunse de blat
        }
        let sc = self.sc;
        let info = plan(sc);
        let eye = self.pr.eye;
        let mut order: Vec<(u32, i64, i32, usize)> = info
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let d = v3(f.cx, f.cy, f.z0).sub(eye).len();
                (f.level, (d * 2.0) as i64, (f.z0 * 100.0) as i32, i)
            })
            .collect();
        // înapoi → înainte: nivel crescător, apoi distanța descrescătoare, apoi z crescător
        order.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(b.1.cmp(&a.1))
                .then(a.2.cmp(&b.2))
                .then(a.3.cmp(&b.3))
        });
        for (_, _, _, i) in order {
            if self.out.len() >= MAX_OPS {
                break;
            }
            let inf = &info[i];
            let (p, z0) = (&sc.items[i], inf.z0);
            let lift = match p {
                Prim::Token { state, x, y, r, .. } => lift_of(*state, *x, *y, *r * 2.0, self.time),
                Prim::Card { state, x, y, w, .. } => lift_of(*state, *x, *y, *w, self.time) * 1.3,
                Prim::Die {
                    state, x, y, size, ..
                } => lift_of(*state, *x, *y, *size, self.time),
                Prim::Domino { state, x, y, w, .. } => lift_of(*state, *x, *y, *w, self.time),
                _ => 0.0,
            };
            if !self.visible(inf, z0 + inf.th + lift + 6.0) {
                continue;
            }
            match p {
                Prim::Rect {
                    x,
                    y,
                    w,
                    h,
                    r,
                    fill,
                    stroke,
                    shadow,
                } => {
                    let foot = rrect_pts(*x, *y, *w, *h, *r, 3);
                    let f = paint4(*fill);
                    if inf.decal {
                        if f[3] > 0 || stroke.is_some() {
                            let sp = self.stroke_px(stroke, v3(inf.cx, inf.cy, z0));
                            self.flat(&foot, z0 + 0.05, f, sp);
                        }
                    } else {
                        self.prism_prim(&foot, z0, inf.th, f, stroke, *shadow);
                    }
                }
                Prim::Circle {
                    x,
                    y,
                    r,
                    fill,
                    stroke,
                    shadow,
                } => {
                    let f = paint4(*fill);
                    if inf.decal {
                        if let Some((sx, sy, rx, ry, rot)) =
                            circle_ellipse(&self.pr, *x, *y, z0 + 0.05, *r)
                        {
                            let sp = self.stroke_px(stroke, v3(*x, *y, z0));
                            self.push(Op3::Ellipse {
                                cx: sx,
                                cy: sy,
                                rx,
                                ry,
                                rot,
                                fill: f,
                                stroke: sp,
                            });
                        }
                    } else {
                        if *shadow > 0.0 {
                            self.shadow(&circle_pts(*x, *y, *r, 10), z0, inf.th + shadow * 0.5);
                        }
                        let sp = self.stroke_px(stroke, v3(*x, *y, z0 + inf.th));
                        self.cyl(*x, *y, z0, z0 + inf.th, *r, f, tone(f, 0.8), sp, false);
                    }
                }
                Prim::Poly {
                    pts,
                    fill,
                    stroke,
                    shadow,
                } => {
                    let foot: Vec<[f32; 2]> = pts.iter().map(|p| [p.0, p.1]).collect();
                    let f = paint4(*fill);
                    if inf.decal {
                        if f[3] > 0 || stroke.is_some() {
                            let sp = self.stroke_px(stroke, v3(inf.cx, inf.cy, z0));
                            self.flat(&foot, z0 + 0.05, f, sp);
                        }
                    } else {
                        self.prism_prim(&foot, z0, inf.th, f, stroke, *shadow);
                    }
                }
                Prim::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    w,
                    color,
                    dash,
                } => {
                    let c = c4(*color);
                    let ww = (*w).max(0.8);
                    if *dash {
                        let (dx, dy) = (x2 - x1, y2 - y1);
                        let l = (dx * dx + dy * dy).sqrt();
                        let step = (ww * 3.5).max(4.0);
                        let n = ((l / step) as usize).min(24);
                        for k in 0..=n {
                            let t0 = k as f32 * step / l.max(1e-3);
                            let t1 = ((k as f32 + 0.6) * step / l.max(1e-3)).min(1.0);
                            if t0 < 1.0 {
                                self.line_flat(
                                    x1 + dx * t0,
                                    y1 + dy * t0,
                                    x1 + dx * t1,
                                    y1 + dy * t1,
                                    ww,
                                    c,
                                    z0 + 0.06,
                                );
                            }
                        }
                    } else {
                        self.line_flat(*x1, *y1, *x2, *y2, ww, c, z0 + 0.06);
                    }
                }
                Prim::Text {
                    x,
                    y,
                    s,
                    size,
                    color,
                    align,
                    bold,
                    ..
                } => {
                    let al = match align {
                        Align::Left => 0,
                        Align::Center => 1,
                        Align::Right => 2,
                    };
                    self.text_flat(*x, *y, z0 + 0.1, s, *size, c4(*color), *bold, al);
                }
                Prim::Card {
                    x,
                    y,
                    w,
                    h,
                    face,
                    state,
                } => self.card(*x, *y, *w, *h, face, *state, z0, lift),
                Prim::Die {
                    x,
                    y,
                    size,
                    value,
                    state,
                    tint,
                } => self.die(*x, *y, *size, *value, *state, *tint, z0, lift),
                Prim::Domino {
                    x,
                    y,
                    w,
                    h,
                    a,
                    b,
                    state,
                } => self.domino(*x, *y, *w, *h, *a, *b, *state, z0, lift),
                Prim::Token {
                    x,
                    y,
                    r,
                    shape,
                    color,
                    glyph,
                    state,
                } => self.token(*x, *y, *r, *shape, *color, glyph, *state, z0, lift),
                Prim::Gauge {
                    x,
                    y,
                    w,
                    h,
                    value,
                    max,
                    color,
                    label,
                } => self.gauge(*x, *y, *w, *h, *value, *max, *color, label, z0),
                Prim::Panel {
                    x,
                    y,
                    w,
                    h,
                    title,
                    fill,
                } => self.panel(*x, *y, *w, *h, title, *fill, z0),
            }
        }
    }
}

pub fn lower(sc: &Scene, pr: Proj, vp: (f32, f32), time: f32, dark: bool) -> Frame3 {
    let mut lw = Lower::new(sc, pr, vp, time, dark);
    lw.run();
    let bg = lw.room();
    let mut ops = std::mem::take(&mut lw.out);
    ops.retain(op_finite);
    Frame3 {
        w: vp.0,
        h: vp.1,
        ops,
        bg,
    }
}

fn op_finite(o: &Op3) -> bool {
    let ok = |v: f32| v.is_finite() && v.abs() < 1.0e7;
    match o {
        Op3::Poly { pts, stroke, .. } => {
            pts.len() >= 3
                && pts.iter().all(|p| ok(p[0]) && ok(p[1]))
                && stroke.is_none_or(|s| ok(s.1))
        }
        Op3::Ellipse {
            cx,
            cy,
            rx,
            ry,
            rot,
            stroke,
            ..
        } => ok(*cx) && ok(*cy) && ok(*rx) && ok(*ry) && ok(*rot) && stroke.is_none_or(|s| ok(s.1)),
        Op3::Text {
            x,
            y,
            size,
            rot,
            skew,
            ..
        } => ok(*x) && ok(*y) && ok(*size) && ok(*rot) && ok(skew[0]) && ok(skew[1]),
        Op3::Shadow { pts, blur, .. } => {
            pts.len() >= 3 && pts.iter().all(|p| ok(p[0]) && ok(p[1])) && ok(*blur)
        }
    }
}
