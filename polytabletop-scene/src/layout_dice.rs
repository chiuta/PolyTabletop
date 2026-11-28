//! Jocuri cu zaruri: tavă de zaruri (postav + ramă de lemn, zaruri ținute ridicate), foaie de scor
//! cu rânduri clicabile (categoriile libere), butoane de „ține zarurile” cu zaruri mici, casete
//! numerotate (Închide cutia) și piste.
use crate::layout::{tw, Cv, M};
use crate::scene::*;
use std::collections::HashSet;

/// Foaia de scor extrasă din randare.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub cols: Vec<String>,
    pub rows: Vec<(String, Vec<Option<i32>>)>,
    /// randarea fără liniile foii
    pub rest: String,
}

fn cell(t: &str) -> Option<Option<i32>> {
    if t == "." || t == "·" || t == "-" {
        Some(None)
    } else {
        t.parse::<i32>().ok().map(Some)
    }
}

pub fn extract_sheet(render: &str) -> Option<Sheet> {
    let lines: Vec<&str> = render.lines().collect();
    let h = lines.iter().position(|l| {
        let t = l.trim().to_lowercase();
        t.starts_with("categori") && t.split_whitespace().count() >= 2
    })?;
    let cols: Vec<String> = lines[h]
        .split_whitespace()
        .skip(1)
        .map(|s| s.to_string())
        .collect();
    let nc = cols.len();
    let mut rows = vec![];
    let mut end = h + 1;
    while end < lines.len() {
        let toks: Vec<&str> = lines[end].split_whitespace().collect();
        if toks.len() != nc + 1 {
            break;
        }
        let vals: Option<Vec<Option<i32>>> = toks[1..].iter().map(|t| cell(t)).collect();
        match vals {
            Some(v) => rows.push((toks[0].to_string(), v)),
            None => break,
        }
        end += 1;
    }
    if rows.len() < 3 {
        return None;
    }
    let rest: Vec<&str> = lines[..h]
        .iter()
        .chain(lines[end..].iter())
        .copied()
        .collect();
    Some(Sheet {
        cols,
        rows,
        rest: rest.join("\n"),
    })
}

fn pretty(name: &str) -> String {
    let t = name.replace('-', " ");
    let mut c = t.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => t,
    }
}

fn col_label(c: &str) -> (String, Option<bool>) {
    let u = c.to_uppercase();
    if u.starts_with("J1") {
        ("J1".into(), Some(true))
    } else if u.starts_with("J2") {
        ("J2".into(), Some(false))
    } else {
        (c.to_string(), None)
    }
}

