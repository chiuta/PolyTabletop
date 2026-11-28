//! Jocuri de strategie (familia `strategy`): bară de stare cu pista turelor, panouri de jucător
//! cu resurse ca pictograme și hărți-graf (teritorii / noduri / muchii) desenate cu proprietari.
//! Restul textului trece prin scena generică (liste de piață, grile etc.).
use crate::gfx::{self, fit, icon, icon_for_key, pill_w, Icon};
use crate::layout::{tw, wrap, Cv, M};
use crate::scene::*;

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub id: usize,
    pub owner: Option<bool>,
    /// număr mare în nod
    pub big: String,
    /// etichetă mică (valoare)
    pub small: String,
    pub fort: bool,
    pub adj: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub idx: usize,
    pub a: usize,
    pub b: usize,
    pub owner: Option<bool>,
    pub cost: String,
}

fn list_after_arrow(s: &str) -> Vec<usize> {
    let Some(i) = s.find("-> [") else {
        return vec![];
    };
    let inner = &s[i + 4..];
    let inner = inner.split(']').next().unwrap_or("");
    inner
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect()
}

fn owner_word(w: &str) -> Option<Option<bool>> {
    match w {
        "J1" => Some(Some(true)),
        "J2" => Some(Some(false)),
        "--" | "—" | "-" => Some(None),
        _ => None,
    }
}

fn after_key<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let i = s.find(key)?;
    Some(s[i + key.len()..].trim_start())
}

fn num_prefix(s: &str) -> String {
    s.chars().take_while(|c| c.is_ascii_digit()).collect()
}

/// (noduri, muchii, indexuri de linii consumate)
pub fn parse_graph(lines: &[&str]) -> (Vec<Node>, Vec<Edge>, Vec<usize>) {
    let mut nodes: Vec<Node> = vec![];
    let mut edges: Vec<Edge> = vec![];
    let mut used = vec![];
    for (li, raw) in lines.iter().enumerate() {
        let t = raw.trim();
        // F1: „[ 0] J1  1 stindarde val2 fort -> [1, 5, 9]”
        if t.starts_with('[') && t.contains("-> [") {
            if let Some(ci) = t.find(']') {
                if let Ok(id) = t[1..ci].trim().parse::<usize>() {
                    let rest = t[ci + 1..].trim();
                    let w: Vec<&str> = rest.split_whitespace().collect();
                    let owner = w.first().and_then(|x| owner_word(x)).unwrap_or(None);
                    let big = w
                        .get(1)
                        .map(|x| x.to_string())
                        .filter(|x| x.chars().all(|c| c.is_ascii_digit()))
                        .unwrap_or_default();
                    let small = w
                        .iter()
                        .find(|x| x.starts_with("val"))
                        .map(|x| x.trim_start_matches("val").to_string())
                        .unwrap_or_default();
                    nodes.push(Node {
                        id,
                        owner,
                        big,
                        small,
                        fort: rest.contains("fort"),
                        adj: list_after_arrow(rest),
                    });
                    used.push(li);
                    continue;
                }
            }
        }
        // F2: „nod  0 val 1 stab 1 J1:0 J2:1 control J2 -> [..]”
        if t.starts_with("nod ") && t.contains("-> [") {
            let id: usize = num_prefix(t[4..].trim_start())
                .parse()
                .unwrap_or(usize::MAX);
            if id != usize::MAX {
                let owner = after_key(t, "control ")
                    .and_then(|r| r.split_whitespace().next())
                    .and_then(owner_word)
                    .unwrap_or(None);
                let val = after_key(t, "val ").map(num_prefix).unwrap_or_default();
                let j1 = after_key(t, "J1:").map(num_prefix).unwrap_or_default();
                let j2 = after_key(t, "J2:").map(num_prefix).unwrap_or_default();
                let small = if !j1.is_empty() || !j2.is_empty() {
                    format!("{j1}|{j2}")
                } else {
                    String::new()
                };
                nodes.push(Node {
                    id,
                    owner,
                    big: val,
                    small,
                    fort: false,
                    adj: list_after_arrow(t),
                });
                used.push(li);
                continue;
            }
        }
        // F3: „muchia  0: 0-1 cost 2 proprietar — cuburi [0, 1]”
        if t.starts_with("muchia") {
            if let Some((h, rest)) = t.split_once(':') {
                let idx: usize = num_prefix(h.trim_start_matches("muchia").trim())
                    .parse()
                    .unwrap_or(usize::MAX);
                let w: Vec<&str> = rest.split_whitespace().collect();
                if let (Some(pair), true) = (w.first(), idx != usize::MAX) {
                    if let Some((a, b)) = pair.split_once('-') {
                        if let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) {
                            let owner = after_key(rest, "proprietar ")
                                .and_then(|r| r.split_whitespace().next())
                                .and_then(owner_word)
                                .unwrap_or(None);
                            let cost = after_key(rest, "cost ").map(num_prefix).unwrap_or_default();
                            edges.push(Edge {
                                idx,
                                a,
                                b,
                                owner,
                                cost,
                            });
                            used.push(li);
                        }
                    }
                }
            }
        }
    }
    (nodes, edges, used)
}

