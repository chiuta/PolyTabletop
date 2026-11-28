//! Masa de cărți: postav (mat) cu adversarul sus (spate de cărți evantai), centrul cu grămezi și
//! cărți de pe masă, mâna jucătorului jos (evantai arcuit, cărțile legale se ridică), plus
//! domino (lanț orizontal + rastel) și pachete cu fețe proprii (Hanafuda / Hwatu).
use crate::cardart as art;
use crate::cards::{self, Card, Role, Row, Slot};
use crate::layout::{tw, Cv, M};
use crate::scene::*;

const MATS: [(u32, u32); 4] = [
    (0x2f7a58, 0x143a2a),
    (0x1f6670, 0x0e323a),
    (0x7a2e3c, 0x3a121b),
    (0x2b4a7c, 0x12233f),
];
/// Jocuri de cărți suplimentare cu pachet recunoscut (verificate cu `examples/cardscan.rs`).
pub fn extra_spec(id: &str) -> Option<cards::Spec> {
    use cards::{Deck, Spec, SpecKind};
    let mk = |d: Deck, jokers: bool| {
        Some(Spec {
            kind: SpecKind::Cards(d),
            jokers,
        })
    };
    match id {
        "all_fours" | "bigtwo" | "callbreak" | "courtpiece" | "crazy_eights" | "doppelkopf"
        | "gin_rummy" | "hokm" | "klaverjas" | "mau_mau" | "pasur" | "pinochle" | "pisti"
        | "pitch" | "pontoon" | "preferans" | "schafkopf" | "sheepshead" | "skitgubbe"
        | "sueca" | "tienlen" | "tongits" | "twentynine" | "tysiac" | "ulti" | "bezique"
        | "piquet" | "jass" | "manille" | "bid_whist" | "ombre" | "batak" | "sevens" => {
            mk(Deck::French, false)
        }
        "burako" | "fivehundred" | "yaniv" => mk(Deck::French, true),
        "tressette" | "chkobba" => mk(Deck::Italian, false),
        "tute" | "chinchon" | "conquian" | "escoba" | "cuarenta" | "ronda" | "mus" => {
            mk(Deck::Spanish, false)
        }
        _ => None,
    }
}

/// Notele deja reprezentate vizual de masa de cărți (număr de cărți ascunse).
pub fn redundant_note(label: &str, text: &str) -> bool {
    let full = if label.is_empty() {
        text.to_string()
    } else {
        format!("{label}: {text}")
    };
    let l = full.to_lowercase();
    let units = l.contains("cărți") || l.contains("piese");
    units
        && full.chars().count() < 60
        && (l.contains("(ascuns") || l.contains(" are ") || l.contains("ascunse"))
        && !l.contains("luat")
}

const CREAM: Color = Color::hex(0xf5ecd9);

pub fn hash(s: &str) -> usize {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h as usize
}

pub fn state_of(cv: &Cv, tok: &str) -> State {
    if cv.cx.pick.iter().any(|p| p == tok) {
        State::Selected
    } else if cv.cx.last.contains(tok) {
        State::Last
    } else if cv.cx.next.len() <= 40 && cv.cx.next.contains(tok) && cv.cx.union.contains(tok) {
        State::Hint
    } else {
        State::Normal
    }
}

pub fn add_hit(cv: &mut Cv, shape: Shape, tok: &str) {
    if !tok.is_empty() && cv.cx.union.contains(tok) {
        cv.claimed.insert(tok.to_string());
        cv.sc.hit(shape, tok, None, tok);
    }
}

/// Culoarea postavului pentru un joc.
pub fn mat_for(id: &str, skin: &str) -> (Color, Color) {
    let i = if skin == "felt" { 0 } else { hash(id) % 4 };
    let (a, b) = MATS[i];
    (Color::hex(a), Color::hex(b))
}

/// Insereaza dedesubt postavul (dreptunghi rotunjit + cusătură aurie).
fn insert_mat(cv: &mut Cv, at: usize, x: f32, y: f32, w: f32, h: f32, id: &str) {
    let (a, b) = mat_for(id, cv.cx.skin);
    let (a, b) = if cv.cx.th.dark {
        (a.darken(0.25), b.darken(0.3))
    } else {
        (a, b)
    };
    let v = vec![
        Prim::Rect {
            x,
            y,
            w,
            h,
            r: 20.0,
            fill: Paint::Radial(a.lighten(0.12), b),
            stroke: Some(Stroke {
                color: b.darken(0.45),
                w: 2.0,
            }),
            shadow: 10.0,
        },
        Prim::Rect {
            x: x + 6.0,
            y: y + 6.0,
            w: w - 12.0,
            h: h - 12.0,
            r: 15.0,
            fill: Paint::None,
            stroke: Some(Stroke {
                color: Color::hex(0xe0b24a).a(110),
                w: 1.2,
            }),
            shadow: 0.0,
        },
    ];
    cv.sc.items.splice(at..at, v);
}

