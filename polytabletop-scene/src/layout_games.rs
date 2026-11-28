//! Tabele recunoscute după id (formate de text proprii): Sudoku (cu candidați clicabili),
//! Bătălia navală (două oceane) și jocurile cu rânduri de gropi (Bao, Hus, Omweso, Toguz).
use crate::layout::{tw, Cv, M};
use crate::layout_board::*;
use crate::scene::*;

pub fn handles(id: &str) -> bool {
    matches!(
        id,
        "sudoku" | "battleship" | "bao" | "hus" | "omweso" | "toguz"
    )
}

/// Desenează tabla; întoarce textul rămas (subsol) sau `None` dacă starea nu are formatul așteptat.
pub fn draw(cv: &mut Cv, id: &str, render: &str, legal: &[String]) -> Option<String> {
    match id {
        "sudoku" => sudoku(cv, render, legal),
        "battleship" => battleship(cv, render, legal),
        "bao" | "hus" | "omweso" | "toguz" => pit_rows(cv, render),
        _ => None,
    }
}

fn digit_row(l: &str) -> Option<Vec<char>> {
    let t = l.trim();
    let mut it = t.splitn(2, '|');
    let lab = it.next()?.trim();
    let rest = it.next()?;
    if lab.len() != 1 || !lab.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let cells: Vec<char> = rest
        .split('|')
        .flat_map(|seg| seg.split_whitespace())
        .filter_map(|t| t.chars().next())
        .collect();
    (cells.len() == 9).then_some(cells)
}

fn sudoku(cv: &mut Cv, render: &str, legal: &[String]) -> Option<String> {
    let mut rows: Vec<Vec<char>> = vec![];
    let mut foot = vec![];
    for l in render.lines() {
        if let Some(r) = digit_row(l) {
            rows.push(r);
        } else {
            let t = l.trim();
            let is_board = t.starts_with('+')
                || (t.split_whitespace().count() == 9
                    && t.split_whitespace()
                        .all(|x| x.len() == 1 && x.chars().all(|c| c.is_ascii_digit())));
            if !t.is_empty() && !is_board {
                foot.push(t.to_string());
            }
        }
    }
    if rows.len() != 9 {
        return None;
    }
    let g = geo(cv, 9, 9, 12.0, 62.0);
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    let paper = if th.dark {
        Color::hex(0x34302a)
    } else {
        Color::hex(0xfbf5e4)
    };
    board_frame(cv, &g, paper);
    // candidați: r<r>c<c>=<d>
    let mut cand: std::collections::HashMap<(usize, usize), Vec<(u8, String)>> = Default::default();
    for m in legal {
        let b = m.as_bytes();
        if b.len() == 6 && b[0] == b'r' && b[2] == b'c' && b[4] == b'=' {
            let (r, c, d) = ((b[1] - b'0') as usize, (b[3] - b'0') as usize, b[5] - b'0');
            cand.entry((r, c)).or_default().push((d, m.clone()));
        }
    }
    let ink = if th.dark {
        Color::hex(0xe8dfc8)
    } else {
        Color::hex(0x2a2118)
    };
    for (r, row) in rows.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            let (x, y) = g.tl(c, r);
            let boxed = ((r / 3) + (c / 3)) % 2 == 1;
            if boxed {
                cv.sc.rect(
                    x,
                    y,
                    g.cs,
                    g.cs,
                    0.0,
                    Paint::Solid(p.frame.a(if th.dark { 46 } else { 30 })),
                );
            }
            if ch.is_ascii_digit() && ch != '0' {
                let (cx, cy) = g.c(c, r);
                cv.sc.text(
                    cx,
                    cy + 1.0,
                    &ch.to_string(),
                    g.cs * 0.6,
                    ink,
                    Align::Center,
                    true,
                );
            } else if let Some(v) = cand.get(&(r + 1, c + 1)) {
                let sub = g.cs / 3.0;
                for (d, mv) in v {
                    let k = (*d as usize).saturating_sub(1);
                    let (sx, sy) = (x + (k % 3) as f32 * sub, y + (k / 3) as f32 * sub);
                    cv.sc.text(
                        sx + sub / 2.0,
                        sy + sub / 2.0,
                        &d.to_string(),
                        (sub * 0.78).max(7.0),
                        th.accent2.mix(ink, 0.15),
                        Align::Center,
                        false,
                    );
                    cv.sc.hit(
                        Shape::Rect(sx, sy, sub, sub),
                        "",
                        Some(mv.clone()),
                        mv.clone(),
                    );
                    for t in cv.cx.tk.tokens(mv).0 {
                        cv.claimed.insert(t);
                    }
                }
            }
        }
    }
    // linii: subțiri pe celule, groase pe blocuri
    for i in 0..=9 {
        let thick = i % 3 == 0;
        let w = if thick { 2.4 } else { 0.8 };
        let col = if thick {
            p.frame.darken(0.2)
        } else {
            p.frame.a(150)
        };
        let x = g.ox + i as f32 * g.cs;
        let y = g.oy + i as f32 * g.cs;
        cv.sc.line(x, g.oy, x, g.oy + 9.0 * g.cs, w, col);
        cv.sc.line(g.ox, y, g.ox + 9.0 * g.cs, y, w, col);
    }
    // etichete rânduri/coloane
    let lc = label_color(cv);
    let size = (g.cs * 0.3).clamp(9.0, 13.0);
    let fm = g.ox - g.fx;
    for k in 0..9 {
        cv.sc.text(
            g.ox + (k as f32 + 0.5) * g.cs,
            g.oy + 9.0 * g.cs + fm * 0.5,
            &(k + 1).to_string(),
            size,
            lc,
            Align::Center,
            true,
        );
        cv.sc.text(
            g.fx + fm * 0.5,
            g.oy + (k as f32 + 0.5) * g.cs,
            &(k + 1).to_string(),
            size,
            lc,
            Align::Center,
            true,
        );
    }
    finish(cv, &g);
    Some(foot.join("\n"))
}