/// Poziții prin relaxare cu forțe (Fruchterman–Reingold), determinist, în [0,1]².
pub fn layout(n: usize, links: &[(usize, usize)]) -> Vec<(f32, f32)> {
    let mut pos: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let a = i as f32 / n.max(1) as f32 * std::f32::consts::TAU;
            (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin())
        })
        .collect();
    if n < 3 {
        return pos;
    }
    let k = (1.0 / n as f32).sqrt() * 0.9;
    let mut temp = 0.1;
    for _ in 0..160 {
        let mut disp = vec![(0.0f32, 0.0f32); n];
        for i in 0..n {
            for j in i + 1..n {
                let (dx, dy) = (pos[i].0 - pos[j].0, pos[i].1 - pos[j].1);
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                let f = k * k / d;
                disp[i].0 += dx / d * f;
                disp[i].1 += dy / d * f;
                disp[j].0 -= dx / d * f;
                disp[j].1 -= dy / d * f;
            }
        }
        for &(a, b) in links {
            if a >= n || b >= n || a == b {
                continue;
            }
            let (dx, dy) = (pos[a].0 - pos[b].0, pos[a].1 - pos[b].1);
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            let f = d * d / k;
            disp[a].0 -= dx / d * f;
            disp[a].1 -= dy / d * f;
            disp[b].0 += dx / d * f;
            disp[b].1 += dy / d * f;
        }
        for i in 0..n {
            let d = (disp[i].0 * disp[i].0 + disp[i].1 * disp[i].1)
                .sqrt()
                .max(0.0001);
            let m = d.min(temp);
            pos[i].0 = (pos[i].0 + disp[i].0 / d * m).clamp(0.0, 1.0);
            pos[i].1 = (pos[i].1 + disp[i].1 / d * m).clamp(0.0, 1.0);
        }
        temp *= 0.97;
    }
    // normalizare la întreg pătratul
    let (mut x0, mut x1, mut y0, mut y1) = (1.0f32, 0.0f32, 1.0f32, 0.0f32);
    for p in &pos {
        x0 = x0.min(p.0);
        x1 = x1.max(p.0);
        y0 = y0.min(p.1);
        y1 = y1.max(p.1);
    }
    let (sx, sy) = ((x1 - x0).max(0.001), (y1 - y0).max(0.001));
    pos.iter()
        .map(|p| ((p.0 - x0) / sx, (p.1 - y0) / sy))
        .collect()
}

fn side_col(th: &Theme, o: Option<bool>) -> Option<Color> {
    o.map(|j1| if j1 { th.tint(3) } else { th.tint(0) })
}