fn chip(cv: &mut Cv, x: f32, y: f32, label: &str, who: Option<bool>) -> f32 {
    let size = 12.0;
    let w = tw(label, size) + 26.0 + if who.is_some() { 14.0 } else { 0.0 };
    cv.sc.rect_s(
        x,
        y,
        w,
        20.0,
        10.0,
        Paint::Solid(Color(0, 0, 0, 70)),
        Stroke {
            color: Color(255, 255, 255, 50),
            w: 1.0,
        },
        0.0,
    );
    let mut tx = x + 11.0;
    if let Some(one) = who {
        let c = if one { cv.cx.th.p1 } else { cv.cx.th.p2 };
        cv.sc.circle_s(
            x + 12.0,
            y + 10.0,
            5.0,
            Paint::Radial(c.lighten(0.3), c),
            Stroke {
                color: Color(255, 255, 255, 140),
                w: 1.0,
            },
            0.0,
        );
        tx += 12.0;
    }
    cv.sc
        .text(tx, y + 10.5, label, size, CREAM, Align::Left, true);
    w
}

fn who_of(label: &str) -> Option<bool> {
    let l = label.to_lowercase();
    if l.contains("j1")
        || l.contains("jucător 1")
        || l.contains("jucătorul 1")
        || l.contains("mâna ta")
        || l.contains("(tu)")
    {
        Some(true)
    } else if l.contains("j2") || l.contains("jucător 2") || l.contains("jucătorul 2") {
        Some(false)
    } else {
        None
    }
}

fn short_label(l: &str) -> String {
    let t = l.trim();
    if t.chars().count() > 34 {
        t.chars().take(33).chain("…".chars()).collect()
    } else {
        t.to_string()
    }
}

/// (cw, step, per_row) pentru `n` cărți în `avail`.
fn fan_dims(n: usize, avail: f32, pref: f32, min_cw: f32) -> (f32, f32, usize) {
    if n <= 1 {
        let cw = pref.min(avail);
        return (cw, cw, 1);
    }
    for rows in 1..=4usize {
        let per = n.div_ceil(rows);
        let cw = (avail / (1.0 + (per as f32 - 1.0) * 0.52)).clamp(min_cw, pref);
        let step = if per > 1 {
            ((avail - cw) / (per as f32 - 1.0)).min(cw * 1.1)
        } else {
            cw
        };
        if step >= cw * 0.42 || rows == 4 {
            return (cw, step.max(cw * 0.3), per);
        }
    }
    (min_cw, min_cw * 0.4, n)
}

enum Group {
    Pile(String, usize),
    Cards(String, Vec<Slot>),
}

/// Grămezile numerate din text („stoc 25”, „pachet: 24 cărți”, „talon 8”).
pub fn piles(render: &str) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for line in render.lines() {
        let low = line.to_lowercase();
        for key in ["stoc", "pachet", "talon", "deșeu", "grămadă", "rezervă"] {
            let mut from = 0;
            while let Some(i) = low[from..].find(key) {
                let at = from + i + key.len();
                from = at;
                let rest: String = low[at..].chars().take(14).collect();
                let num: String = rest
                    .trim_start_matches(|c: char| c == ':' || c == ' ' || c == '=')
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                let lead_ok = rest
                    .trim_start()
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit() || c == ':' || c == '=');
                if lead_ok {
                    if let Ok(n) = num.parse::<usize>() {
                        if n <= 300 && !out.iter().any(|(k, _)| k == key) {
                            out.push((key.to_string(), n));
                        }
                    }
                }
            }
        }
    }
    out
}

fn pile_label(k: &str) -> &'static str {
    match k {
        "stoc" => "Stoc",
        "pachet" => "Pachet",
        "talon" => "Talon",
        "deșeu" => "Deșeu",
        "grămadă" => "Grămadă",
        _ => "Rezervă",
    }
}