/// Foaie de scor: hârtie liniată, antet cu jucători, rânduri libere clicabile (`scor <nume>`).
pub fn sheet(cv: &mut Cv, sh: &Sheet, legal: &[String]) -> Vec<String> {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let mut handled = vec![];
    let full = cv.w - 2.0 * M;
    let w = full.min(520.0);
    let x0 = M + (full - w) / 2.0;
    let rh = if cv.w < 480.0 { 25.0 } else { 28.0 };
    let head = 34.0;
    let h = head + rh * sh.rows.len() as f32 + 10.0;
    let y0 = cv.y;
    let paper = if th.dark {
        Color::hex(0x2a2418)
    } else {
        Color::hex(0xfffaec)
    };
    cv.sc.push(Prim::Rect {
        x: x0,
        y: y0,
        w,
        h,
        r: 12.0,
        fill: Paint::VGrad(paper.lighten(0.04), paper.darken(0.05)),
        stroke: Some(Stroke {
            color: p.frame.a(160),
            w: 1.4,
        }),
        shadow: 8.0,
    });
    // margine roșie (ca foile de bloc)
    let namew = (w * 0.46).max(110.0);
    cv.sc.line(
        x0 + 10.0,
        y0 + 8.0,
        x0 + 10.0,
        y0 + h - 8.0,
        1.0,
        p.accent.a(110),
    );
    let ncol = sh.cols.len().max(1);
    let colw = (w - namew - 16.0) / ncol as f32;
    // antet
    for (i, c) in sh.cols.iter().enumerate() {
        let cx = x0 + namew + colw * (i as f32 + 0.5);
        let (lab, who) = col_label(c);
        let col = match who {
            Some(true) => th.p1,
            Some(false) => th.p2,
            None => p.accent,
        };
        let txt = if who.is_some() { th.ink } else { p.ink };
        let _ = txt;
        cv.sc.circle_s(
            cx - tw(&lab, 13.0) / 2.0 - 8.0,
            y0 + head / 2.0,
            6.0,
            Paint::Radial(col.lighten(0.3), col),
            Stroke {
                color: p.frame,
                w: 1.0,
            },
            0.0,
        );
        cv.sc.text(
            cx + 6.0,
            y0 + head / 2.0,
            &lab,
            13.0,
            p.ink,
            Align::Center,
            true,
        );
    }
    cv.sc.text(
        x0 + 20.0,
        y0 + head / 2.0,
        "Categorie",
        12.0,
        p.dim,
        Align::Left,
        true,
    );
    cv.sc.line(
        x0 + 10.0,
        y0 + head,
        x0 + w - 10.0,
        y0 + head,
        1.4,
        p.frame.a(160),
    );
    let upper = ["unu", "doi", "trei", "patru", "cinci", "sase", "șase"];
    for (i, (name, vals)) in sh.rows.iter().enumerate() {
        let y = y0 + head + i as f32 * rh;
        let mv = legal.iter().find(|m| {
            let w: Vec<&str> = m.split_whitespace().collect();
            w.len() == 2 && w[1] == name.as_str()
        });
        if i % 2 == 1 {
            cv.sc
                .rect(x0 + 11.0, y, w - 22.0, rh, 0.0, Paint::Solid(p.frame.a(22)));
        }
        if let Some(m) = mv {
            cv.sc.push(Prim::Rect {
                x: x0 + 12.0,
                y: y + 1.0,
                w: w - 24.0,
                h: rh - 2.0,
                r: 7.0,
                fill: Paint::Solid(th.hint.a(16)),
                stroke: Some(Stroke {
                    color: th.hint.a(150),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            cv.sc.hit(
                Shape::Rect(x0 + 12.0, y, w - 24.0, rh),
                "",
                Some(m.clone()),
                m.clone(),
            );
            handled.push(m.clone());
        }
        let is_up = upper.contains(&name.as_str());
        let dot = if is_up {
            Some(
                upper
                    .iter()
                    .position(|u| u == name)
                    .map(|k| (k % 6 + 1) as u8)
                    .unwrap_or(1),
            )
        } else {
            None
        };
        let nx = x0 + 22.0;
        if let Some(d) = dot {
            cv.sc.push(Prim::Die {
                x: nx,
                y: y + rh / 2.0 - 9.0,
                size: 18.0,
                value: d.clamp(1, 6),
                state: State::Normal,
                tint: Color::hex(0xe8dcc0),
            });
        }
        let lab = pretty(name);
        cv.sc.text(
            nx + if dot.is_some() { 26.0 } else { 0.0 },
            y + rh / 2.0 + 0.5,
            &lab,
            13.0,
            p.ink,
            Align::Left,
            mv.is_some(),
        );
        for (k, v) in vals.iter().enumerate() {
            let cx = x0 + namew + colw * (k as f32 + 0.5) + 6.0;
            match v {
                Some(n) => cv.sc.text(
                    cx,
                    y + rh / 2.0 + 0.5,
                    &n.to_string(),
                    15.0,
                    p.ink,
                    Align::Center,
                    true,
                ),
                None => cv
                    .sc
                    .circle(cx, y + rh / 2.0, 1.8, Paint::Solid(p.dim.a(150))),
            }
        }
        if name == "sase" || name == "șase" {
            cv.sc.line(
                x0 + 10.0,
                y + rh,
                x0 + w - 10.0,
                y + rh,
                1.6,
                p.frame.a(190),
            );
        }
    }
    // rânduri verticale între coloane
    for i in 0..ncol {
        let cx = x0 + namew + colw * i as f32;
        cv.sc.line(
            cx + 6.0,
            y0 + 6.0,
            cx + 6.0,
            y0 + h - 6.0,
            0.8,
            p.frame.a(70),
        );
    }
    cv.y += h + 10.0;
    handled
}

// ───────────────────────── tavă de zaruri ─────────────────────────

/// Tavă: postav verde cu ramă de lemn; zarurile (`kept` = ținute → ridicate cu inel auriu).
pub fn tray(cv: &mut Cv, label: &str, values: &[u8]) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let kept = {
        let l = label.to_lowercase();
        l.starts_with("ținut") || l.starts_with("tinut") || l.contains("păstrat")
    };
    let n = values.len().max(1);
    let size = (if cv.w < 440.0 { 40.0_f32 } else { 52.0 })
        .min(((cv.w - 2.0 * M - 40.0) / (n as f32 * 1.35)).max(26.0));
    let gap = size * 0.3;
    let per = (((cv.w - 2.0 * M - 36.0) / (size + gap)).floor() as usize).max(1);
    let rows = n.div_ceil(per);
    let in_w = per.min(n) as f32 * (size + gap) - gap;
    let tw_ = in_w + 36.0;
    let th_ = rows as f32 * (size + gap) + 26.0;
    let x0 = M;
    let y0 = cv.y + 14.0;
    let wood = th.wood_dark;
    let felt = if kept { Color::hex(0x6a4a1c) } else { th.felt };
    cv.sc.text(
        x0 + 4.0,
        cv.y + 6.0,
        if label.is_empty() { "Zaruri" } else { label },
        12.0,
        p.dim,
        Align::Left,
        true,
    );
    cv.sc.push(Prim::Rect {
        x: x0,
        y: y0,
        w: tw_,
        h: th_,
        r: 14.0,
        fill: Paint::VGrad(wood.lighten(0.12), wood.darken(0.2)),
        stroke: Some(Stroke {
            color: wood.darken(0.5),
            w: 1.5,
        }),
        shadow: 7.0,
    });
    cv.sc.push(Prim::Rect {
        x: x0 + 7.0,
        y: y0 + 7.0,
        w: tw_ - 14.0,
        h: th_ - 14.0,
        r: 9.0,
        fill: Paint::Radial(felt.lighten(0.15), felt.darken(0.2)),
        stroke: Some(Stroke {
            color: Color(0, 0, 0, 70),
            w: 1.0,
        }),
        shadow: 0.0,
    });
    for (i, &v) in values.iter().enumerate() {
        let (c, r) = (i % per, i / per);
        let x = x0 + 18.0 + c as f32 * (size + gap);
        let y = y0 + 13.0 + r as f32 * (size + gap);
        // umbră pe postav
        cv.sc.push(Prim::Circle {
            x: x + size / 2.0,
            y: y + size * 0.98,
            r: size * 0.42,
            fill: Paint::Solid(Color(0, 0, 0, 55)),
            stroke: None,
            shadow: 0.0,
        });
        let tint = Color::hex(0xece0c4);
        cv.sc.push(Prim::Die {
            x,
            y: if kept { y - 3.0 } else { y },
            size,
            value: v,
            state: if kept { State::Last } else { State::Normal },
            tint,
        });
    }
    cv.y = y0 + th_ + 10.0;
}

/// Un rând de jetoane „zar” (1..6) sub formă de zaruri, clicabile când jetonul e legal.
pub fn dice_tiles(cv: &mut Cv, label: &str, toks: &[String]) -> bool {
    if toks.is_empty()
        || !toks
            .iter()
            .all(|t| t.len() == 1 && ('1'..='6').contains(&t.chars().next().unwrap_or('x')))
    {
        return false;
    }
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    if !label.is_empty() {
        cv.sc
            .text(M + 4.0, cv.y + 8.0, label, 12.0, p.dim, Align::Left, true);
        cv.y += 18.0;
    }
    let size = 44.0;
    let mut x = M + 6.0;
    let mut y = cv.y;
    for (i, t) in toks.iter().enumerate() {
        if x + size > cv.w - M {
            x = M + 6.0;
            y += size + 10.0;
        }
        let v = t.parse::<u8>().unwrap_or(1);
        let st = if cv.cx.pick.iter().any(|q| q == t) {
            State::Selected
        } else if cv.cx.next.len() <= 30 && cv.cx.next.contains(t) && cv.cx.union.contains(t) {
            State::Hint
        } else {
            State::Normal
        };
        let tint = th.tint(i % 8).mix(Color(255, 255, 255, 255), 0.82);
        cv.sc.push(Prim::Die {
            x,
            y,
            size,
            value: v,
            state: st,
            tint,
        });
        if cv.cx.union.contains(t) {
            cv.claimed.insert(t.clone());
            cv.sc
                .hit(Shape::Rect(x, y, size, size), t.clone(), None, t.clone());
        }
        x += size + 10.0;
    }
    cv.y = y + size + 12.0;
    true
}

// ───────────────────────── mutări ca butoane cu zaruri ─────────────────────────

fn is_die_word(w: &str) -> bool {
    w.len() == 1 && ('1'..='6').contains(&w.chars().next().unwrap_or('x'))
}

enum Kindm {
    Hold(Vec<u8>),
    Sum(String, Vec<u8>),
}

fn classify(m: &str) -> Option<Kindm> {
    let words: Vec<&str> = m.split_whitespace().collect();
    if words.len() >= 2 && words[0].chars().all(|c| c.is_alphabetic()) {
        let rest = &words[1..];
        if rest.len() == 1 && rest[0] == "-" {
            return Some(Kindm::Hold(vec![]));
        }
        if rest.iter().all(|w| is_die_word(w)) {
            return Some(Kindm::Hold(
                rest.iter().map(|w| w.parse().unwrap_or(1)).collect(),
            ));
        }
        // „inchid 1+2+3”
        if rest.len() == 1 && rest[0].contains('+') {
            let nums: Option<Vec<u8>> = rest[0]
                .split('+')
                .map(|x| x.parse::<u8>().ok().filter(|v| (1..=12).contains(v)))
                .collect();
            if let Some(v) = nums {
                return Some(Kindm::Sum(words[0].to_string(), v));
            }
        }
    }
    None
}

/// Grupează mutările de tip „ține …” / „închid a+b” ca butoane cu zaruri; întoarce restul mutărilor.
pub fn move_groups(cv: &mut Cv, rest: Vec<String>) -> Vec<String> {
    let mut holds: Vec<(String, Vec<u8>)> = vec![];
    let mut sums: Vec<(String, String, Vec<u8>)> = vec![];
    let mut left = vec![];
    for m in rest {
        match classify(&m) {
            Some(Kindm::Hold(v)) => holds.push((m, v)),
            Some(Kindm::Sum(verb, v)) => sums.push((m, verb, v)),
            None => left.push(m),
        }
    }
    // grupuri prea mici nu merită (rămân butoane obișnuite)
    if holds.len() < 3 {
        for (m, _) in holds.drain(..) {
            left.push(m);
        }
    }
    if sums.len() < 2 {
        for (m, _, _) in sums.drain(..) {
            left.push(m);
        }
    }
    if !holds.is_empty() {
        let p = cv.cx.pal.clone();
        cv.sc.text(
            M + 4.0,
            cv.y + 8.0,
            "Ține zarurile",
            12.0,
            p.dim,
            Align::Left,
            true,
        );
        cv.y += 18.0;
        let items: Vec<(String, Vec<u8>)> = holds;
        flow_chips(
            cv,
            items
                .iter()
                .map(|(m, v)| (m.as_str(), v.as_slice(), ""))
                .collect(),
        );
    }
    if !sums.is_empty() {
        let p = cv.cx.pal.clone();
        let verb = sums[0].1.clone();
        cv.sc.text(
            M + 4.0,
            cv.y + 8.0,
            &format!("Alege piesele ({verb})"),
            12.0,
            p.dim,
            Align::Left,
            true,
        );
        cv.y += 18.0;
        let items: Vec<(String, Vec<u8>)> = sums.into_iter().map(|(m, _, v)| (m, v)).collect();
        flow_chips(
            cv,
            items
                .iter()
                .map(|(m, v)| (m.as_str(), v.as_slice(), "num"))
                .collect(),
        );
    }
    left
}

fn flow_chips(cv: &mut Cv, items: Vec<(&str, &[u8], &str)>) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let d = 20.0;
    let mut x = M + 4.0;
    let mut y = cv.y;
    let hh = d + 12.0;
    for (m, v, mode) in items {
        let inner = if v.is_empty() {
            tw("nimic", 12.0)
        } else {
            v.len() as f32 * (d + 3.0) - 3.0
        };
        let w = inner + 18.0;
        if x + w > cv.w - M && x > M + 4.0 {
            x = M + 4.0;
            y += hh + 6.0;
        }
        let picked = cv.cx.last.contains(m);
        cv.sc.rect_s(
            x,
            y,
            w,
            hh,
            10.0,
            Paint::VGrad(p.panel, p.panel.mix(p.accent, 0.14)),
            Stroke {
                color: if picked { th.gold } else { p.accent.a(150) },
                w: 1.3,
            },
            2.0,
        );
        if v.is_empty() {
            cv.sc.text(
                x + w / 2.0,
                y + hh / 2.0 + 0.5,
                "nimic",
                12.0,
                p.dim,
                Align::Center,
                false,
            );
        } else {
            for (i, &val) in v.iter().enumerate() {
                let dx = x + 9.0 + i as f32 * (d + 3.0);
                if mode == "num" {
                    cv.sc.rect_s(
                        dx,
                        y + 6.0,
                        d,
                        d,
                        5.0,
                        Paint::VGrad(Color::hex(0xc89a5a), Color::hex(0x8a5a2a)),
                        Stroke {
                            color: Color::hex(0x4a2e12),
                            w: 1.0,
                        },
                        0.0,
                    );
                    cv.sc.text(
                        dx + d / 2.0,
                        y + 6.0 + d / 2.0 + 0.5,
                        &val.to_string(),
                        12.0,
                        Color::hex(0xfff3d6),
                        Align::Center,
                        true,
                    );
                } else {
                    cv.sc.push(Prim::Die {
                        x: dx,
                        y: y + 6.0,
                        size: d,
                        value: val,
                        state: State::Normal,
                        tint: Color::hex(0xece0c4),
                    });
                }
            }
        }
        cv.sc
            .hit(Shape::Rect(x, y, w, hh), "", Some(m.to_string()), m);
        x += w + 6.0;
    }
    cv.y = y + hh + 10.0;
}

/// Setul de mutări consumate (pentru teste).
pub fn handled_set(v: &[String]) -> HashSet<String> {
    v.iter().cloned().collect()
}

/// Lista de zaruri `[1, 2, 3]` din mijlocul unui text: (textul fără listă, valori).
pub fn inline_dice(text: &str) -> Option<(String, Vec<u8>)> {
    let a = text.find('[')?;
    let b = text[a..].find(']')? + a;
    let mut v = vec![];
    for p in text[a + 1..b].split(',') {
        let t = p.trim();
        if t.len() != 1 {
            return None;
        }
        let d: u8 = t.parse().ok()?;
        if !(1..=6).contains(&d) {
            return None;
        }
        v.push(d);
    }
    if v.is_empty() || v.len() > 8 {
        return None;
    }
    let head = format!("{}{}", &text[..a], &text[b + 1..]);
    let head = head
        .trim()
        .trim_end_matches(|c: char| matches!(c, ':' | '→' | ';' | ',' | '(' | '-'))
        .trim()
        .to_string();
    Some((head, v))
}