// ───────────────────────── Bătălia navală ─────────────────────────

fn grid_line(l: &str) -> Option<(Vec<char>, Vec<char>)> {
    let t: Vec<&str> = l.split_whitespace().collect();
    if t.len() != 22
        || !t[0].chars().all(|c| c.is_ascii_digit())
        || !t[11].chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let a: Vec<char> = t[1..11].iter().filter_map(|x| x.chars().next()).collect();
    let b: Vec<char> = t[12..22].iter().filter_map(|x| x.chars().next()).collect();
    (a.len() == 10 && b.len() == 10).then_some((a, b))
}

fn battleship(cv: &mut Cv, render: &str, legal: &[String]) -> Option<String> {
    let mut left: Vec<Vec<char>> = vec![];
    let mut right: Vec<Vec<char>> = vec![];
    let mut foot = vec![];
    let mut titles = ("Flota ta".to_string(), "Loviturile tale".to_string());
    for l in render.lines() {
        if let Some((a, b)) = grid_line(l) {
            left.push(a);
            right.push(b);
        } else if l.trim_start().starts_with("Flota ta") {
            let t = l.trim();
            if let Some((a, b)) = t.split_once("  ") {
                titles = (a.trim().to_string(), b.trim().to_string());
            }
        } else {
            let t = l.trim();
            let hdr =
                t.split_whitespace().count() == 20 && t.split_whitespace().all(|x| x.len() == 1);
            if !t.is_empty() && !hdr {
                foot.push(t.to_string());
            }
        }
    }
    if left.len() != 10 {
        return None;
    }
    let placing = legal
        .iter()
        .any(|m| m.len() == 3 && matches!(m.as_bytes()[2], b'h' | b'v'));
    let wide = cv.w >= 700.0;
    let th = cv.cx.th;
    let p = cv.cx.pal.clone();
    let names: Vec<String> = (0..10)
        .flat_map(|r| (0..10).map(move |c| format!("{}{}", (b'a' + c as u8) as char, r + 1)))
        .collect();
    let mut boards: Vec<(Geo, &Vec<Vec<char>>, bool, String)> = vec![];
    if wide {
        let avail = (cv.w - 2.0 * M - 24.0) / 2.0;
        let cs = ((avail - 40.0) / 10.0).clamp(14.0, 40.0);
        let bw = 10.0 * cs + 36.0;
        let y = cv.y + 22.0;
        let x0 = (cv.w - 2.0 * bw - 12.0) / 2.0;
        for (i, (g, t)) in [(&left, &titles.0), (&right, &titles.1)]
            .into_iter()
            .enumerate()
        {
            let fx = x0 + i as f32 * (bw + 12.0);
            boards.push((
                Geo {
                    ox: fx + 18.0,
                    oy: y + 18.0,
                    cs,
                    cols: 10,
                    rows: 10,
                    fx,
                    fy: y,
                    bw,
                    bh: 10.0 * cs + 36.0,
                },
                g,
                i == 0,
                t.clone(),
            ));
        }
    } else {
        for (i, (g, t)) in [(&left, &titles.0), (&right, &titles.1)]
            .into_iter()
            .enumerate()
        {
            let gg = geo(cv, 10, 10, 18.0, 36.0);
            let fy = cv.y + 22.0;
            let gg = Geo {
                fy,
                oy: fy + 18.0,
                ..gg
            };
            boards.push((gg, g, i == 0, t.clone()));
            cv.y = fy + gg.bh + 4.0 - 2.0;
        }
    }
    let sea = if th.dark {
        Color::hex(0x1c4a66)
    } else {
        Color::hex(0x6fb4d4)
    };
    let max_y = boards
        .iter()
        .map(|b| b.0.fy + b.0.bh)
        .fold(0.0f32, f32::max);
    for (g, cells, own, title) in &boards {
        cv.sc.text(
            g.fx + 4.0,
            g.fy - 10.0,
            title,
            12.0,
            p.dim,
            Align::Left,
            true,
        );
        frame_rect(
            cv,
            g.fx,
            g.fy,
            g.bw,
            g.bh,
            (g.ox - 3.0, g.oy - 3.0, 10.0 * g.cs + 6.0, 10.0 * g.cs + 6.0),
            sea,
        );
        // valuri
        for r in 0..10 {
            for c in 0..10 {
                let (x, y) = g.tl(c, r);
                cv.sc.rect(
                    x + 0.5,
                    y + 0.5,
                    g.cs - 1.0,
                    g.cs - 1.0,
                    2.0,
                    Paint::VGrad(sea.lighten(0.08).a(120), sea.darken(0.1).a(120)),
                );
            }
        }
        let gl = Color(255, 255, 255, 46);
        for k in 0..=10 {
            cv.sc.line(
                g.ox + k as f32 * g.cs,
                g.oy,
                g.ox + k as f32 * g.cs,
                g.oy + 10.0 * g.cs,
                0.8,
                gl,
            );
            cv.sc.line(
                g.ox,
                g.oy + k as f32 * g.cs,
                g.ox + 10.0 * g.cs,
                g.oy + k as f32 * g.cs,
                0.8,
                gl,
            );
        }
        let active = if placing { *own } else { !*own };
        for r in 0..10 {
            for c in 0..10 {
                let ch = cells[r][c];
                let (x, y) = g.tl(c, r);
                let (cx, cy) = g.c(c, r);
                let name = &names[r * 10 + c];
                match ch {
                    'S' => {
                        cv.sc.rect(
                            x + 2.0,
                            y + g.cs * 0.2,
                            g.cs - 4.0,
                            g.cs * 0.6,
                            g.cs * 0.28,
                            Paint::VGrad(Color::hex(0xc9d1d8), Color::hex(0x6d7882)),
                        );
                    }
                    '#' => {
                        cv.sc.rect(
                            x + 2.0,
                            y + g.cs * 0.2,
                            g.cs - 4.0,
                            g.cs * 0.6,
                            g.cs * 0.28,
                            Paint::VGrad(Color::hex(0x4b4f55), Color::hex(0x1d1f22)),
                        );
                        cv.sc.line(
                            cx - g.cs * 0.22,
                            cy - g.cs * 0.22,
                            cx + g.cs * 0.22,
                            cy + g.cs * 0.22,
                            2.4,
                            Color::hex(0xe0742a),
                        );
                        cv.sc.line(
                            cx - g.cs * 0.22,
                            cy + g.cs * 0.22,
                            cx + g.cs * 0.22,
                            cy - g.cs * 0.22,
                            2.4,
                            Color::hex(0xe0742a),
                        );
                    }
                    'X' => {
                        cv.sc.circle_s(
                            cx,
                            cy,
                            g.cs * 0.3,
                            Paint::Radial(Color::hex(0xffd36a), Color::hex(0xd8352b)),
                            Stroke {
                                color: Color::hex(0x7a1410),
                                w: 1.2,
                            },
                            0.0,
                        );
                    }
                    'o' => {
                        cv.sc.circle_s(
                            cx,
                            cy,
                            g.cs * 0.18,
                            Paint::None,
                            Stroke {
                                color: Color(255, 255, 255, 220),
                                w: 1.8,
                            },
                            0.0,
                        );
                    }
                    _ => {}
                }
                if active {
                    let st = stt(cv, name);
                    if st == State::Hint {
                        cv.sc.circle(cx, cy, g.cs * 0.09, Paint::Solid(th.hint));
                    }
                    hit_rect(cv, x, y, g.cs, g.cs, name);
                }
            }
        }
        let lc = label_color(cv);
        for k in 0..10 {
            cv.sc.text(
                g.ox + (k as f32 + 0.5) * g.cs,
                g.fy + g.bh - 9.0,
                &((b'a' + k as u8) as char).to_string(),
                9.5,
                lc,
                Align::Center,
                true,
            );
            cv.sc.text(
                g.fx + 9.0,
                g.oy + (k as f32 + 0.5) * g.cs,
                &(k + 1).to_string(),
                9.5,
                lc,
                Align::Center,
                true,
            );
        }
    }
    cv.y = max_y + 10.0;
    Some(foot.join("\n"))
}

