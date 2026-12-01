//! Backend egui pentru `polytabletop_scene::Scene`: desenează primitivele cu `Painter`
//! și întoarce zona clicabilă apăsată. Aceleași primitive ca în canvas-ul din browser.

use crate::cards::{self, CardState};
use crate::cards_flat::{self, Ring};
use eframe::egui::{
    self, epaint::Vertex, Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke,
    StrokeKind, Vec2,
};
use polytabletop_scene as sc;
use polytabletop_scene::{Align, CardFace, Paint, Prim, Scene, State, TokenShape};

fn c32(c: sc::Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.0, c.1, c.2, c.3)
}

fn lerp(a: sc::Color, b: sc::Color, t: f32) -> Color32 {
    c32(a.mix(b, t.clamp(0.0, 1.0)))
}

fn state_of(s: State) -> CardState {
    match s {
        State::Normal => CardState::Normal,
        State::Hint | State::Last => CardState::Hover,
        State::Selected => CardState::Selected,
        State::Dim => CardState::Disabled,
    }
}

/// Starea cărții plate: doar „estompat” schimbă corpul; inelul vine separat din `Ring`.
fn flat_cs(s: State) -> CardState {
    if s == State::Dim {
        CardState::Disabled
    } else {
        CardState::Normal
    }
}

/// Contur rotunjit ca listă de puncte (sensul acelor de ceasornic).
fn round_outline(r: Rect, rad: f32) -> Vec<Pos2> {
    let rad = rad.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    if rad < 0.5 {
        return vec![
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ];
    }
    let mut v = Vec::new();
    let corners = [
        (Pos2::new(r.right() - rad, r.top() + rad), -90.0_f32),
        (Pos2::new(r.right() - rad, r.bottom() - rad), 0.0),
        (Pos2::new(r.left() + rad, r.bottom() - rad), 90.0),
        (Pos2::new(r.left() + rad, r.top() + rad), 180.0),
    ];
    for (c, a0) in corners {
        for k in 0..=5 {
            let a = (a0 + 90.0 * k as f32 / 5.0).to_radians();
            v.push(Pos2::new(c.x + a.cos() * rad, c.y + a.sin() * rad));
        }
    }
    v
}

/// Umple un poligon stelat față de `center` cu culori pe vârfuri (gradient).
fn fan(p: &Painter, center: Pos2, pts: &[Pos2], col: impl Fn(Pos2) -> Color32) {
    let mut m = Mesh::default();
    m.vertices.push(Vertex {
        pos: center,
        uv: egui::epaint::WHITE_UV,
        color: col(center),
    });
    for q in pts {
        m.vertices.push(Vertex {
            pos: *q,
            uv: egui::epaint::WHITE_UV,
            color: col(*q),
        });
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % n]);
    }
    p.add(Shape::mesh(m));
}

fn shadow(p: &Painter, r: Rect, rad: f32, sh: f32) {
    if sh <= 0.0 {
        return;
    }
    for i in 0..4 {
        let g = i as f32 / 3.0;
        p.rect_filled(
            r.expand(sh * 0.35 * (1.0 - g))
                .translate(Vec2::new(0.0, sh * 0.35)),
            rad + sh * 0.3 * (1.0 - g),
            Color32::from_black_alpha(9),
        );
    }
}

fn fill_round(p: &Painter, r: Rect, rad: f32, fill: &Paint) {
    match *fill {
        Paint::None => {}
        Paint::Solid(c) => {
            p.rect_filled(r, rad, c32(c));
        }
        Paint::VGrad(a, b) => {
            let pts = round_outline(r, rad);
            let (t, h) = (r.top(), r.height().max(1.0));
            fan(p, r.center(), &pts, |q| lerp(a, b, (q.y - t) / h));
        }
        Paint::Radial(a, b) => {
            let pts = round_outline(r, rad);
            let c = r.left_top() + Vec2::new(r.width() * 0.36, r.height() * 0.3);
            let rr = r.width().max(r.height()) * 0.75;
            fan(p, r.center(), &pts, |q| lerp(a, b, (q - c).length() / rr));
        }
    }
}