fn draw_slot(
    cv: &mut Cv,
    s: &Slot,
    x: f32,
    y: f32,
    cw: f32,
    ch: f32,
    hit_w: f32,
    design: u8,
    click: bool,
) {
    let th = cv.cx.th;
    match s {
        Slot::Card(c) => {
            let tok = c.token();
            let st = if click {
                state_of(cv, &tok)
            } else {
                State::Normal
            };
            let lift = if matches!(st, State::Hint | State::Selected) {
                -7.0
            } else {
                0.0
            };
            art::face(&mut cv.sc, x, y + lift, cw, ch, c, st, th);
            if click {
                add_hit(cv, Shape::Rect(x, y + lift, hit_w, ch), &tok);
            }
        }
        Slot::Back => art::back(&mut cv.sc, x, y, cw, ch, design, State::Normal, th),
        Slot::Pair(def, atk) => {
            let tok = atk.token();
            let st = state_of(cv, &tok);
            art::face(&mut cv.sc, x, y, cw, ch, atk, st, th);
            if let Some(d) = def {
                art::face(
                    &mut cv.sc,
                    x + cw * 0.42,
                    y + cw * 0.34,
                    cw,
                    ch,
                    d,
                    State::Normal,
                    th,
                );
            }
            add_hit(cv, Shape::Rect(x, y, cw, ch), &tok);
        }
        Slot::Domino(a, b) => {
            let tok = format!("{a}-{b}");
            let st = state_of(cv, &tok);
            domino_v(&mut cv.sc, x, y, cw * 0.62, cw * 1.24, *a, *b, st, th);
            add_hit(cv, Shape::Rect(x, y, cw * 0.62, cw * 1.24), &tok);
        }
    }
}

/// Mâna: evantai arcuit (rânduri multiple când sunt multe cărți).
fn hand(cv: &mut Cv, label: &str, slots: &[Slot], x0: f32, inner: f32, design: u8) {
    let who = who_of(label);
    chip(cv, x0, cv.y, &short_label(label), who);
    cv.y += 26.0;
    let n = slots.len();
    let pref = if cv.w < 480.0 { 56.0 } else { 70.0 };
    let (cw, step, per) = fan_dims(n, inner - 4.0, pref, 44.0);
    let ch = cw * 1.42;
    let rows = n.div_ceil(per);
    for r in 0..rows {
        let row = &slots[r * per..((r + 1) * per).min(n)];
        let rn = row.len();
        let span = cw + step * (rn as f32 - 1.0);
        let sx = x0 + (inner - span) / 2.0;
        let arc = if rn > 3 { (ch * 0.07).min(9.0) } else { 0.0 };
        for (i, s) in row.iter().enumerate() {
            let t = if rn > 1 {
                i as f32 / (rn as f32 - 1.0) * 2.0 - 1.0
            } else {
                0.0
            };
            let dy = arc * (t * t);
            let x = sx + i as f32 * step;
            let last = i + 1 == rn;
            draw_slot(
                cv,
                s,
                x,
                cv.y + dy + 8.0,
                cw,
                ch,
                if last { cw } else { step },
                design,
                true,
            );
        }
        cv.y += ch * if r + 1 < rows { 0.72 } else { 1.0 } + arc;
    }
    cv.y += 14.0;
}

fn opponent(cv: &mut Cv, label: &str, n: usize, x0: f32, inner: f32, design: u8) {
    let who = who_of(label);
    chip(cv, x0, cv.y, &short_label(label), who);
    cv.y += 24.0;
    let cw = if cv.w < 480.0 { 30.0 } else { 38.0 };
    let ch = cw * 1.42;
    let avail = inner - 56.0;
    let shown = n
        .min(((avail - cw) / 5.0).floor().max(1.0) as usize + 1)
        .min(40);
    let step = if shown > 1 {
        ((avail - cw) / (shown as f32 - 1.0)).min(cw * 0.5).max(5.0)
    } else {
        cw
    };
    let span = cw + step * (shown as f32 - 1.0).max(0.0);
    let sx = x0 + (inner - span - 46.0) / 2.0;
    for i in 0..shown {
        art::back(
            &mut cv.sc,
            sx + i as f32 * step,
            cv.y,
            cw,
            ch,
            design,
            State::Normal,
            cv.cx.th,
        );
    }
    let bx = sx + span + 10.0;
    cv.sc.rect_s(
        bx,
        cv.y + ch / 2.0 - 11.0,
        36.0,
        22.0,
        11.0,
        Paint::Solid(Color(0, 0, 0, 90)),
        Stroke {
            color: Color::hex(0xe0b24a),
            w: 1.0,
        },
        0.0,
    );
    cv.sc.text(
        bx + 18.0,
        cv.y + ch / 2.0,
        &format!("×{n}"),
        12.0,
        CREAM,
        Align::Center,
        true,
    );
    cv.y += ch + 12.0;
}

