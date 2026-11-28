//! Jocuri de cuvinte și deducție: Litere (tablă cu pătrate premiu + rastel), Cuvinte încrucișate
//! (grilă cu blocuri + indicii cu variante), Misterul din Conac (dosar cu cărți de suspecți / arme /
//! camere, compuse prin click), Perquackey (zaruri cu litere), Spânzurătoarea (spânzurătoare + tastatură).
use crate::layout::{tw, wrap, Cv, M};
use crate::layout_cards::{add_hit, state_of};
use crate::scene::*;
use std::collections::{HashMap, HashSet};

/// Jocurile tratate aici (după id).
pub fn handles(id: &str) -> bool {
    matches!(
        id,
        "conac" | "crossword" | "litere" | "perquackey" | "hangman" | "hanafuda" | "hwatu"
    )
}

/// Desenează jocul; întoarce restul textului (necosumat) și mutările tratate.
pub fn draw(cv: &mut Cv, id: &str, render: &str, legal: &[String]) -> (String, Vec<String>) {
    match id {
        "conac" => conac(cv, render),
        "crossword" => crossword(cv, render, legal),
        "litere" => litere(cv, render),
        "perquackey" => perquackey(cv, render),
        "hangman" => hangman(cv, render, legal),
        "hanafuda" | "hwatu" => crate::layout_cards::flower_table(cv, render, legal),
        _ => (render.to_string(), vec![]),
    }
}

fn label(cv: &mut Cv, x: f32, y: f32, t: &str) {
    let p = &cv.cx.pal;
    let c = p.dim.mix(p.ink, 0.3);
    cv.sc.text(x, y, t, 12.0, c, Align::Left, true);
}

fn chip_row(cv: &mut Cv, items: &[(String, bool)]) {
    // casete simple de text (nu clicabile)
    let p = cv.cx.pal.clone();
    let mut x = M + 4.0;
    let mut y = cv.y;
    for (t, hl) in items {
        let w = tw(t, 12.0) + 20.0;
        if x + w > cv.w - M {
            x = M + 4.0;
            y += 28.0;
        }
        let c = if *hl { cv.cx.th.gold } else { p.frame };
        cv.sc.rect_s(
            x,
            y,
            w,
            22.0,
            11.0,
            Paint::VGrad(p.panel, p.panel.mix(c, 0.18)),
            Stroke {
                color: c.a(160),
                w: 1.0,
            },
            0.0,
        );
        cv.sc
            .text(x + w / 2.0, y + 11.5, t, 12.0, p.ink, Align::Center, false);
        x += w + 6.0;
    }
    cv.y = y + 30.0;
}

// ═════════════════════════ Misterul din Conac ═════════════════════════