/// Perechi „cheie valoare” dintr-o linie de jucător: `monede 4 venit 0` / `monede 4 | venit 0`.
pub fn kv_pairs(s: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    for seg in s.split('|') {
        let mut key = String::new();
        let mut it = seg.split_whitespace().peekable();
        while let Some(w) = it.next() {
            let numeric = w
                .chars()
                .next()
                .map(|c| c.is_ascii_digit() || c == '[' || c == '-' && w.len() > 1)
                .unwrap_or(false);
            if numeric && !key.is_empty() {
                out.push((
                    std::mem::take(&mut key),
                    w.trim_end_matches(',').to_string(),
                ));
            } else if !numeric {
                key = w.trim_end_matches(',').to_string();
            }
        }
    }
    out
}

impl<'a> Cv<'a> {
    fn strat_status(&mut self, first: &str, mover_one: bool) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let x0 = M;
        let w = self.w - 2.0 * M;
        let y0 = self.y;
        let low = first.to_lowercase();
        let mut round: Option<(i32, i32)> = None;
        for key in ["runda ", "tura ", "repriza "] {
            if let Some(i) = low.find(key) {
                let rest = &low[i + key.len()..];
                let a: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(a) = a.parse::<i32>() {
                    let b = rest[a.to_string().len()..]
                        .strip_prefix('/')
                        .map(|r| {
                            r.chars()
                                .take_while(|c| c.is_ascii_digit())
                                .collect::<String>()
                                .parse::<i32>()
                                .unwrap_or(0)
                        })
                        .unwrap_or(0);
                    round = Some((a, b));
                    break;
                }
            }
        }
        self.sc.push(Prim::Rect {
            x: x0,
            y: y0,
            w,
            h: 34.0,
            r: 17.0,
            fill: Paint::VGrad(p.panel.lighten(0.15), p.panel.mix(p.accent, 0.1)),
            stroke: Some(Stroke {
                color: p.panel_edge,
                w: 1.0,
            }),
            shadow: 3.0,
        });
        let mut x = x0 + 12.0;
        if let Some((a, b)) = round {
            icon(
                &mut self.sc,
                Icon::Clock,
                x + 7.0,
                y0 + 17.0,
                7.5,
                th.tint(5),
            );
            let lab = if b > 0 {
                format!("{a}/{b}")
            } else {
                format!("{a}")
            };
            self.sc
                .text(x + 20.0, y0 + 17.5, &lab, 12.5, p.ink, Align::Left, true);
            x += tw(&lab, 12.5) + 28.0;
            if b > 0 {
                let gw = (w * 0.22).clamp(40.0, 120.0);
                // pista turelor: pătrățele
                if b <= 24 {
                    let step = gw / b as f32;
                    for i in 0..b {
                        let on = i < a;
                        self.sc.rect(
                            x + i as f32 * step,
                            y0 + 12.0,
                            (step - 2.0).max(2.0),
                            10.0,
                            2.0,
                            Paint::Solid(if on { th.tint(5) } else { p.dim.a(60) }),
                        );
                    }
                } else {
                    self.sc.push(Prim::Gauge {
                        x,
                        y: y0 + 14.0,
                        w: gw,
                        h: 6.0,
                        value: a as f32,
                        max: b as f32,
                        color: th.tint(5),
                        label: String::new(),
                    });
                }
                x += gw + 12.0;
            }
        }
        let who = if mover_one { "J1" } else { "J2" };
        let col = if mover_one { th.tint(3) } else { th.tint(0) };
        let lab = format!("la mutare: {who}");
        let lw = tw(&lab, 11.5) + 26.0;
        if x + lw < x0 + w {
            self.sc.rect_s(
                x0 + w - lw - 6.0,
                y0 + 5.0,
                lw,
                24.0,
                12.0,
                Paint::Solid(col.a(40)),
                Stroke {
                    color: col.a(190),
                    w: 1.2,
                },
                0.0,
            );
            self.sc.circle(
                x0 + w - lw + 6.0,
                y0 + 17.0,
                5.0,
                Paint::Radial(col.lighten(0.4), col),
            );
            self.sc.text(
                x0 + w - lw + 15.0,
                y0 + 17.5,
                &lab,
                11.5,
                p.ink,
                Align::Left,
                true,
            );
        }
        self.y = y0 + 42.0;
        // restul antetului (după prima „—”) ca text discret
        let head = first.split(" — ").skip(1).collect::<Vec<_>>().join(" — ");
        if !head.is_empty() {
            for l in wrap(&head, 11.0, w - 14.0).iter().take(2) {
                self.sc
                    .text(M + 7.0, self.y + 6.0, l, 11.0, p.dim, Align::Left, false);
                self.y += 14.0;
            }
            self.y += 2.0;
        }
    }

    fn strat_player(&mut self, label: &str, j1: bool, pairs: &[(String, String)]) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let x0 = M;
        let w = self.w - 2.0 * M;
        let col = if j1 { th.tint(3) } else { th.tint(0) };
        let ph = 24.0;
        let mut rows: Vec<Vec<(usize, f32)>> = vec![vec![]];
        let mut cur = 74.0;
        for (i, (_, v)) in pairs.iter().enumerate() {
            let pw = pill_w(v, 12.0) + 2.0;
            if cur + pw > w - 8.0 && !rows.last().unwrap().is_empty() {
                rows.push(vec![]);
                cur = 74.0;
            }
            rows.last_mut().unwrap().push((i, pw));
            cur += pw + 6.0;
        }
        let h = (rows.len() as f32 * (ph + 6.0) + 10.0).max(46.0);
        let y0 = self.y;
        self.sc.push(Prim::Rect {
            x: x0,
            y: y0,
            w,
            h,
            r: 14.0,
            fill: Paint::VGrad(p.panel.lighten(0.2).mix(col, 0.05), p.panel.mix(col, 0.15)),
            stroke: Some(Stroke {
                color: col.a(180),
                w: 1.3,
            }),
            shadow: 4.0,
        });
        self.sc.push(Prim::Circle {
            x: x0 + 26.0,
            y: y0 + 23.0,
            r: 15.0,
            fill: Paint::Radial(col.lighten(0.45), col.darken(0.12)),
            stroke: Some(Stroke {
                color: p.frame,
                w: 1.5,
            }),
            shadow: 3.0,
        });
        self.sc.text(
            x0 + 26.0,
            y0 + 23.0,
            if j1 { "1" } else { "2" },
            15.0,
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
        let _ = label;
        for (ri, row) in rows.iter().enumerate() {
            let mut x = x0 + 52.0;
            let y = y0 + 6.0 + ri as f32 * (ph + 6.0);
            for &(i, pw) in row {
                let (k, v) = &pairs[i];
                let ic = icon_for_key(k);
                let c = match ic {
                    Icon::Coin | Icon::Star => th.gold,
                    Icon::Heart => th.tint(0),
                    Icon::Dot => th.tint(gfx::hash(k)),
                    _ => th.tint(gfx::hash(k) % 8),
                };
                // eticheta mică deasupra valorii
                self.sc.push(Prim::Rect {
                    x,
                    y,
                    w: pw + 4.0,
                    h: ph,
                    r: ph / 2.0,
                    fill: Paint::VGrad(p.panel.mix(c, 0.1), p.panel.mix(c, 0.24)),
                    stroke: Some(Stroke {
                        color: c.a(150),
                        w: 1.0,
                    }),
                    shadow: 0.0,
                });
                icon(&mut self.sc, ic, x + ph * 0.5, y + ph * 0.5, ph * 0.3, c);
                self.sc.text(
                    x + ph * 0.95,
                    y + ph / 2.0,
                    v,
                    12.0,
                    p.ink,
                    Align::Left,
                    true,
                );
                // numele resursei, mic, sub pastilă dacă încape
                let _ = k;
                x += pw + 10.0;
            }
        }
        // legendă: numele cheilor (o linie fină)
        self.y = y0 + h + 6.0;
        let keys: Vec<String> = pairs.iter().map(|(k, _)| k.clone()).collect();
        let line = keys.join(" · ");
        self.sc.text(
            M + 8.0,
            self.y + 4.0,
            &fit(&line, 10.0, w - 16.0),
            10.0,
            p.dim.a(200),
            Align::Left,
            false,
        );
        self.y += 14.0;
    }

    fn strat_graph(&mut self, nodes: &[Node], edges: &[Edge]) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let w = self.w - 2.0 * M;
        // identifică indexuri
        let mut ids: Vec<usize> = nodes.iter().map(|n| n.id).collect();
        for e in edges {
            ids.push(e.a);
            ids.push(e.b);
        }
        ids.sort();
        ids.dedup();
        let n = ids.len();
        let ix = |id: usize| ids.iter().position(|x| *x == id).unwrap_or(0);
        let mut links: Vec<(usize, usize)> = vec![];
        for nd in nodes {
            for a in &nd.adj {
                if ids.contains(a) {
                    let l = (ix(nd.id).min(ix(*a)), ix(nd.id).max(ix(*a)));
                    if !links.contains(&l) {
                        links.push(l);
                    }
                }
            }
        }
        for e in edges {
            let l = (ix(e.a).min(ix(e.b)), ix(e.a).max(ix(e.b)));
            if !links.contains(&l) {
                links.push(l);
            }
        }
        let pos = layout(n, &links);
        let bh = (w * 0.78).clamp(220.0, 520.0).min(60.0 + n as f32 * 34.0);
        let y0 = self.y;
        let r = (if n > 16 { 14.0_f32 } else { 18.0_f32 })
            .min(w / 14.0)
            .max(11.0);
        self.sc.push(Prim::Rect {
            x: M,
            y: y0,
            w,
            h: bh,
            r: 16.0,
            fill: Paint::VGrad(p.sq_a.lighten(0.05), p.sq_b.mix(p.sq_a, 0.5)),
            stroke: Some(Stroke {
                color: p.frame.a(180),
                w: 1.5,
            }),
            shadow: 6.0,
        });
        let (px, py) = (M + r + 14.0, y0 + r + 14.0);
        let (pw, ph) = (w - 2.0 * (r + 14.0), bh - 2.0 * (r + 14.0));
        let at = |i: usize| (px + pos[i].0 * pw, py + pos[i].1 * ph);
        // muchii dintre noduri (adiacență)
        for &(a, b) in &links {
            let (x1, y1) = at(a);
            let (x2, y2) = at(b);
            let e = edges
                .iter()
                .find(|e| ix(e.a).min(ix(e.b)) == a && ix(e.a).max(ix(e.b)) == b);
            let (col, wd) = match e.and_then(|e| side_col(th, e.owner)) {
                Some(c) => (c, 5.0),
                None => (
                    p.dim.a(if e.is_some() { 170 } else { 110 }),
                    if e.is_some() { 3.5 } else { 2.0 },
                ),
            };
            self.sc.line(x1, y1, x2, y2, wd, col);
            if let Some(e) = e {
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                let tok = e.idx.to_string();
                let st = self.state_of(&tok);
                self.sc.push(Prim::Circle {
                    x: mx,
                    y: my,
                    r: 9.5,
                    fill: Paint::Solid(p.panel),
                    stroke: Some(Stroke {
                        color: if st == State::Hint { th.hint } else { col },
                        w: if st == State::Hint { 2.5 } else { 1.3 },
                    }),
                    shadow: 1.5,
                });
                self.sc.text(
                    mx,
                    my + 0.5,
                    &if e.cost.is_empty() {
                        tok.clone()
                    } else {
                        e.cost.clone()
                    },
                    10.5,
                    p.ink,
                    Align::Center,
                    true,
                );
                self.add_hit_live(
                    Shape::Circle(mx, my, 14.0),
                    &tok,
                    &format!("muchia {}", e.idx),
                );
            }
        }
        // noduri
        for id in &ids {
            let nd = nodes.iter().find(|n| n.id == *id);
            let (x, y) = at(ix(*id));
            let owner = nd.and_then(|n| n.owner);
            let col = side_col(th, owner);
            let fill = match col {
                Some(c) => Paint::Radial(c.lighten(0.45), c.darken(0.1)),
                None => Paint::Radial(p.panel.lighten(0.3), p.panel.darken(0.08)),
            };
            let tok = id.to_string();
            let st = self.state_of(&tok);
            let fort = nd.map(|n| n.fort).unwrap_or(false);
            self.sc.push(Prim::Circle {
                x,
                y,
                r,
                fill,
                stroke: Some(Stroke {
                    color: p.frame,
                    w: if fort { 3.2 } else { 1.6 },
                }),
                shadow: 4.0,
            });
            if fort {
                self.sc.push(Prim::Circle {
                    x,
                    y,
                    r: r + 3.5,
                    fill: Paint::None,
                    stroke: Some(Stroke {
                        color: th.gold,
                        w: 1.4,
                    }),
                    shadow: 0.0,
                });
            }
            let ink = if col.is_some() {
                Color(255, 255, 255, 255)
            } else {
                p.ink
            };
            let big = nd
                .map(|n| n.big.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| tok.clone());
            self.sc.text(
                x,
                y + 0.5,
                &fit(&big, r * 1.0, r * 1.8),
                r * 1.0,
                ink,
                Align::Center,
                true,
            );
            // id mic deasupra
            self.sc.text(
                x - r * 0.8,
                y - r - 3.0,
                &tok,
                9.5,
                p.dim,
                Align::Center,
                true,
            );
            if let Some(nd) = nd {
                if !nd.small.is_empty() {
                    self.sc.rect_s(
                        x - r * 0.9,
                        y + r - 3.0,
                        r * 1.8,
                        12.0,
                        6.0,
                        Paint::Solid(p.panel),
                        Stroke {
                            color: th.gold.a(200),
                            w: 1.0,
                        },
                        0.0,
                    );
                    self.sc.text(
                        x,
                        y + r + 3.5,
                        &fit(&nd.small, 9.5, r * 1.7),
                        9.5,
                        p.ink,
                        Align::Center,
                        true,
                    );
                }
            }
            if nodes.iter().any(|n| n.id == *id) {
                gfx::ring(&mut self.sc, th, x - r, y - r, 2.0 * r, 2.0 * r, r, st);
                if st != State::Normal {
                    self.sc.push(Prim::Circle {
                        x,
                        y,
                        r: r + 4.0,
                        fill: Paint::None,
                        stroke: Some(Stroke {
                            color: if st == State::Hint { th.hint } else { th.last },
                            w: 2.6,
                        }),
                        shadow: 0.0,
                    });
                }
                self.add_hit_live(Shape::Circle(x, y, r + 4.0), &tok, &format!("nod {id}"));
            }
        }
        self.y = y0 + bh + 10.0;
    }
}