fn center(cv: &mut Cv, groups: &[Group], x0: f32, inner: f32, design: u8) {
    if groups.is_empty() {
        return;
    }
    let ctw = if inner < 340.0 {
        42.0
    } else if inner < 560.0 {
        50.0
    } else {
        58.0
    };
    let cth = ctw * 1.42;
    // lățimi: pasul dintre cărți se strânge doar când rândul nu încape
    let step_for = |n: usize| -> f32 {
        if n <= 1 {
            ctw
        } else {
            ((inner - ctw) / (n as f32 - 1.0)).clamp(ctw * 0.45, ctw * 1.1)
        }
    };
    let gw = |g: &Group| -> (f32, usize) {
        match g {
            Group::Pile(..) => (ctw + 10.0, 1),
            Group::Cards(_, s) => {
                let st = step_for(s.len());
                let per = (((inner - ctw) / st).floor() as usize + 1).max(1);
                let k = s.len().min(per);
                (ctw + (k as f32 - 1.0).max(0.0) * st + 6.0, per)
            }
        }
    };
    // împachetare pe linii
    let mut lines: Vec<Vec<usize>> = vec![vec![]];
    let mut cur = 0.0;
    for (i, g) in groups.iter().enumerate() {
        let (w, _) = gw(g);
        if cur + w > inner && !lines.last().unwrap().is_empty() {
            lines.push(vec![]);
            cur = 0.0;
        }
        lines.last_mut().unwrap().push(i);
        cur += w + 16.0;
    }
    for line in lines {
        let total: f32 = line.iter().map(|&i| gw(&groups[i]).0 + 16.0).sum::<f32>() - 16.0;
        let mut x = x0 + (inner - total) / 2.0;
        let mut hmax = 0.0f32;
        for &i in &line {
            let g = &groups[i];
            let (w, per) = gw(g);
            match g {
                Group::Pile(k, n) => {
                    art::stack(
                        &mut cv.sc,
                        x + 7.0,
                        cv.y + 24.0,
                        ctw,
                        cth,
                        *n,
                        design,
                        cv.cx.th,
                    );
                    cv.sc.text(
                        x + 7.0 + ctw / 2.0,
                        cv.y + 8.0,
                        pile_label(k),
                        11.0,
                        CREAM.a(200),
                        Align::Center,
                        true,
                    );
                    hmax = hmax.max(cth + 30.0);
                }
                Group::Cards(l, slots) => {
                    let lab = short_label(l);
                    cv.sc.text(
                        x + 3.0,
                        cv.y + 7.0,
                        &lab,
                        11.0,
                        CREAM.a(210),
                        Align::Left,
                        true,
                    );
                    let rows = slots.len().div_ceil(per);
                    let st = step_for(slots.len());
                    for (j, s) in slots.iter().enumerate() {
                        let (c, r) = (j % per, j / per);
                        let sx = x + 3.0 + c as f32 * st;
                        let sy = cv.y + 16.0 + r as f32 * cth * 0.6;
                        let last = c + 1 == per.min(slots.len() - r * per);
                        draw_slot(
                            cv,
                            s,
                            sx,
                            sy,
                            ctw,
                            cth,
                            if last { ctw } else { st },
                            design,
                            true,
                        );
                    }
                    hmax = hmax.max(cth + 22.0 + (rows.saturating_sub(1)) as f32 * cth * 0.6);
                }
            }
            x += w + 16.0;
        }
        cv.y += hmax + 4.0;
    }
}

/// Rânduri de meld-uri („[Q♣ K♣ A♣] [4♥ 5♥ 6♥]”) din linia „Aranjare automată”.
fn melds(render: &str, spec: cards::Spec) -> Vec<Vec<Card>> {
    let mut out = vec![];
    let cards::SpecKind::Cards(deck) = spec.kind else {
        return out;
    };
    for line in render.lines() {
        if !line.trim_start().to_lowercase().starts_with("aranjare") {
            continue;
        }
        let body = line.split_once(": ").map(|x| x.1).unwrap_or("");
        let body = body.split(" | ").next().unwrap_or("");
        for grp in body.split('[').skip(1) {
            let inner = grp.split(']').next().unwrap_or("");
            let cs: Vec<Card> = inner
                .split_whitespace()
                .filter_map(|t| cards::parse_card(t, deck, spec.jokers))
                .collect();
            if !cs.is_empty() {
                out.push(cs);
            }
        }
    }
    out
}

fn is_dup_row(r: &Row) -> bool {
    let l = r.label.to_lowercase();
    l.starts_with("aranjare") || l.starts_with("libere")
}