fn pt(o: Pos2, x: f32, y: f32) -> Pos2 {
    Pos2::new(o.x + x, o.y + y)
}

#[allow(clippy::too_many_arguments)]
fn draw_token(
    p: &Painter,
    c: Pos2,
    r: f32,
    shape: TokenShape,
    color: Color32,
    glyph: &str,
    st: State,
    mk: &[sc::Color; 5],
    flat: bool,
) {
    let edge = Color32::from_black_alpha(120);
    let poly = |pts: Vec<Pos2>| {
        fan(p, c, &pts, |q| {
            let d = ((q.x - c.x) * -0.5 + (q.y - c.y) * -0.7) / r.max(1.0);
            let k = d.clamp(-1.0, 1.0);
            if k > 0.0 {
                color.lerp_to_gamma(Color32::WHITE, k * 0.35)
            } else {
                color.lerp_to_gamma(Color32::BLACK, -k * 0.3)
            }
        });
        p.add(Shape::closed_line(
            pts,
            Stroke::new((r * 0.07).max(1.0), edge),
        ));
    };
    let lum0 = color.r() as f32 * 0.3 + color.g() as f32 * 0.59 + color.b() as f32 * 0.11;
    let flat_edge = if lum0 > 150.0 {
        Color32::from_rgb(0x23, 0x1c, 0x12)
    } else {
        Color32::from_rgb(0xfb, 0xf3, 0xe2)
    };
    let flat_w = (r * 0.14).max(2.0);
    match shape {
        _ if flat => {
            // planșa plată: culoare plină + contur gros, fără umbră / luciu
            let body: Vec<Pos2> = match shape {
                TokenShape::Hex => (0..6)
                    .map(|i| {
                        let a = (60.0 * i as f32 - 30.0).to_radians();
                        pt(c, a.cos() * r, a.sin() * r)
                    })
                    .collect(),
                TokenShape::Diamond => vec![
                    pt(c, 0.0, -r),
                    pt(c, r * 0.72, 0.0),
                    pt(c, 0.0, r),
                    pt(c, -r * 0.72, 0.0),
                ],
                TokenShape::Tri => vec![
                    pt(c, 0.0, -r),
                    pt(c, r * 0.95, r * 0.8),
                    pt(c, -r * 0.95, r * 0.8),
                ],
                TokenShape::Star(n) => {
                    let n = n.max(3) as usize;
                    (0..n * 2)
                        .map(|i| {
                            let a = -std::f32::consts::FRAC_PI_2
                                + i as f32 * std::f32::consts::PI / n as f32;
                            let rad = if i % 2 == 1 { r * 0.45 } else { r };
                            pt(c, a.cos() * rad, a.sin() * rad)
                        })
                        .collect()
                }
                _ => Vec::new(),
            };
            if body.is_empty() {
                if shape == TokenShape::Cube {
                    let rc = Rect::from_center_size(c, Vec2::splat(r * 1.7));
                    p.rect_filled(rc, r * 0.2, color);
                    p.rect_stroke(
                        rc,
                        r * 0.2,
                        Stroke::new(flat_w, flat_edge),
                        StrokeKind::Inside,
                    );
                } else {
                    p.circle_filled(c, r, color);
                    p.circle_stroke(c, r, Stroke::new(flat_w, flat_edge));
                }
            } else {
                fan(p, c, &body, |_| color);
                p.add(Shape::closed_line(body, Stroke::new(flat_w, flat_edge)));
            }
        }
        TokenShape::Disc | TokenShape::Piece | TokenShape::Meeple => {
            // umbră + corp + luciu
            p.circle_filled(
                c + Vec2::new(0.0, r * 0.14),
                r,
                Color32::from_black_alpha(55),
            );
            p.circle_filled(c, r, color.lerp_to_gamma(Color32::BLACK, 0.18));
            p.circle_filled(c - Vec2::new(r * 0.04, r * 0.06), r * 0.9, color);
            p.circle_filled(
                c - Vec2::new(r * 0.28, r * 0.34),
                r * 0.42,
                Color32::from_white_alpha(46),
            );
            p.circle_stroke(c, r, Stroke::new((r * 0.07).max(1.0), edge));
            p.circle_stroke(
                c,
                r * 0.76,
                Stroke::new((r * 0.05).max(1.0), Color32::from_white_alpha(70)),
            );
        }
        TokenShape::Cube => {
            let rc = Rect::from_center_size(c, Vec2::splat(r * 1.7));
            shadow(p, rc, r * 0.3, r * 0.5);
            p.rect_filled(rc, r * 0.3, color);
            p.rect_filled(
                Rect::from_min_size(rc.min, Vec2::new(rc.width(), rc.height() * 0.45)),
                r * 0.3,
                Color32::from_white_alpha(40),
            );
            p.rect_stroke(
                rc,
                r * 0.3,
                Stroke::new((r * 0.07).max(1.0), edge),
                StrokeKind::Inside,
            );
        }
        TokenShape::Hex => poly(
            (0..6)
                .map(|i| {
                    let a = (60.0 * i as f32 - 30.0).to_radians();
                    pt(c, a.cos() * r, a.sin() * r)
                })
                .collect(),
        ),
        TokenShape::Diamond => poly(vec![
            pt(c, 0.0, -r),
            pt(c, r * 0.72, 0.0),
            pt(c, 0.0, r),
            pt(c, -r * 0.72, 0.0),
        ]),
        TokenShape::Tri => poly(vec![
            pt(c, 0.0, -r),
            pt(c, r * 0.95, r * 0.8),
            pt(c, -r * 0.95, r * 0.8),
        ]),
        TokenShape::Star(n) => {
            let n = n.max(3) as usize;
            poly(
                (0..n * 2)
                    .map(|i| {
                        let a = -std::f32::consts::FRAC_PI_2
                            + i as f32 * std::f32::consts::PI / n as f32;
                        let rad = if i % 2 == 1 { r * 0.45 } else { r };
                        pt(c, a.cos() * rad, a.sin() * rad)
                    })
                    .collect(),
            );
        }
    }
    if crate::access::get().patterns {
        crate::access::draw_pattern(p, c, r * 0.82, color);
    }
    if !glyph.is_empty() {
        let lum = color.r() as f32 * 0.3 + color.g() as f32 * 0.59 + color.b() as f32 * 0.11;
        let tc = if lum > 150.0 {
            Color32::from_rgb(0x23, 0x1c, 0x12)
        } else {
            Color32::from_rgb(0xfb, 0xf3, 0xe2)
        };
        let sz = r * if glyph.chars().count() > 1 {
            0.95
        } else {
            1.15
        };
        p.text(
            c,
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(sz),
            tc,
        );
    }
    match st {
        State::Hint => {
            p.circle_stroke(c, r + 3.0, Stroke::new(2.6, c32(mk[0])));
        }
        State::Selected => {
            p.circle_stroke(c, r + 3.5, Stroke::new(3.4, c32(mk[1])));
        }
        State::Last => {
            p.circle_stroke(c, r + 3.0, Stroke::new(2.6, c32(mk[2])));
        }
        _ => {}
    }
}