// ───────────────────────── rânduri de gropi ─────────────────────────

fn pit_line(l: &str) -> Option<(String, Vec<i32>)> {
    let toks: Vec<&str> = l.split_whitespace().collect();
    let first_num = toks
        .iter()
        .position(|t| t.trim_end_matches(':').parse::<i32>().is_ok())?;
    let nums: Vec<i32> = toks[first_num..]
        .iter()
        .map_while(|t| t.parse::<i32>().ok())
        .collect();
    if nums.len() < 5 || first_num == 0 {
        return None;
    }
    let label = toks[..first_num].join(" ");
    if label.contains("coloane") || label.contains("numerele") {
        return None;
    }
    // toguz: „J2: 11 11 … kazan 10” – numerele sunt cele 9 gropi
    Some((label, nums))
}

fn pit_rows(cv: &mut Cv, render: &str) -> Option<String> {
    let mut rows: Vec<(String, Vec<i32>)> = vec![];
    let mut foot = vec![];
    for l in render.lines() {
        match pit_line(l) {
            Some(r) => rows.push(r),
            None => {
                let t = l.trim();
                if !t.is_empty() {
                    foot.push(t.to_string());
                }
            }
        }
    }
    if rows.len() < 2 || rows.len() > 4 {
        return None;
    }
    let n = rows.iter().map(|r| r.1.len()).max().unwrap_or(8);
    let g = geo(cv, n, rows.len(), 18.0, 62.0);
    let p = cv.cx.pal.clone();
    let wood = p.sq_a.mix(Color::hex(0xb98649), 0.6);
    board_frame(cv, &g, wood);
    let pit = Paint::Radial(Color::hex(0x2c1a0b), Color::hex(0x6a4424));
    for (ri, (lab, nums)) in rows.iter().enumerate() {
        let mine = ri >= rows.len() / 2;
        for (ci, &k) in nums.iter().enumerate() {
            let (cx, cy) = g.c(ci, ri);
            cv.sc.push(Prim::Circle {
                x: cx,
                y: cy,
                r: g.cs * 0.43,
                fill: pit,
                stroke: Some(Stroke {
                    color: Color(255, 255, 255, 40),
                    w: 1.2,
                }),
                shadow: 0.0,
            });
            let shown = k.clamp(0, 16) as usize;
            for i in 0..shown {
                let a = i as f32 * 2.399;
                let rad = g.cs * 0.43 * 0.62 * ((i as f32 + 0.5) / shown.max(1) as f32).sqrt();
                let col = th_seed(cv, i);
                cv.sc.push(Prim::Circle {
                    x: cx + a.cos() * rad,
                    y: cy + a.sin() * rad - 1.0,
                    r: (g.cs * 0.075).max(2.5),
                    fill: Paint::Radial(col.lighten(0.45), col),
                    stroke: Some(Stroke {
                        color: Color(0, 0, 0, 70),
                        w: 0.7,
                    }),
                    shadow: 0.0,
                });
            }
            cv.sc.text(
                cx,
                cy + g.cs * 0.3,
                &k.to_string(),
                (g.cs * 0.26).clamp(9.0, 16.0),
                Color::hex(0xf5ecd9),
                Align::Center,
                true,
            );
        }
        let _ = (mine, lab);
        cv.sc.text(
            g.fx + 9.0,
            g.c(0, ri).1,
            &lab.chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .take(2)
                .collect::<String>(),
            9.5,
            label_color(cv),
            Align::Center,
            true,
        );
    }
    finish(cv, &g);
    let _ = tw("", 1.0);
    Some(foot.join("\n"))
}

fn th_seed(cv: &Cv, i: usize) -> Color {
    cv.cx.th.tint(i % 4 + 1).lighten(0.15)
}