/// Desenează masa de cărți în locul rândurilor generice.
pub fn card_table(cv: &mut Cv, rows: &[Row], render: &str, id: &str) {
    if rows
        .iter()
        .any(|r| r.slots.iter().any(|s| matches!(s, Slot::Domino(..))))
    {
        return domino_table(cv, rows, render);
    }
    let design = (hash(id) % 4) as u8;
    let x0 = M + 14.0;
    let inner = cv.w - 2.0 * M - 28.0;
    let start = cv.sc.items.len();
    let top = cv.y;
    cv.y += 14.0;
    let mut groups: Vec<Group> = Vec::new();
    let spec = cv.cx.tk.spec;
    let pl = piles(render);
    for r in rows.iter().filter(|r| r.role == Role::Hidden) {
        let n = r.slots.len();
        opponent(cv, &r.label, n, x0, inner, design);
    }
    // grămezi (doar dacă nu sunt deja afișate ca rânduri cu același nume)
    for (k, n) in &pl {
        groups.push(Group::Pile(k.clone(), *n));
    }
    for r in rows
        .iter()
        .filter(|r| r.role == Role::Table && !is_dup_row(r))
    {
        groups.push(Group::Cards(r.label.clone(), r.slots.clone()));
    }
    center(cv, &groups, x0, inner, design);
    if let Some(sp) = spec {
        let ms = melds(render, sp);
        if !ms.is_empty() {
            cv.sc.text(
                x0 + 3.0,
                cv.y + 7.0,
                "Aranjare automată",
                11.0,
                CREAM.a(210),
                Align::Left,
                true,
            );
            cv.y += 16.0;
            let ctw = if inner < 340.0 { 28.0 } else { 34.0 };
            let cth = ctw * 1.42;
            let mut x = x0 + 3.0;
            let mut y = cv.y;
            for m in &ms {
                let w = ctw + (m.len() as f32 - 1.0) * ctw * 0.55 + 10.0;
                if x + w > x0 + inner && x > x0 + 3.0 {
                    x = x0 + 3.0;
                    y += cth + 12.0;
                }
                cv.sc.rect_s(
                    x - 3.0,
                    y - 3.0,
                    w,
                    cth + 6.0,
                    8.0,
                    Paint::Solid(Color(255, 255, 255, 28)),
                    Stroke {
                        color: Color(255, 255, 255, 60),
                        w: 1.0,
                    },
                    0.0,
                );
                for (i, c) in m.iter().enumerate() {
                    art::face(
                        &mut cv.sc,
                        x + i as f32 * ctw * 0.55,
                        y,
                        ctw,
                        cth,
                        c,
                        State::Normal,
                        cv.cx.th,
                    );
                }
                x += w + 8.0;
            }
            cv.y = y + cth + 12.0;
        }
    }
    for r in rows.iter().filter(|r| r.role == Role::Hand) {
        hand(cv, &r.label, &r.slots, x0, inner, design);
    }
    cv.y += 4.0;
    let (bx, by, bw, bh) = (M, top, cv.w - 2.0 * M, cv.y - top);
    insert_mat(cv, start, bx, by, bw, bh, id);
    cv.y += 10.0;
}

// ───────────────────────── domino ─────────────────────────

fn pips_in(sc: &mut Scene, x: f32, y: f32, s: f32, n: u8, col: Color) {
    let l: &[(f32, f32)] = match n {
        1 => &[(0.5, 0.5)],
        2 => &[(0.25, 0.25), (0.75, 0.75)],
        3 => &[(0.25, 0.25), (0.5, 0.5), (0.75, 0.75)],
        4 => &[(0.27, 0.27), (0.73, 0.27), (0.27, 0.73), (0.73, 0.73)],
        5 => &[
            (0.27, 0.27),
            (0.73, 0.27),
            (0.5, 0.5),
            (0.27, 0.73),
            (0.73, 0.73),
        ],
        6 => &[
            (0.27, 0.22),
            (0.73, 0.22),
            (0.27, 0.5),
            (0.73, 0.5),
            (0.27, 0.78),
            (0.73, 0.78),
        ],
        7 => &[
            (0.27, 0.22),
            (0.73, 0.22),
            (0.27, 0.5),
            (0.5, 0.5),
            (0.73, 0.5),
            (0.27, 0.78),
            (0.73, 0.78),
        ],
        8 => &[
            (0.27, 0.2),
            (0.73, 0.2),
            (0.27, 0.5),
            (0.73, 0.5),
            (0.5, 0.35),
            (0.5, 0.65),
            (0.27, 0.8),
            (0.73, 0.8),
        ],
        9 => &[
            (0.22, 0.22),
            (0.5, 0.22),
            (0.78, 0.22),
            (0.22, 0.5),
            (0.5, 0.5),
            (0.78, 0.5),
            (0.22, 0.78),
            (0.5, 0.78),
            (0.78, 0.78),
        ],
        _ => &[],
    };
    for &(u, v) in l {
        sc.circle(x + u * s, y + v * s, s * 0.085, Paint::Solid(col));
    }
}