/// Partea dedicată: titlu, bară de stare, graf, panouri de jucător. Întoarce restul textului
/// (fără prima linie) pentru scena generică.
pub fn pre(cv: &mut Cv, render: &str, title: &str, mover_one: bool) -> String {
    let lines: Vec<&str> = render.lines().collect();
    if !title.is_empty() {
        cv.title(title);
    }
    let first = lines.first().copied().unwrap_or("");
    cv.strat_status(first, mover_one);
    let (nodes, edges, mut used) = parse_graph(&lines);
    if (nodes.len() >= 3 || edges.len() >= 3) && nodes.len() + edges.len() <= 60 {
        cv.strat_graph(&nodes, &edges);
    } else {
        used.clear();
    }
    // linii de jucător
    for (i, l) in lines.iter().enumerate().skip(1) {
        let t = l.trim();
        let low = t.to_lowercase();
        let (j1, rest) = if let Some(r) = t.strip_prefix("J1:") {
            (true, r)
        } else if let Some(r) = t.strip_prefix("J2:") {
            (false, r)
        } else {
            continue;
        };
        if low.contains("construcții") || low.contains("rezervate") {
            continue;
        }
        let pairs = kv_pairs(rest);
        if pairs.len() >= 2 && pairs.iter().all(|(_, v)| v.len() < 12) {
            cv.strat_player("jucător", j1, &pairs);
            used.push(i);
        }
    }
    let mut rest = String::new();
    for (i, l) in lines.iter().enumerate().skip(1) {
        if !used.contains(&i) {
            rest.push_str(l);
            rest.push('\n');
        }
    }
    rest
}