fn entries(line: &str) -> Vec<(String, String)> {
    let body = line.split_once(':').map(|x| x.1).unwrap_or("");
    body.split(',')
        .filter_map(|e| {
            let (k, v) = e.trim().split_once('=')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect()
}

fn toks_after_colon(line: &str) -> Vec<String> {
    let body = line.split_once(':').map(|x| x.1).unwrap_or("");
    body.split_whitespace()
        .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
        .filter(|t| t.len() == 2 && t.as_bytes()[1].is_ascii_digit())
        .collect()
}

fn person(sc: &mut Scene, cx: f32, cy: f32, r: f32, col: Color) {
    sc.push(Prim::Poly {
        pts: vec![
            (cx - r * 0.95, cy + r),
            (cx - r * 0.7, cy + r * 0.35),
            (cx - r * 0.25, cy + r * 0.2),
            (cx + r * 0.25, cy + r * 0.2),
            (cx + r * 0.7, cy + r * 0.35),
            (cx + r * 0.95, cy + r),
        ],
        fill: Paint::VGrad(col.lighten(0.2), col.darken(0.2)),
        stroke: Some(Stroke {
            color: col.darken(0.5),
            w: 0.8,
        }),
        shadow: 0.0,
    });
    sc.circle_s(
        cx,
        cy - r * 0.2,
        r * 0.42,
        Paint::Radial(Color::hex(0xf6dcb8), Color::hex(0xdcb184)),
        Stroke {
            color: Color::hex(0x8a6a44),
            w: 0.8,
        },
        0.0,
    );
    sc.push(Prim::Poly {
        pts: vec![
            (cx - r * 0.45, cy - r * 0.2),
            (cx - r * 0.42, cy - r * 0.62),
            (cx, cy - r * 0.78),
            (cx + r * 0.42, cy - r * 0.62),
            (cx + r * 0.45, cy - r * 0.2),
            (cx + r * 0.3, cy - r * 0.45),
            (cx - r * 0.3, cy - r * 0.45),
        ],
        fill: Paint::Solid(col.darken(0.35)),
        stroke: None,
        shadow: 0.0,
    });
}

fn weapon(sc: &mut Scene, cx: f32, cy: f32, r: f32, name: &str, col: Color) {
    let n = name.to_lowercase();
    let steel = Color::hex(0x6b7a8c);
    if n.contains("frân") || n.contains("fran") {
        for k in 0..3 {
            sc.push(Prim::Circle {
                x: cx + (k as f32 - 1.0) * r * 0.5,
                y: cy,
                r: r * 0.5,
                fill: Paint::None,
                stroke: Some(Stroke {
                    color: Color::hex(0x9a7a3a),
                    w: 2.2,
                }),
                shadow: 0.0,
            });
        }
    } else if n.contains("sfeșn") || n.contains("sfesn") {
        sc.rect(
            cx - r * 0.12,
            cy - r * 0.5,
            r * 0.24,
            r * 1.1,
            2.0,
            Paint::VGrad(Color::hex(0xe8c36a), Color::hex(0xa8741f)),
        );
        sc.rect(
            cx - r * 0.5,
            cy + r * 0.6,
            r,
            r * 0.22,
            3.0,
            Paint::Solid(Color::hex(0xa8741f)),
        );
        sc.push(Prim::Poly {
            pts: vec![
                (cx, cy - r * 1.0),
                (cx + r * 0.2, cy - r * 0.6),
                (cx, cy - r * 0.45),
                (cx - r * 0.2, cy - r * 0.6),
            ],
            fill: Paint::Solid(Color::hex(0xf0a030)),
            stroke: None,
            shadow: 0.0,
        });
    } else if n.contains("baston") {
        sc.line(
            cx - r * 0.3,
            cy + r,
            cx + r * 0.1,
            cy - r * 0.6,
            3.5,
            Color::hex(0x7a4e1d),
        );
        sc.circle(
            cx + r * 0.15,
            cy - r * 0.8,
            r * 0.28,
            Paint::Solid(Color::hex(0xc8872f)),
        );
    } else if n.contains("cleș") || n.contains("clese") {
        sc.line(
            cx - r * 0.7,
            cy + r * 0.9,
            cx + r * 0.15,
            cy - r * 0.2,
            3.0,
            steel,
        );
        sc.line(
            cx + r * 0.7,
            cy + r * 0.9,
            cx - r * 0.15,
            cy - r * 0.2,
            3.0,
            steel,
        );
        sc.line(
            cx - r * 0.15,
            cy - r * 0.2,
            cx - r * 0.35,
            cy - r * 0.9,
            3.0,
            steel,
        );
        sc.line(
            cx + r * 0.15,
            cy - r * 0.2,
            cx + r * 0.35,
            cy - r * 0.9,
            3.0,
            steel,
        );
    } else if n.contains("fier") {
        sc.push(Prim::Poly {
            pts: vec![
                (cx - r * 0.9, cy + r * 0.5),
                (cx - r * 0.9, cy + r * 0.1),
                (cx + r * 0.1, cy - r * 0.5),
                (cx + r * 0.9, cy + r * 0.1),
                (cx + r * 0.9, cy + r * 0.5),
            ],
            fill: Paint::VGrad(Color::hex(0xb8c2cf), steel),
            stroke: Some(Stroke {
                color: steel.darken(0.4),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        sc.push(Prim::Rect {
            x: cx - r * 0.4,
            y: cy - r * 0.95,
            w: r * 0.8,
            h: r * 0.3,
            r: 4.0,
            fill: Paint::None,
            stroke: Some(Stroke {
                color: Color::hex(0x3a2f20),
                w: 2.0,
            }),
            shadow: 0.0,
        });
    } else if n.contains("otrav") {
        sc.push(Prim::Poly {
            pts: vec![
                (cx - r * 0.55, cy + r * 0.95),
                (cx - r * 0.55, cy - r * 0.05),
                (cx - r * 0.2, cy - r * 0.45),
                (cx + r * 0.2, cy - r * 0.45),
                (cx + r * 0.55, cy - r * 0.05),
                (cx + r * 0.55, cy + r * 0.95),
            ],
            fill: Paint::VGrad(Color::hex(0x6fcf8e), Color::hex(0x1f7a4a)),
            stroke: Some(Stroke {
                color: Color::hex(0x1f4a2a),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        sc.rect(
            cx - r * 0.14,
            cy - r * 0.95,
            r * 0.28,
            r * 0.5,
            2.0,
            Paint::Solid(Color::hex(0x8a6a3a)),
        );
        sc.circle(
            cx,
            cy + r * 0.25,
            r * 0.16,
            Paint::Solid(Color(255, 255, 255, 220)),
        );
    } else {
        sc.push(Prim::Poly {
            pts: vec![
                (cx, cy - r),
                (cx + r * 0.6, cy),
                (cx, cy + r),
                (cx - r * 0.6, cy),
            ],
            fill: Paint::VGrad(col.lighten(0.3), col),
            stroke: None,
            shadow: 0.0,
        });
    }
}

fn room(sc: &mut Scene, cx: f32, cy: f32, r: f32, col: Color) {
    sc.push(Prim::Poly {
        pts: vec![
            (cx - r, cy + r * 0.9),
            (cx - r, cy - r * 0.1),
            (cx, cy - r * 0.95),
            (cx + r, cy - r * 0.1),
            (cx + r, cy + r * 0.9),
        ],
        fill: Paint::VGrad(col.lighten(0.25), col.darken(0.1)),
        stroke: Some(Stroke {
            color: col.darken(0.5),
            w: 1.0,
        }),
        shadow: 0.0,
    });
    sc.rect(
        cx - r * 0.22,
        cy + r * 0.25,
        r * 0.44,
        r * 0.65,
        2.0,
        Paint::Solid(col.darken(0.5)),
    );
    sc.rect(
        cx - r * 0.75,
        cy - r * 0.05,
        r * 0.3,
        r * 0.3,
        1.0,
        Paint::Solid(Color::hex(0xfff0c0)),
    );
    sc.rect(
        cx + r * 0.45,
        cy - r * 0.05,
        r * 0.3,
        r * 0.3,
        1.0,
        Paint::Solid(Color::hex(0xfff0c0)),
    );
}

fn conac(cv: &mut Cv, render: &str) -> (String, Vec<String>) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let mut groups: Vec<(&str, &str, Vec<(String, String)>)> = vec![
        ("Suspecți", "s", vec![]),
        ("Arme", "a", vec![]),
        ("Camere", "c", vec![]),
    ];
    let mut own: HashSet<String> = HashSet::new();
    let mut shown: HashSet<String> = HashSet::new();
    let mut rest: Vec<&str> = vec![];
    for (i, l) in render.lines().enumerate() {
        let t = l.trim();
        if t.starts_with("Suspecți:") {
            groups[0].2 = entries(t);
        } else if t.starts_with("Arme:") {
            groups[1].2 = entries(t);
        } else if t.starts_with("Camere:") {
            groups[2].2 = entries(t);
        } else if t.starts_with("Mâna") {
            own = toks_after_colon(t).into_iter().collect();
        } else if t.starts_with("Cărți arătate") {
            shown = toks_after_colon(t).into_iter().collect();
        } else if i == 0 && !t.contains(':') {
            // ecoul titlului
        } else {
            rest.push(l);
        }
    }
    let avail = cv.w - 2.0 * M;
    let gap = 8.0;
    for (gi, (name, _pre, list)) in groups.iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        let col = th.tint([3, 0, 1][gi]);
        // antet de secțiune
        cv.sc.rect_s(
            M,
            cv.y,
            tw(name, 13.0) + 44.0,
            24.0,
            12.0,
            Paint::VGrad(col.lighten(0.15), col.darken(0.15)),
            Stroke {
                color: col.darken(0.4),
                w: 1.0,
            },
            2.0,
        );
        match gi {
            0 => person(
                &mut cv.sc,
                M + 15.0,
                cv.y + 13.0,
                7.0,
                Color(255, 255, 255, 255).mix(col, 0.15),
            ),
            1 => cv.sc.push(Prim::Poly {
                pts: vec![
                    (M + 15.0, cv.y + 5.0),
                    (M + 18.0, cv.y + 15.0),
                    (M + 15.0, cv.y + 20.0),
                    (M + 12.0, cv.y + 15.0),
                ],
                fill: Paint::Solid(Color(255, 255, 255, 235)),
                stroke: None,
                shadow: 0.0,
            }),
            _ => room(
                &mut cv.sc,
                M + 15.0,
                cv.y + 13.0,
                7.0,
                Color(255, 255, 255, 255).mix(col, 0.15),
            ),
        }
        cv.sc.text(
            M + 30.0,
            cv.y + 12.5,
            name,
            13.0,
            Color(255, 255, 255, 255),
            Align::Left,
            true,
        );
        cv.y += 32.0;
        let minw = 88.0;
        let cols = (((avail + gap) / (minw + gap)).floor() as usize).clamp(2, 8);
        let cw = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
        let ch = 96.0;
        let mut rows_used = 0;
        for (i, (tok, nm)) in list.iter().enumerate() {
            let (c, r) = (i % cols, i / cols);
            rows_used = r + 1;
            let x = M + c as f32 * (cw + gap);
            let y = cv.y + r as f32 * (ch + gap);
            let st = state_of(cv, tok);
            let is_own = own.contains(tok);
            let is_shown = shown.contains(tok);
            let base = if is_own {
                th.gold.mix(p.panel, 0.7)
            } else if is_shown {
                th.accent2.mix(p.panel, 0.8)
            } else {
                p.panel
            };
            let stroke = match st {
                State::Hint => Stroke {
                    color: th.hint,
                    w: 2.5,
                },
                State::Selected => Stroke {
                    color: th.last,
                    w: 3.4,
                },
                State::Last => Stroke {
                    color: th.gold,
                    w: 2.5,
                },
                _ => Stroke {
                    color: p.panel_edge,
                    w: 1.0,
                },
            };
            cv.sc.rect_s(
                x,
                y,
                cw,
                ch,
                12.0,
                Paint::VGrad(base.lighten(0.04), base.mix(col, 0.16)),
                stroke,
                4.0,
            );
            cv.sc
                .text(x + 9.0, y + 11.0, tok, 11.0, p.dim, Align::Left, true);
            let (icx, icy) = (x + cw / 2.0, y + 38.0);
            match gi {
                0 => person(&mut cv.sc, icx, icy, 21.0, th.tint(i)),
                1 => weapon(&mut cv.sc, icx, icy, 20.0, nm, col),
                _ => room(&mut cv.sc, icx, icy, 21.0, th.tint(i + 2)),
            }
            let lines = wrap(nm, 12.0, cw - 10.0);
            for (k, l) in lines.iter().take(2).enumerate() {
                cv.sc.text(
                    x + cw / 2.0,
                    y + 70.0 + k as f32 * 14.0,
                    l,
                    12.0,
                    p.ink,
                    Align::Center,
                    true,
                );
            }
            if is_own || is_shown {
                let t = if is_own { "a ta" } else { "arătat" };
                let w = tw(t, 10.0) + 12.0;
                cv.sc.rect_s(
                    x + cw - w - 5.0,
                    y + 5.0,
                    w,
                    15.0,
                    7.5,
                    Paint::Solid(if is_own { th.gold } else { th.accent2 }),
                    Stroke {
                        color: Color(0, 0, 0, 50),
                        w: 0.8,
                    },
                    0.0,
                );
                cv.sc.text(
                    x + cw - w / 2.0 - 5.0,
                    y + 12.5,
                    t,
                    10.0,
                    Color(255, 255, 255, 255),
                    Align::Center,
                    true,
                );
            }
            add_hit(cv, Shape::Rect(x, y, cw, ch), tok);
        }
        cv.y += rows_used as f32 * (ch + gap) + 4.0;
    }
    (rest.join("\n"), vec![])
}

// ═════════════════════════ Cuvinte încrucișate ═════════════════════════

struct Clue {
    num: u32,
    dir: char,
    len: u32,
    cat: String,
    text: String,
}

fn parse_clue(l: &str) -> Option<Clue> {
    let l = l.trim();
    let digits: String = l.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    let rest = &l[digits.len()..];
    let dir = rest.chars().next()?;
    if dir != 'v' && dir != 'o' {
        return None;
    }
    let rest = rest[1..].trim_start();
    let inner = rest.strip_prefix('(')?;
    let (head, tail) = inner.split_once("): ")?;
    let (len, cat) = head.split_once(" litere")?;
    Some(Clue {
        num: digits.parse().ok()?,
        dir,
        len: len.trim().parse().ok()?,
        cat: cat.trim_start_matches(',').trim().to_string(),
        text: tail.trim().to_string(),
    })
}

fn crossword(cv: &mut Cv, render: &str, legal: &[String]) -> (String, Vec<String>) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let lines: Vec<&str> = render.lines().collect();
    let first_clue = lines
        .iter()
        .position(|l| parse_clue(l).is_some())
        .unwrap_or(lines.len());
    let mut cells: HashMap<(usize, usize), (Option<u32>, Option<char>)> = HashMap::new();
    let mut rest: Vec<&str> = vec![];
    let mut row = 0usize;
    let (mut maxr, mut maxc) = (0usize, 0usize);
    for (i, l) in lines.iter().enumerate() {
        let is_grid = i > 0
            && i < first_clue
            && !l.trim().is_empty()
            && l.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '_' || c == '#');
        if is_grid {
            let ch: Vec<char> = l.chars().collect();
            let mut k = 0;
            while k < ch.len() {
                if ch[k] == ' ' {
                    k += 1;
                    continue;
                }
                let mut e = k;
                while e < ch.len() && ch[e] != ' ' {
                    e += 1;
                }
                let run: String = ch[k..e].iter().collect();
                let col = k / 2;
                if run.chars().all(|c| c.is_ascii_digit()) {
                    cells.insert((row, col), (run.parse().ok(), None));
                } else if run == "_" || run == "#" {
                    cells.insert((row, col), (None, None));
                } else if run.chars().count() == 1 {
                    cells.insert((row, col), (None, run.chars().next()));
                }
                maxc = maxc.max(col + 1);
                k = e;
            }
            row += 1;
            maxr = row;
        } else if parse_clue(l).is_none() {
            rest.push(l);
        }
    }
    let clues: Vec<Clue> = lines.iter().filter_map(|l| parse_clue(l)).collect();
    if cells.is_empty() {
        return (render.to_string(), vec![]);
    }
    // grilă
    let avail = cv.w - 2.0 * M - 24.0;
    let cs = (avail / maxc as f32).clamp(18.0, 40.0);
    let (bw, bh) = (maxc as f32 * cs + 16.0, maxr as f32 * cs + 16.0);
    let ox = (cv.w - bw) / 2.0;
    let oy = cv.y;
    let ink = if th.dark {
        Color::hex(0x0c0a08)
    } else {
        Color::hex(0x2a2118)
    };
    cv.sc.push(Prim::Rect {
        x: ox,
        y: oy,
        w: bw,
        h: bh,
        r: 8.0,
        fill: Paint::VGrad(ink.lighten(0.08), ink),
        stroke: Some(Stroke {
            color: p.frame,
            w: 1.5,
        }),
        shadow: 9.0,
    });
    for r in 0..maxr {
        for c in 0..maxc {
            let x = ox + 8.0 + c as f32 * cs;
            let y = oy + 8.0 + r as f32 * cs;
            if let Some((num, ch)) = cells.get(&(r, c)) {
                let paper = if th.dark {
                    Color::hex(0xe8dfc8)
                } else {
                    Color::hex(0xfffaea)
                };
                cv.sc.rect_s(
                    x + 0.8,
                    y + 0.8,
                    cs - 1.6,
                    cs - 1.6,
                    2.0,
                    Paint::VGrad(paper, paper.darken(0.06)),
                    Stroke {
                        color: Color::hex(0x9a8a68),
                        w: 0.8,
                    },
                    0.0,
                );
                if let Some(n) = num {
                    cv.sc.text(
                        x + 3.5,
                        y + cs * 0.24,
                        &n.to_string(),
                        (cs * 0.3).max(8.0),
                        Color::hex(0x8b2e1d),
                        Align::Left,
                        true,
                    );
                }
                if let Some(c) = ch {
                    cv.sc.text(
                        x + cs / 2.0,
                        y + cs * 0.58,
                        &c.to_uppercase().to_string(),
                        cs * 0.55,
                        Color::hex(0x231c12),
                        Align::Center,
                        true,
                    );
                }
            }
        }
    }
    cv.y = oy + bh + 14.0;
    // indicii + variante
    let mut handled: Vec<String> = vec![];
    for (dname, d) in [("Orizontal →", 'o'), ("Vertical ↓", 'v')] {
        let cs_: Vec<&Clue> = clues.iter().filter(|c| c.dir == d).collect();
        if cs_.is_empty() {
            continue;
        }
        cv.sc.rect_s(
            M,
            cv.y,
            tw(dname, 13.0) + 26.0,
            24.0,
            12.0,
            Paint::VGrad(p.accent.lighten(0.15), p.accent.darken(0.2)),
            Stroke {
                color: p.accent.darken(0.4),
                w: 1.0,
            },
            2.0,
        );
        cv.sc.text(
            M + 13.0,
            cv.y + 12.5,
            dname,
            13.0,
            Color(255, 255, 255, 255),
            Align::Left,
            true,
        );
        cv.y += 32.0;
        for c in cs_ {
            let prefix = format!("{}{}:", c.num, c.dir);
            let words: Vec<&String> = legal.iter().filter(|m| m.starts_with(&prefix)).collect();
            let tl = wrap(&c.text, 13.0, cv.w - 2.0 * M - 70.0);
            let h0 = 12.0 + tl.len() as f32 * 17.0 + 22.0;
            let hh = h0 + if words.is_empty() { 0.0 } else { 32.0 };
            cv.sc.rect_s(
                M,
                cv.y,
                cv.w - 2.0 * M,
                hh,
                10.0,
                Paint::Solid(p.panel),
                Stroke {
                    color: p.panel_edge,
                    w: 1.0,
                },
                3.0,
            );
            cv.sc.circle_s(
                M + 22.0,
                cv.y + 24.0,
                14.0,
                Paint::Radial(p.accent.lighten(0.3), p.accent),
                Stroke {
                    color: Color(255, 255, 255, 120),
                    w: 1.0,
                },
                0.0,
            );
            cv.sc.text(
                M + 22.0,
                cv.y + 24.0,
                &c.num.to_string(),
                13.0,
                Color(255, 255, 255, 255),
                Align::Center,
                true,
            );
            for (k, l) in tl.iter().enumerate() {
                cv.sc.text(
                    M + 46.0,
                    cv.y + 16.0 + k as f32 * 17.0,
                    l,
                    13.0,
                    p.ink,
                    Align::Left,
                    false,
                );
            }
            // lungime ca pătrățele
            let sy = cv.y + 12.0 + tl.len() as f32 * 17.0 + 4.0;
            let box_ = (14.0_f32).min((cv.w - 2.0 * M - 70.0) / c.len.max(1) as f32 - 2.0);
            for k in 0..c.len {
                cv.sc.rect_s(
                    M + 46.0 + k as f32 * (box_ + 2.0),
                    sy,
                    box_,
                    box_,
                    2.0,
                    Paint::Solid(Color(255, 255, 255, 90)),
                    Stroke {
                        color: p.frame.a(160),
                        w: 0.8,
                    },
                    0.0,
                );
            }
            cv.sc.text(
                M + 46.0 + c.len as f32 * (box_ + 2.0) + 6.0,
                sy + box_ / 2.0,
                &c.cat,
                11.0,
                p.dim,
                Align::Left,
                false,
            );
            if !words.is_empty() {
                let mut x = M + 46.0;
                let y = cv.y + h0 + 2.0;
                let mut shown = 0;
                for m in &words {
                    let w_ = m.split_once(':').map(|x| x.1).unwrap_or("");
                    let w = tw(w_, 12.0) + 18.0;
                    if x + w > cv.w - M - 40.0 || shown >= 6 {
                        break;
                    }
                    cv.sc.rect_s(
                        x,
                        y,
                        w,
                        22.0,
                        11.0,
                        Paint::VGrad(p.panel, p.panel.mix(th.hint, 0.2)),
                        Stroke {
                            color: th.hint.a(170),
                            w: 1.1,
                        },
                        0.0,
                    );
                    cv.sc
                        .text(x + w / 2.0, y + 11.5, w_, 12.0, p.ink, Align::Center, false);
                    cv.sc.hit(
                        Shape::Rect(x, y, w, 22.0),
                        "",
                        Some((*m).clone()),
                        (*m).clone(),
                    );
                    x += w + 5.0;
                    shown += 1;
                }
                if words.len() > shown {
                    cv.sc.text(
                        x + 4.0,
                        y + 11.5,
                        &format!("+{}", words.len() - shown),
                        12.0,
                        p.dim,
                        Align::Left,
                        true,
                    );
                }
            }
            cv.y += hh + 7.0;
        }
    }
    handled.extend(
        legal
            .iter()
            .filter(|m| {
                m.split_once(':')
                    .is_some_and(|(a, _)| clues.iter().any(|c| format!("{}{}", c.num, c.dir) == a))
            })
            .cloned(),
    );
    (rest.join("\n"), handled)
}

// ═════════════════════════ Litere (tablă) ═════════════════════════

fn litere(cv: &mut Cv, render: &str) -> (String, Vec<String>) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let lines: Vec<&str> = render.lines().collect();
    let hdr = lines.iter().position(|l| {
        let t: Vec<&str> = l.split_whitespace().collect();
        t.len() >= 8
            && t.iter()
                .all(|x| x.len() == 1 && x.chars().all(|c| c.is_ascii_lowercase()))
    });
    let Some(h) = hdr else {
        return (render.to_string(), vec![]);
    };
    let cols: Vec<String> = lines[h].split_whitespace().map(|s| s.to_string()).collect();
    let nc = cols.len();
    let mut grid: Vec<(String, Vec<String>)> = vec![];
    let mut end = h + 1;
    while end < lines.len() {
        let t: Vec<&str> = lines[end].split_whitespace().collect();
        if t.len() == nc + 1 && t[0].chars().all(|c| c.is_ascii_digit()) {
            grid.push((
                t[0].to_string(),
                t[1..].iter().map(|s| s.to_string()).collect(),
            ));
            end += 1;
        } else {
            break;
        }
    }
    let mut rack: Vec<String> = vec![];
    let mut rest: Vec<&str> = vec![];
    for (i, l) in lines.iter().enumerate() {
        if i >= h && i < end {
            continue;
        }
        if l.trim_start().starts_with("(#") || l.trim_start().starts_with("(# ") {
            continue;
        }
        if l.trim_start().starts_with("Mâna") {
            if let Some((_, b)) = l.split_once(": ") {
                rack = b.split_whitespace().map(|s| s.to_string()).collect();
                continue;
            }
        }
        if i == 0 && !l.contains(':') && !l.contains('—') {
            continue;
        }
        rest.push(l);
    }
    let avail = cv.w - 2.0 * M - 40.0;
    let cs = (avail / nc as f32).clamp(14.0, 44.0);
    let bw = nc as f32 * cs + 36.0;
    let bh = grid.len() as f32 * cs + 36.0;
    let ox = (cv.w - bw) / 2.0;
    let oy = cv.y;
    let wood = th.wood_dark;
    cv.sc.push(Prim::Rect {
        x: ox,
        y: oy,
        w: bw,
        h: bh,
        r: 12.0,
        fill: Paint::VGrad(wood.lighten(0.1), wood.darken(0.25)),
        stroke: Some(Stroke {
            color: wood.darken(0.5),
            w: 1.5,
        }),
        shadow: 10.0,
    });
    let (gx, gy) = (ox + 18.0, oy + 18.0);
    let board = if th.dark {
        Color::hex(0x2c3a30)
    } else {
        Color::hex(0xdfe9d8)
    };
    cv.sc.rect(
        gx - 2.0,
        gy - 2.0,
        nc as f32 * cs + 4.0,
        grid.len() as f32 * cs + 4.0,
        3.0,
        Paint::Solid(board.darken(0.25)),
    );
    // etichete
    for (c, l) in cols.iter().enumerate() {
        cv.sc.text(
            gx + c as f32 * cs + cs / 2.0,
            oy + 9.0,
            l,
            10.0,
            Color::hex(0xf0e2c0),
            Align::Center,
            true,
        );
    }
    for (r, (n, _)) in grid.iter().enumerate() {
        cv.sc.text(
            ox + 9.0,
            gy + r as f32 * cs + cs / 2.0,
            n,
            10.0,
            Color::hex(0xf0e2c0),
            Align::Center,
            true,
        );
    }
    for (r, (rn, row)) in grid.iter().enumerate() {
        for (c, t) in row.iter().enumerate() {
            let x = gx + c as f32 * cs;
            let y = gy + r as f32 * cs;
            let name = format!("{}{}", cols[c], rn);
            let ch = t.chars().next().unwrap_or('.');
            let prem: Option<(Color, &str)> = match ch {
                '#' => Some((Color::hex(0xc8453a), "3C")),
                '+' => Some((Color::hex(0xe99aa0), "2C")),
                'x' => Some((Color::hex(0x4a7ab8), "3L")),
                '-' => Some((Color::hex(0x9ccbe0), "2L")),
                '*' => Some((Color::hex(0xe0a840), "")),
                _ => None,
            };
            let base = prem.map(|x| x.0).unwrap_or(board);
            cv.sc.rect_s(
                x + 0.7,
                y + 0.7,
                cs - 1.4,
                cs - 1.4,
                2.0,
                Paint::VGrad(base.lighten(0.08), base.darken(0.06)),
                Stroke {
                    color: board.darken(0.35).a(160),
                    w: 0.7,
                },
                0.0,
            );
            if let Some((_, lab)) = prem {
                if ch == '*' {
                    let st: Vec<(f32, f32)> = (0..10)
                        .map(|i| {
                            let a = -std::f32::consts::FRAC_PI_2
                                + i as f32 * std::f32::consts::PI / 5.0;
                            let rr = if i % 2 == 1 { cs * 0.17 } else { cs * 0.36 };
                            (x + cs / 2.0 + a.cos() * rr, y + cs / 2.0 + a.sin() * rr)
                        })
                        .collect();
                    cv.sc.push(Prim::Poly {
                        pts: st,
                        fill: Paint::Solid(Color::hex(0xfff3c4)),
                        stroke: None,
                        shadow: 0.0,
                    });
                } else if cs >= 22.0 {
                    cv.sc.text(
                        x + cs / 2.0,
                        y + cs / 2.0 + 0.5,
                        lab,
                        (cs * 0.3).max(8.0),
                        Color(255, 255, 255, 215),
                        Align::Center,
                        true,
                    );
                }
            }
            let is_letter = ch.is_alphabetic();
            let st = state_of(cv, &name);
            if st == State::Last {
                cv.sc.rect(x, y, cs, cs, 2.0, Paint::Solid(th.last.a(120)));
            }
            if is_letter {
                let blank = ch.is_lowercase();
                let tile = if blank {
                    Color::hex(0xf3ead2)
                } else {
                    Color::hex(0xf0cf8a)
                };
                cv.sc.rect_s(
                    x + 1.5,
                    y + 1.2,
                    cs - 3.0,
                    cs - 3.0,
                    cs * 0.14,
                    Paint::VGrad(tile.lighten(0.2), tile.darken(0.1)),
                    Stroke {
                        color: Color::hex(0x8a5a1c),
                        w: 1.0,
                    },
                    2.0,
                );
                let col = if blank {
                    Color::hex(0xa8431f)
                } else {
                    Color::hex(0x2a1c0a)
                };
                cv.sc.text(
                    x + cs / 2.0,
                    y + cs / 2.0 + 0.5,
                    &ch.to_uppercase().to_string(),
                    cs * 0.56,
                    col,
                    Align::Center,
                    true,
                );
            }
            if matches!(st, State::Hint | State::Selected) {
                let rc = if st == State::Hint { th.hint } else { th.last };
                cv.sc.push(Prim::Rect {
                    x: x + 1.0,
                    y: y + 1.0,
                    w: cs - 2.0,
                    h: cs - 2.0,
                    r: 3.0,
                    fill: Paint::Solid(rc.a(50)),
                    stroke: Some(Stroke { color: rc, w: 2.2 }),
                    shadow: 0.0,
                });
            }
            add_hit(cv, Shape::Rect(x, y, cs, cs), &name);
        }
    }
    cv.y = oy + bh + 8.0;
    // legendă compactă
    cv.sc.text(
        M + 4.0,
        cv.y + 6.0,
        "C = cuvânt, L = literă (×3 / ×2); literă roșie = blank",
        11.0,
        p.dim,
        Align::Left,
        false,
    );
    cv.y += 20.0;
    if !rack.is_empty() {
        label(cv, M + 4.0, cv.y + 8.0, "Rastelul tău");
        cv.y += 18.0;
        let ts = 40.0;
        let n = rack.len() as f32;
        let w = n * (ts + 6.0) + 12.0;
        let x0 = M + 4.0;
        cv.sc.rect_s(
            x0,
            cv.y,
            w,
            ts + 18.0,
            10.0,
            Paint::VGrad(wood.lighten(0.15), wood.darken(0.2)),
            Stroke {
                color: wood.darken(0.5),
                w: 1.2,
            },
            4.0,
        );
        for (i, t) in rack.iter().enumerate() {
            let x = x0 + 9.0 + i as f32 * (ts + 6.0);
            let y = cv.y + 7.0;
            let blank = t == "_";
            cv.sc.rect_s(
                x,
                y,
                ts,
                ts,
                7.0,
                Paint::VGrad(Color::hex(0xf9e2a8), Color::hex(0xdcb468)),
                Stroke {
                    color: Color::hex(0x8a5a1c),
                    w: 1.0,
                },
                3.0,
            );
            if blank {
                cv.sc.text(
                    x + ts / 2.0,
                    y + ts / 2.0,
                    "·",
                    22.0,
                    Color::hex(0xa8431f),
                    Align::Center,
                    true,
                );
            } else {
                cv.sc.text(
                    x + ts / 2.0,
                    y + ts / 2.0 + 0.5,
                    t,
                    22.0,
                    Color::hex(0x2a1c0a),
                    Align::Center,
                    true,
                );
            }
        }
        cv.y += ts + 26.0;
    }
    (rest.join("\n"), vec![])
}

// ═════════════════════════ Perquackey ═════════════════════════

fn perquackey(cv: &mut Cv, render: &str) -> (String, Vec<String>) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let mut letters: Vec<String> = vec![];
    let mut taken: Vec<String> = vec![];
    let mut rest: Vec<&str> = vec![];
    for l in render.lines() {
        let t = l.trim();
        if let Some(b) = t.strip_prefix("Zaruri:") {
            letters = b.split_whitespace().map(|s| s.to_string()).collect();
        } else if let Some(b) = t.strip_prefix("Cuvinte luate:") {
            taken = b
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        } else {
            rest.push(l);
        }
    }
    if !letters.is_empty() {
        label(cv, M + 4.0, cv.y + 8.0, "Zarurile cu litere");
        cv.y += 18.0;
        let s = 38.0_f32.min((cv.w - 2.0 * M - 30.0) / (letters.len() as f32 * 1.12));
        let per = (((cv.w - 2.0 * M - 30.0) / (s * 1.12)).floor() as usize).max(1);
        let rows = letters.len().div_ceil(per);
        let w = per.min(letters.len()) as f32 * s * 1.12 + 22.0;
        let h = rows as f32 * s * 1.15 + 18.0;
        cv.sc.push(Prim::Rect {
            x: M,
            y: cv.y,
            w,
            h,
            r: 14.0,
            fill: Paint::VGrad(th.wood_dark.lighten(0.1), th.wood_dark.darken(0.2)),
            stroke: Some(Stroke {
                color: th.wood_dark.darken(0.5),
                w: 1.5,
            }),
            shadow: 6.0,
        });
        cv.sc.push(Prim::Rect {
            x: M + 6.0,
            y: cv.y + 6.0,
            w: w - 12.0,
            h: h - 12.0,
            r: 9.0,
            fill: Paint::Radial(th.felt.lighten(0.15), th.felt.darken(0.2)),
            stroke: None,
            shadow: 0.0,
        });
        for (i, t) in letters.iter().enumerate() {
            let (c, r) = (i % per, i / per);
            let x = M + 11.0 + c as f32 * s * 1.12;
            let y = cv.y + 10.0 + r as f32 * s * 1.15;
            cv.sc.rect_s(
                x,
                y,
                s,
                s,
                s * 0.2,
                Paint::VGrad(Color::hex(0xfffaec), Color::hex(0xe3d5b4)),
                Stroke {
                    color: Color::hex(0x7a6a48),
                    w: 1.0,
                },
                3.0,
            );
            cv.sc.text(
                x + s / 2.0,
                y + s / 2.0 + 0.5,
                t,
                s * 0.58,
                Color::hex(0x231c12),
                Align::Center,
                true,
            );
        }
        cv.y += h + 10.0;
    }
    if !taken.is_empty() {
        label(cv, M + 4.0, cv.y + 8.0, "Cuvinte luate");
        cv.y += 16.0;
        let items: Vec<(String, bool)> = taken.into_iter().map(|t| (t, true)).collect();
        chip_row(cv, &items);
    }
    let _ = p;
    (rest.join("\n"), vec![])
}

// ═════════════════════════ Spânzurătoarea ═════════════════════════

fn hangman(cv: &mut Cv, render: &str, legal: &[String]) -> (String, Vec<String>) {
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let mut word = String::new();
    let (mut miss, mut maxm) = (0u32, 7u32);
    let mut tried = String::new();
    let mut rest: Vec<&str> = vec![];
    for l in render.lines() {
        let t = l.trim();
        if t.starts_with("Cuvânt:") {
            let after = t.trim_start_matches("Cuvânt:").trim();
            let (w, tail) = after.split_once("Greșeli:").unwrap_or((after, ""));
            word = w.trim().to_string();
            let (m, tr) = tail.split_once("Încercate:").unwrap_or((tail, ""));
            if let Some((a, b)) = m.trim().split_once('/') {
                miss = a.trim().parse().unwrap_or(0);
                maxm = b.trim().parse().unwrap_or(7);
            }
            tried = tr.trim().to_string();
        } else {
            rest.push(l);
        }
    }
    if word.is_empty() {
        return (render.to_string(), vec![]);
    }
    // spânzurătoarea
    let (gx, gy, gw, gh) = (M, cv.y, 150.0_f32, 150.0_f32);
    let ink = p.ink;
    cv.sc.rect_s(
        gx,
        gy,
        gw + 0.0,
        gh,
        12.0,
        Paint::VGrad(p.panel, p.panel.mix(p.accent, 0.08)),
        Stroke {
            color: p.panel_edge,
            w: 1.0,
        },
        4.0,
    );
    let wood = th.wood_dark;
    cv.sc.rect(
        gx + 18.0,
        gy + gh - 18.0,
        100.0,
        8.0,
        3.0,
        Paint::Solid(wood),
    );
    cv.sc.rect(
        gx + 40.0,
        gy + 16.0,
        7.0,
        gh - 32.0,
        2.0,
        Paint::Solid(wood),
    );
    cv.sc
        .rect(gx + 40.0, gy + 16.0, 62.0, 7.0, 2.0, Paint::Solid(wood));
    cv.sc
        .line(gx + 40.0, gy + 56.0, gx + 64.0, gy + 23.0, 4.0, wood);
    let stage = (miss * 7 / maxm.max(1)).min(7) as i32;
    let (hx, hy) = (gx + 98.0, gy + 38.0);
    if stage >= 1 {
        cv.sc
            .line(hx, gy + 23.0, hx, hy - 12.0, 2.0, Color::hex(0x8a6a3a));
        cv.sc.push(Prim::Circle {
            x: hx,
            y: hy,
            r: 13.0,
            fill: Paint::Radial(Color::hex(0xf6dcb8), Color::hex(0xdcb184)),
            stroke: Some(Stroke { color: ink, w: 2.0 }),
            shadow: 0.0,
        });
    }
    if stage >= 2 {
        cv.sc.line(hx, hy + 13.0, hx, hy + 50.0, 3.0, ink);
    }
    if stage >= 3 {
        cv.sc.line(hx, hy + 22.0, hx - 20.0, hy + 40.0, 3.0, ink);
    }
    if stage >= 4 {
        cv.sc.line(hx, hy + 22.0, hx + 20.0, hy + 40.0, 3.0, ink);
    }
    if stage >= 5 {
        cv.sc.line(hx, hy + 50.0, hx - 17.0, hy + 78.0, 3.0, ink);
    }
    if stage >= 6 {
        cv.sc.line(hx, hy + 50.0, hx + 17.0, hy + 78.0, 3.0, ink);
    }
    if stage >= 7 {
        cv.sc.line(hx - 6.0, hy - 5.0, hx - 2.0, hy - 1.0, 1.6, ink);
        cv.sc.line(hx - 2.0, hy - 5.0, hx - 6.0, hy - 1.0, 1.6, ink);
        cv.sc.line(hx + 2.0, hy - 5.0, hx + 6.0, hy - 1.0, 1.6, ink);
        cv.sc.line(hx + 6.0, hy - 5.0, hx + 2.0, hy - 1.0, 1.6, ink);
    }
    // cuvântul
    let slots: Vec<char> = word
        .split_whitespace()
        .filter_map(|t| t.chars().next())
        .collect();
    let rx = gx + gw + 14.0;
    let avail = cv.w - rx - M;
    let ls = (avail / slots.len().max(1) as f32 - 4.0).clamp(18.0, 34.0);
    let per = (((avail + 4.0) / (ls + 4.0)).floor() as usize).max(1);
    for (i, ch) in slots.iter().enumerate() {
        let (c, r) = (i % per, i / per);
        let x = rx + c as f32 * (ls + 4.0);
        let y = gy + 20.0 + r as f32 * (ls + 14.0);
        if *ch == '_' {
            cv.sc.line(x, y + ls, x + ls, y + ls, 3.0, ink);
        } else {
            cv.sc.text(
                x + ls / 2.0,
                y + ls * 0.5,
                &ch.to_uppercase().to_string(),
                ls * 0.85,
                ink,
                Align::Center,
                true,
            );
            cv.sc.line(x, y + ls, x + ls, y + ls, 2.0, p.dim);
        }
    }
    let rows_w = slots.len().div_ceil(per) as f32 * (ls + 14.0);
    // greșeli ca inimi/puncte
    let my = gy + 28.0 + rows_w;
    for k in 0..maxm {
        let on = k < miss;
        cv.sc.circle_s(
            rx + 8.0 + k as f32 * 20.0,
            my + 8.0,
            7.0,
            Paint::Radial(
                if on {
                    th.bad.lighten(0.3)
                } else {
                    Color(255, 255, 255, 60)
                },
                if on { th.bad } else { Color(0, 0, 0, 25) },
            ),
            Stroke {
                color: p.frame.a(160),
                w: 1.0,
            },
            0.0,
        );
    }
    cv.sc.text(
        rx,
        my + 28.0,
        &format!("Greșeli {miss}/{maxm}"),
        12.0,
        p.dim,
        Align::Left,
        true,
    );
    cv.y = gy + gh + 12.0;
    // tastatura
    let mut keys: Vec<char> = legal
        .iter()
        .filter_map(|m| m.strip_prefix("litera "))
        .filter_map(|s| s.chars().next())
        .collect();
    for c in tried.chars().filter(|c| c.is_alphabetic()) {
        if !keys.contains(&c) {
            keys.push(c);
        }
    }
    keys.sort();
    keys.dedup();
    let ks = 36.0_f32.min((cv.w - 2.0 * M) / 9.0 - 4.0).max(24.0);
    let per_k = (((cv.w - 2.0 * M + 4.0) / (ks + 4.0)).floor() as usize).max(1);
    let mut handled = vec![];
    for (i, k) in keys.iter().enumerate() {
        let (c, r) = (i % per_k, i / per_k);
        let x = M + c as f32 * (ks + 4.0);
        let y = cv.y + r as f32 * (ks + 4.0);
        let mv = format!("litera {k}");
        let legal_k = legal.contains(&mv);
        let used = tried.contains(*k);
        let fill = if used { Color(0, 0, 0, 25) } else { p.panel };
        cv.sc.rect_s(
            x,
            y,
            ks,
            ks,
            8.0,
            Paint::VGrad(
                fill.lighten(0.04),
                fill.mix(p.accent, if legal_k { 0.12 } else { 0.0 }),
            ),
            Stroke {
                color: if legal_k {
                    th.hint.a(180)
                } else {
                    p.panel_edge
                },
                w: if legal_k { 1.5 } else { 1.0 },
            },
            if legal_k { 2.0 } else { 0.0 },
        );
        cv.sc.text(
            x + ks / 2.0,
            y + ks / 2.0 + 0.5,
            &k.to_uppercase().to_string(),
            ks * 0.5,
            if used { p.dim.a(130) } else { p.ink },
            Align::Center,
            true,
        );
        if legal_k {
            cv.sc
                .hit(Shape::Rect(x, y, ks, ks), "", Some(mv.clone()), mv.clone());
            handled.push(mv);
        }
    }
    cv.y += keys.len().div_ceil(per_k) as f32 * (ks + 4.0) + 10.0;
    (rest.join("\n"), handled)
}