fn dom_ring(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, r: f32, st: State, th: &Theme) {
    art::ring(sc, x, y, w, h, r, st, th);
}

/// Domino vertical (a sus, b jos), ivoriu cu miez de ebonit.
#[allow(clippy::too_many_arguments)]
pub fn domino_v(
    sc: &mut Scene,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    a: u8,
    b: u8,
    st: State,
    th: &Theme,
) {
    let r = w * 0.2;
    sc.push(Prim::Rect {
        x,
        y,
        w,
        h,
        r,
        fill: Paint::VGrad(Color::hex(0xfffaec), Color::hex(0xe6d8b8)),
        stroke: Some(Stroke {
            color: Color::hex(0x8a7a58),
            w: 1.0,
        }),
        shadow: 3.0,
    });
    sc.line(
        x + w * 0.14,
        y + h / 2.0,
        x + w * 0.86,
        y + h / 2.0,
        1.2,
        Color::hex(0x6b5a3a),
    );
    sc.circle(x + w / 2.0, y + h / 2.0, w * 0.045, Paint::Solid(GOLDISH));
    let s = w * 0.9;
    pips_in(
        sc,
        x + w * 0.05,
        y + (h / 2.0 - s) / 2.0,
        s,
        a,
        Color::hex(0x231c12),
    );
    pips_in(
        sc,
        x + w * 0.05,
        y + h / 2.0 + (h / 2.0 - s) / 2.0,
        s,
        b,
        Color::hex(0x231c12),
    );
    dom_ring(sc, x, y, w, h, r, st, th);
}

const GOLDISH: Color = Color::hex(0xb08a3a);

/// Domino orizontal (a stânga, b dreapta) de lungime `l`, lățime `wd`.
#[allow(clippy::too_many_arguments)]
pub fn domino_h(
    sc: &mut Scene,
    x: f32,
    y: f32,
    l: f32,
    wd: f32,
    a: u8,
    b: u8,
    st: State,
    th: &Theme,
) {
    let r = wd * 0.2;
    sc.push(Prim::Rect {
        x,
        y,
        w: l,
        h: wd,
        r,
        fill: Paint::VGrad(Color::hex(0xfffaec), Color::hex(0xe6d8b8)),
        stroke: Some(Stroke {
            color: Color::hex(0x8a7a58),
            w: 1.0,
        }),
        shadow: 3.0,
    });
    sc.line(
        x + l / 2.0,
        y + wd * 0.14,
        x + l / 2.0,
        y + wd * 0.86,
        1.2,
        Color::hex(0x6b5a3a),
    );
    let s = wd * 0.9;
    pips_in(
        sc,
        x + (l / 2.0 - s) / 2.0,
        y + wd * 0.05,
        s,
        a,
        Color::hex(0x231c12),
    );
    pips_in(
        sc,
        x + l / 2.0 + (l / 2.0 - s) / 2.0,
        y + wd * 0.05,
        s,
        b,
        Color::hex(0x231c12),
    );
    dom_ring(sc, x, y, l, wd, r, st, th);
}