fn ring(p: &Painter, r: Rect, rad: f32, st: State, mk: &[sc::Color; 5]) {
    let (col, w, ex) = match st {
        State::Hint => (c32(mk[0]), 2.6, 1.5),
        State::Selected => (c32(mk[1]), 3.4, 2.0),
        State::Last => (c32(mk[2]), 2.6, 1.5),
        _ => return,
    };
    p.rect_stroke(
        r.expand(ex),
        rad + ex,
        Stroke::new(w, col),
        StrokeKind::Middle,
    );
}

/// Desenează scena în `origin` (colțul stânga-sus), cu scara 1 (lățimea scenei = lățimea disponibilă).
#[allow(dead_code)]
pub fn draw_scene(p: &Painter, origin: Pos2, s: &Scene, hover: Option<usize>) {
    draw_scene_ex(p, origin, s, hover, None)
}

/// Ca `draw_scene`, cu opacitate per primitivă (fade-in pentru obiecte noi).
pub fn draw_scene_ex(
    p: &Painter,
    origin: Pos2,
    s: &Scene,
    hover: Option<usize>,
    alphas: Option<&[f32]>,
) {
    let rect = Rect::from_min_size(origin, Vec2::new(s.w, s.h));
    fill_round(p, rect, 10.0, &s.bg);
    let at = |x: f32, y: f32| Pos2::new(origin.x + x, origin.y + y);
    let stroke_of = |st: &Option<sc::Stroke>| {
        st.map(|s| Stroke::new(s.w, c32(s.color)))
            .unwrap_or(Stroke::NONE)
    };
    let ppp = p.ctx().pixels_per_point();
    for (item_ix, it) in s.items.iter().enumerate() {
        let mut pp = p.clone();
        if let Some(a) = alphas.and_then(|a| a.get(item_ix)).filter(|a| **a < 0.999) {
            pp.multiply_opacity(*a);
        }
        let p = &pp;
        match it {
            Prim::Rect {
                x,
                y,
                w,
                h,
                r,
                fill,
                stroke,
                shadow: sh,
            } => {
                let rc = Rect::from_min_size(at(*x, *y), Vec2::new(*w, *h));
                shadow(p, rc, *r, *sh);
                fill_round(p, rc, *r, fill);
                if stroke.is_some() {
                    p.rect_stroke(rc, *r, stroke_of(stroke), StrokeKind::Inside);
                }
            }
            Prim::Circle {
                x,
                y,
                r,
                fill,
                stroke,
                shadow: sh,
            } => {
                let c = at(*x, *y);
                if *sh > 0.0 {
                    p.circle_filled(
                        c + Vec2::new(0.0, sh * 0.4),
                        *r + sh * 0.2,
                        Color32::from_black_alpha(30),
                    );
                }
                match *fill {
                    Paint::None => {}
                    Paint::Solid(col) => {
                        p.circle_filled(c, *r, c32(col));
                    }
                    Paint::VGrad(a, b) => {
                        p.circle_filled(c, *r, lerp(a, b, 0.55));
                        p.circle_filled(c - Vec2::new(0.0, r * 0.18), r * 0.78, lerp(a, b, 0.2));
                    }
                    Paint::Radial(a, b) => {
                        p.circle_filled(c, *r, c32(b));
                        p.circle_filled(
                            c - Vec2::new(r * 0.12, r * 0.12),
                            r * 0.8,
                            lerp(a, b, 0.5),
                        );
                        p.circle_filled(c - Vec2::new(r * 0.25, r * 0.28), r * 0.4, c32(a));
                    }
                }
                if stroke.is_some() {
                    p.circle_stroke(c, *r, stroke_of(stroke));
                }
            }
            Prim::Line {
                x1,
                y1,
                x2,
                y2,
                w,
                color,
                ..
            } => {
                p.line_segment([at(*x1, *y1), at(*x2, *y2)], Stroke::new(*w, c32(*color)));
            }
            Prim::Poly {
                pts, fill, stroke, ..
            } => {
                let v: Vec<Pos2> = pts.iter().map(|(x, y)| at(*x, *y)).collect();
                if v.len() >= 3 {
                    let n = v.len() as f32;
                    let ctr = Pos2::new(
                        v.iter().map(|q| q.x).sum::<f32>() / n,
                        v.iter().map(|q| q.y).sum::<f32>() / n,
                    );
                    let (t, bt) = (
                        v.iter().map(|q| q.y).fold(f32::MAX, f32::min),
                        v.iter().map(|q| q.y).fold(f32::MIN, f32::max),
                    );
                    match *fill {
                        Paint::None => {}
                        Paint::Solid(col) => fan(p, ctr, &v, |_| c32(col)),
                        Paint::VGrad(a, b) | Paint::Radial(a, b) => {
                            fan(p, ctr, &v, |q| lerp(a, b, (q.y - t) / (bt - t).max(1.0)))
                        }
                    }
                    if stroke.is_some() {
                        p.add(Shape::closed_line(v, stroke_of(stroke)));
                    }
                }
            }
            Prim::Text {
                x,
                y,
                s: txt,
                size,
                color,
                align,
                bold,
                mono,
            } => {
                let an = match align {
                    Align::Left => Align2::LEFT_CENTER,
                    Align::Center => Align2::CENTER_CENTER,
                    Align::Right => Align2::RIGHT_CENTER,
                };
                // text net: poziția se aliniază la pixelii fizici (HiDPI)
                let snap =
                    |q: Pos2| Pos2::new((q.x * ppp).round() / ppp, (q.y * ppp).round() / ppp);
                let f = if *mono {
                    FontId::monospace(*size)
                } else if *bold {
                    // pondere reală (Lora Medium încorporat), nu trecere dublă
                    FontId::new(*size, crate::theme::button_family())
                } else {
                    FontId::proportional(*size)
                };
                p.text(snap(at(*x, *y)), an, txt, f.clone(), c32(*color));
                if *bold && *mono {
                    // monospațiat: singurul fișier încorporat are o pondere → simulat
                    p.text(snap(at(*x + 0.6, *y)), an, txt, f, c32(*color));
                }
            }
            Prim::Card {
                x,
                y,
                w,
                h,
                face,
                state,
            } => {
                let rc = Rect::from_min_size(at(*x, *y), Vec2::new(*w, *h));
                if s.flat {
                    let cs = flat_cs(*state);
                    let rg = Ring::scene(*state, &s.marks);
                    match face {
                        CardFace::Std(card) => cards_flat::card(p, rc, card, cs, rg),
                        CardFace::Back => cards_flat::back(p, rc, cs, rg),
                        CardFace::Generic { text, tint } => {
                            cards_flat::generic(p, rc, text, *tint, cs, rg)
                        }
                    }
                    continue;
                }
                match face {
                    CardFace::Std(card) => cards::draw_card(p, rc, card, state_of(*state)),
                    CardFace::Back => cards::draw_back(p, rc, state_of(*state)),
                    CardFace::Generic { text, tint } => {
                        let th = sc::Theme::light();
                        shadow(p, rc, w * 0.1, 4.0);
                        p.rect_filled(rc, w * 0.1, Color32::from_rgb(0xfb, 0xf4, 0xe4));
                        p.rect_filled(
                            Rect::from_min_size(
                                rc.min + Vec2::splat(w * 0.08),
                                Vec2::new(w * 0.84, h * 0.22),
                            ),
                            w * 0.06,
                            c32(th.tint(*tint as usize)),
                        );
                        p.rect_stroke(
                            rc,
                            w * 0.1,
                            Stroke::new(1.0, Color32::from_rgb(0xb9, 0xa8, 0x8a)),
                            StrokeKind::Inside,
                        );
                        p.text(
                            rc.center() + Vec2::new(0.0, h * 0.12),
                            Align2::CENTER_CENTER,
                            text,
                            FontId::proportional((w * 0.34).min(20.0)),
                            Color32::from_rgb(0x1d, 0x17, 0x10),
                        );
                        ring(p, rc, w * 0.1, *state, &s.marks);
                    }
                }
            }
            Prim::Die {
                x,
                y,
                size,
                value,
                state,
                ..
            } => {
                let rc = Rect::from_min_size(at(*x, *y), Vec2::splat(*size));
                if s.flat {
                    cards_flat::die(
                        p,
                        rc,
                        *value,
                        flat_cs(*state),
                        Ring::scene(*state, &s.marks),
                    );
                } else {
                    cards::draw_die(p, rc, *value, state_of(*state));
                }
            }
            Prim::Domino {
                x,
                y,
                w,
                h,
                a,
                b,
                state,
            } => {
                let rc = Rect::from_min_size(at(*x, *y), Vec2::new(*w, *h));
                if s.flat {
                    cards_flat::domino(
                        p,
                        rc,
                        *a,
                        *b,
                        flat_cs(*state),
                        Ring::scene(*state, &s.marks),
                    );
                } else {
                    cards::draw_domino(p, rc, *a, *b, state_of(*state));
                }
            }
            Prim::Token {
                x,
                y,
                r,
                shape,
                color,
                glyph,
                state,
            } => {
                draw_token(
                    p,
                    at(*x, *y),
                    *r,
                    *shape,
                    c32(*color),
                    glyph,
                    *state,
                    &s.marks,
                    s.flat,
                );
            }
            Prim::Gauge {
                x,
                y,
                w,
                h,
                value,
                max,
                color,
                label,
            } => {
                let rc = Rect::from_min_size(at(*x, *y), Vec2::new(*w, *h));
                p.rect_filled(rc, h / 2.0, Color32::from_black_alpha(36));
                let f = if *max > 0.0 {
                    (value / max).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                if f > 0.0 {
                    let fr = Rect::from_min_size(rc.min, Vec2::new((w * f).max(*h), *h));
                    p.rect_filled(fr, h / 2.0, c32(*color));
                    p.rect_filled(
                        Rect::from_min_size(
                            fr.min + Vec2::splat(1.0),
                            Vec2::new(fr.width() - 2.0, h / 2.0 - 0.5),
                        ),
                        h / 4.0,
                        Color32::from_white_alpha(70),
                    );
                }
                if !label.is_empty() {
                    p.text(
                        rc.left_center() + Vec2::new(4.0, 0.0),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional((h * 0.9).max(9.0)),
                        c32(s.marks[3]),
                    );
                }
            }
            Prim::Panel {
                x,
                y,
                w,
                h,
                title,
                fill,
            } => {
                let rc = Rect::from_min_size(at(*x, *y), Vec2::new(*w, *h));
                shadow(p, rc, 12.0, 4.0);
                fill_round(p, rc, 12.0, fill);
                if !title.is_empty() {
                    p.text(
                        rc.left_top() + Vec2::new(12.0, 16.0),
                        Align2::LEFT_CENTER,
                        title,
                        FontId::proportional(13.0),
                        c32(s.marks[3]),
                    );
                }
            }
        }
    }
    if let Some(h) = hover.and_then(|i| s.hits.get(i)) {
        match h.shape {
            sc::Shape::Rect(x, y, w, hh) => {
                let rc = Rect::from_min_size(at(x, y), Vec2::new(w, hh));
                p.rect_filled(rc, 8.0, Color32::from_white_alpha(34));
                p.rect_stroke(
                    rc,
                    8.0,
                    Stroke::new(2.0, c32(s.marks[0])),
                    StrokeKind::Inside,
                );
            }
            sc::Shape::Circle(x, y, r) => {
                p.circle_filled(at(x, y), r, Color32::from_white_alpha(34));
                p.circle_stroke(at(x, y), r, Stroke::new(2.0, c32(s.marks[0])));
            }
        }
    }
}

fn zoom_id() -> egui::Id {
    egui::Id::NULL.with("scene2d-zoom")
}

/// Factorul de mărire al scenei 2D (1 = încadrată în lățime).
pub fn zoom(ctx: &egui::Context) -> f32 {
    ctx.data(|d| d.get_temp::<f32>(zoom_id()))
        .unwrap_or(1.0)
        .clamp(crate::layout::MIN_ZOOM, crate::layout::MAX_ZOOM)
}

pub fn set_zoom(ctx: &egui::Context, z: f32) {
    let z = if z.is_finite() { z } else { 1.0 };
    ctx.data_mut(|d| {
        d.insert_temp(
            zoom_id(),
            z.clamp(crate::layout::MIN_ZOOM, crate::layout::MAX_ZOOM),
        )
    });
}

/// Zona clicabilă sub `(x, y)` sau, pentru degete, cea mai apropiată la cel mult `slop` puncte.
pub fn hit_near(s: &Scene, x: f32, y: f32, slop: f32) -> Option<usize> {
    if let Some(i) = s.hit_at(x, y) {
        return Some(i);
    }
    if slop <= 0.0 {
        return None;
    }
    let dist = |sh: &sc::Shape| -> f32 {
        match *sh {
            sc::Shape::Rect(rx, ry, rw, rh) => {
                let dx = (rx - x).max(0.0).max(x - (rx + rw));
                let dy = (ry - y).max(0.0).max(y - (ry + rh));
                dx.hypot(dy)
            }
            sc::Shape::Circle(cx, cy, r) => ((cx - x).hypot(cy - y) - r).max(0.0),
        }
    };
    s.hits
        .iter()
        .enumerate()
        .map(|(i, h)| (i, dist(&h.shape)))
        .filter(|(_, d)| *d <= slop)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// Alocă spațiul scenei, o desenează și întoarce indicele zonei apăsate (dacă există).
/// Ciupirea (sau Ctrl + rotița) schimbă mărirea; defilarea o face zona de derulare din jur.
pub fn show(ui: &mut egui::Ui, s: &Scene, cursor: Option<usize>) -> Option<usize> {
    let (resp, painter) = ui.allocate_painter(Vec2::new(s.w, s.h), egui::Sense::click());
    let slop = crate::layout::hit_slop(crate::layout::touch_seen());
    let local = |q: Pos2| (q.x - resp.rect.min.x, q.y - resp.rect.min.y);
    let hover = resp.hover_pos().and_then(|q| {
        let (x, y) = local(q);
        hit_near(s, x, y, slop)
    });
    if resp.hovered() {
        let dz = ui.ctx().input(|i| i.zoom_delta());
        if dz.is_finite() && dz > 0.0 && (dz - 1.0).abs() > 1e-4 {
            crate::autofit::manual_zoom();
            set_zoom(ui.ctx(), zoom(ui.ctx()) * dz);
        }
    }
    let fr = crate::scene_fx::frame(ui.ctx(), resp.id, s);
    draw_scene_ex(&painter, resp.rect.min, &fr.scene, hover, Some(&fr.alphas));
    let pressed = if resp.is_pointer_button_down_on() {
        hover
    } else {
        None
    };
    crate::scene_fx::overlay(&painter, resp.rect.min, &fr, pressed);
    if let Some(h) = cursor.and_then(|i| s.hits.get(i)) {
        let o = resp.rect.min.to_vec2();
        let col = c32(s.marks[2]);
        match h.shape {
            polytabletop_scene::Shape::Rect(x, y, w, hh) => crate::access::cursor_ring(
                &painter,
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, hh)).translate(o),
                6.0,
                col,
            ),
            polytabletop_scene::Shape::Circle(x, y, r) => crate::access::cursor_ring(
                &painter,
                Rect::from_center_size(Pos2::new(x, y) + o, Vec2::splat(r * 2.0)),
                r,
                col,
            ),
        }
    }
    if hover.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        if let Some(q) = resp.interact_pointer_pos() {
            let (x, y) = local(q);
            return hit_near(s, x, y, slop);
        }
    }
    None
}