fn domino_table(cv: &mut Cv, rows: &[Row], render: &str) {
    let x0 = M + 14.0;
    let inner = cv.w - 2.0 * M - 28.0;
    let start = cv.sc.items.len();
    let top = cv.y;
    cv.y += 14.0;
    let th = cv.cx.th;
    let design = 1u8;
    for r in rows.iter().filter(|r| r.role == Role::Hidden) {
        let n = r.slots.len();
        // piese ascunse: spate de domino
        let who = who_of(&r.label);
        let w = chip(cv, x0, cv.y, &short_label(&r.label), who);
        let (dw, dh) = (22.0, 40.0);
        let step = ((inner - w - 60.0) / n.max(1) as f32)
            .min(dw + 4.0)
            .max(6.0);
        for i in 0..n.min(28) {
            let x = x0 + w + 12.0 + i as f32 * step;
            cv.sc.rect_s(
                x,
                cv.y - 2.0,
                dw,
                dh,
                5.0,
                Paint::VGrad(Color::hex(0x3a2a1a), Color::hex(0x1d140b)),
                Stroke {
                    color: Color::hex(0x8a6a3a),
                    w: 1.0,
                },
                2.0,
            );
            cv.sc.circle(
                x + dw / 2.0,
                cv.y - 2.0 + dh / 2.0,
                2.2,
                Paint::Solid(Color::hex(0xc8872f)),
            );
        }
        cv.y += dh + 10.0;
    }
    let _ = design;
    for (k, n) in piles(render) {
        if k == "stoc" || k == "pachet" {
            let lab = format!("Stoc: {n} piese");
            chip(cv, x0, cv.y, &lab, None);
            cv.y += 28.0;
        }
    }
    for r in rows.iter().filter(|r| r.role == Role::Table) {
        cv.sc.text(
            x0 + 3.0,
            cv.y + 7.0,
            &short_label(&r.label),
            11.0,
            CREAM.a(210),
            Align::Left,
            true,
        );
        cv.y += 16.0;
        let wd = if inner < 340.0 { 24.0 } else { 30.0 };
        let l = wd * 2.0;
        let mut x = x0;
        let mut y = cv.y;
        for s in &r.slots {
            let Slot::Domino(a, b) = s else { continue };
            let dbl = a == b;
            let w = if dbl { wd } else { l };
            if x + w > x0 + inner {
                x = x0;
                y += l + 8.0;
            }
            if dbl {
                domino_v(&mut cv.sc, x, y, wd, l, *a, *b, State::Normal, th);
            } else {
                domino_h(
                    &mut cv.sc,
                    x,
                    y + (l - wd) / 2.0,
                    l,
                    wd,
                    *a,
                    *b,
                    State::Normal,
                    th,
                );
            }
            x += w + 4.0;
        }
        if r.slots.is_empty() {
            cv.sc.text(
                x0 + 3.0,
                y + 12.0,
                "—",
                14.0,
                CREAM.a(160),
                Align::Left,
                false,
            );
        }
        cv.y = y + l + 12.0;
    }
    // chain empty row: "Lanț: —" nu produce rând; afișăm un loc gol
    if !rows.iter().any(|r| r.role == Role::Table) {
        cv.sc.text(
            x0 + 3.0,
            cv.y + 7.0,
            "Lanț",
            11.0,
            CREAM.a(210),
            Align::Left,
            true,
        );
        cv.sc.rect_s(
            x0,
            cv.y + 16.0,
            inner,
            54.0,
            12.0,
            Paint::Solid(Color(0, 0, 0, 40)),
            Stroke {
                color: Color(255, 255, 255, 70),
                w: 1.0,
            },
            0.0,
        );
        cv.sc.text(
            x0 + inner / 2.0,
            cv.y + 43.0,
            "Pune prima piesă",
            13.0,
            CREAM.a(170),
            Align::Center,
            false,
        );
        cv.y += 82.0;
    }
    for r in rows.iter().filter(|r| r.role == Role::Hand) {
        let who = who_of(&r.label);
        chip(cv, x0, cv.y, &short_label(&r.label), who);
        cv.y += 28.0;
        let n = r.slots.len();
        let dw = if inner < 340.0 { 34.0 } else { 42.0 };
        let dh = dw * 2.0;
        let step = ((inner - dw) / (n.max(2) as f32 - 1.0)).min(dw + 8.0);
        let span = dw + step * (n as f32 - 1.0).max(0.0);
        let sx = x0 + (inner - span) / 2.0;
        // rastel
        cv.sc.rect_s(
            sx - 10.0,
            cv.y + dh * 0.55,
            span + 20.0,
            dh * 0.5 + 6.0,
            8.0,
            Paint::VGrad(Color::hex(0x8a5a2a), Color::hex(0x5a3a1a)),
            Stroke {
                color: Color::hex(0x3a2410),
                w: 1.2,
            },
            4.0,
        );
        for (i, s) in r.slots.iter().enumerate() {
            let Slot::Domino(a, b) = s else { continue };
            let tok = format!("{a}-{b}");
            let st = state_of(cv, &tok);
            let lift = if matches!(st, State::Hint | State::Selected) {
                -8.0
            } else {
                0.0
            };
            let x = sx + i as f32 * step;
            domino_v(&mut cv.sc, x, cv.y + lift, dw, dh, *a, *b, st, th);
            let hw = if i + 1 == n { dw } else { step };
            add_hit(cv, Shape::Rect(x, cv.y + lift, hw, dh), &tok);
        }
        cv.y += dh + 22.0;
    }
    let (bx, by, bw, bh) = (M, top, cv.w - 2.0 * M, cv.y - top);
    let mid = "domino";
    insert_mat(cv, start, bx, by, bw, bh, mid);
    cv.y += 10.0;
}

// ───────────────────────── Hanafuda / Hwatu ─────────────────────────

/// Cărți-floare (`3d[Cireș simplă, 1]`): bandă colorată după punctaj, luna și floarea.
pub fn flower_table(cv: &mut Cv, render: &str, legal: &[String]) -> (String, Vec<String>) {
    let mut handled: Vec<String> = vec![];
    let th = cv.cx.th;
    let mut rest: Vec<&str> = vec![];
    let mut groups: Vec<(String, Vec<(String, String, u32)>)> = vec![];
    for (i, l) in render.lines().enumerate() {
        let t = l.trim();
        let Some((lab, body)) = t.split_once(": ") else {
            if i > 0 {
                rest.push(l);
            }
            continue;
        };
        let mut cs = vec![];
        let mut s = body;
        while let Some(o) = s.find('[') {
            let tok = s[..o].trim().rsplit(' ').next().unwrap_or("").to_string();
            let Some(c) = s[o..].find(']') else { break };
            let inner = &s[o + 1..o + c];
            let (nm, pts) = inner.rsplit_once(',').unwrap_or((inner, "1"));
            if tok.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                cs.push((tok, nm.trim().to_string(), pts.trim().parse().unwrap_or(1)));
            }
            s = &s[o + c + 1..];
        }
        if cs.is_empty() {
            rest.push(l);
        } else {
            groups.push((lab.to_string(), cs));
        }
    }
    let x0 = M + 14.0;
    let inner = cv.w - 2.0 * M - 28.0;
    let start = cv.sc.items.len();
    let top = cv.y;
    cv.y += 14.0;
    for (lab, cs) in &groups {
        cv.sc.text(
            x0 + 3.0,
            cv.y + 7.0,
            &short_label(lab),
            11.0,
            CREAM.a(215),
            Align::Left,
            true,
        );
        cv.y += 16.0;
        let cw = if inner < 340.0 { 44.0 } else { 54.0 };
        let ch = cw * 1.5;
        let step = if cs.len() > 1 {
            ((inner - cw) / (cs.len() as f32 - 1.0)).clamp(cw * 0.5, cw * 1.08)
        } else {
            cw
        };
        let per = (((inner - cw) / step).floor() as usize + 1).max(1);
        for (i, (tok, name, pts)) in cs.iter().enumerate() {
            let (c, r) = (i % per, i / per);
            let x = x0 + c as f32 * step;
            let y = cv.y + r as f32 * (ch * 0.6);
            let tint = match pts {
                20 => Color::hex(0xd9a21f),
                10 => Color::hex(0x2f8a7a),
                5 => Color::hex(0xc8352b),
                _ => Color::hex(0x7a8a6a),
            };
            let st = state_of(cv, tok);
            let month: String = tok.chars().take_while(|c| c.is_ascii_digit()).collect();
            art::generic(
                &mut cv.sc,
                x,
                y + if matches!(st, State::Hint | State::Selected) {
                    -6.0
                } else {
                    0.0
                },
                cw,
                ch,
                &month,
                tint,
                st,
                th,
            );
            let yy = y + if matches!(st, State::Hint | State::Selected) {
                -6.0
            } else {
                0.0
            };
            let nm: String = name
                .split_whitespace()
                .next()
                .unwrap_or("")
                .chars()
                .take(7)
                .collect();
            cv.sc.text(
                x + cw / 2.0,
                yy + ch * 0.78,
                &nm,
                (cw * 0.19).max(8.0),
                Color::hex(0x3a2f20),
                Align::Center,
                false,
            );
            cv.sc.text(
                x + cw / 2.0,
                yy + ch * 0.9,
                &format!("{pts}p"),
                (cw * 0.2).max(8.0),
                tint.darken(0.2),
                Align::Center,
                true,
            );
            let last = c + 1 == per.min(cs.len() - r * per);
            let shape = Shape::Rect(x, yy, if last { cw } else { step }, ch);
            if legal.contains(tok) {
                cv.sc.hit(shape, "", Some(tok.clone()), tok.clone());
                handled.push(tok.clone());
            } else {
                add_hit(cv, shape, tok);
            }
        }
        let rows = cs.len().div_ceil(per);
        cv.y += ch + (rows.saturating_sub(1)) as f32 * ch * 0.6 + 12.0;
    }
    let (bx, by, bw, bh) = (M, top, cv.w - 2.0 * M, cv.y - top);
    insert_mat(cv, start, bx, by, bw, bh, "hanafuda");
    cv.y += 10.0;
    (rest.join("\n"), handled)
}
