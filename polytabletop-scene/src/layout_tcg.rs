//! Jocuri de cărți colecționabile (familia `tcg`): două benzi de luptă, bannere de jucător
//! (viață, cristale de resurse, pachet / cimitir), mână cu cărți ilustrate (cost, atac / viață,
//! cuvinte-cheie) — totul din primitive, cu zone clicabile pe jetoane semantice (`tk_c`).
use crate::gfx::{self, badge, fit, icon, icon_for_key, motif, pill, ring, Icon};
use crate::layout::{tw, wrap, Cv, M};
use crate::scene::*;

#[derive(Clone, Debug, Default)]
pub struct Unit {
    pub label: String,
    pub name: String,
    pub atk: Option<i32>,
    pub hp: Option<i32>,
    pub hpmax: Option<i32>,
    pub dmg: i32,
    pub kws: Vec<String>,
    pub tired: bool,
    pub fresh: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HandCard {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub cost: Option<i32>,
    pub atk: Option<i32>,
    pub hp: Option<i32>,
    pub text: String,
    pub source: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Side {
    pub present: bool,
    pub name: String,
    pub stats: Vec<(String, String)>,
    pub units: Vec<Unit>,
    pub extra: Vec<String>,
    pub leader: Option<Unit>,
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub turn: Option<(i32, i32)>,
    pub phase: String,
    /// 0 = J2 (sus), 1 = J1 (jos)
    pub sides: [Side; 2],
    pub hand: Vec<HandCard>,
    pub hand_j1: bool,
    pub notes: Vec<String>,
}

const KINDS: &[&str] = &[
    "unitate",
    "vrajă",
    "vraja",
    "creatură",
    "creatura",
    "resursă",
    "resursa",
    "carte-sursă",
    "acțiune",
    "actiune",
    "personaj",
    "monstru",
    "energie",
    "echipament",
    "armă",
    "capcană",
    "capcana",
    "eveniment",
    "loc",
];

fn digits_at(c: &[char], i: usize) -> (usize, Option<i32>) {
    let mut j = i;
    let neg = j < c.len() && c[j] == '-';
    if neg {
        j += 1;
    }
    let s = j;
    while j < c.len() && c[j].is_ascii_digit() {
        j += 1;
    }
    if j == s {
        return (i, None);
    }
    let v: i32 = c[s..j].iter().collect::<String>().parse().unwrap_or(0);
    (j, Some(if neg { -v } else { v }))
}

/// Prima pereche `a/b` (cu spații opționale în jurul lui `/`) → (a, b, început, sfârșit) în caractere.
pub fn first_pair(s: &str) -> Option<(i32, i32, usize, usize)> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() && (i == 0 || !c[i - 1].is_alphanumeric()) {
            let (j, a) = digits_at(&c, i);
            let mut k = j;
            while k < c.len() && c[k] == ' ' {
                k += 1;
            }
            if k < c.len() && c[k] == '/' {
                k += 1;
                while k < c.len() && c[k] == ' ' {
                    k += 1;
                }
                let (e, b) = digits_at(&c, k);
                if let (Some(a), Some(b)) = (a, b) {
                    return Some((a, b, i, e));
                }
            }
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    None
}

fn num_after(s: &str, key: &str) -> Option<i32> {
    let i = s.find(key)?;
    let c: Vec<char> = s[i + key.len()..].chars().collect();
    let mut j = 0;
    while j < c.len() && c[j] == ' ' {
        j += 1;
    }
    digits_at(&c, j).1
}

fn side_of(s: &str) -> Option<bool> {
    let l = s.to_lowercase();
    let p1 = l
        .find("j1")
        .or_else(|| l.find("jucătorul 1"))
        .or_else(|| l.find("jucătorului 1"))
        .or_else(|| l.find("jucător 1"));
    let p2 = l
        .find("j2")
        .or_else(|| l.find("jucătorul 2"))
        .or_else(|| l.find("jucătorului 2"))
        .or_else(|| l.find("jucător 2"));
    match (p1, p2) {
        (Some(a), Some(b)) => Some(a < b),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        _ => None,
    }
}

fn split_stats(s: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    for part in s.split(|c| c == '|' || c == '·') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let words: Vec<&str> = p.split(' ').collect();
        let idx = words.iter().position(|w| {
            w.chars()
                .next()
                .map(|c| c.is_ascii_digit() || c == '[' || c == '-')
                .unwrap_or(false)
        });
        match idx {
            Some(i) if i > 0 => out.push((words[..i].join(" "), words[i..].join(" "))),
            Some(_) => out.push((String::new(), p.to_string())),
            None => out.push((p.to_string(), String::new())),
        }
    }
    out
}

fn parse_unit(label: &str, rest: &str) -> Option<Unit> {
    let mut u = Unit {
        label: label.to_string(),
        ..Default::default()
    };
    let low = rest.to_string();
    let mut tail_start;
    if let Some(pi) = low.find(" pow ") {
        u.name = low[..pi].trim().to_string();
        u.atk = num_after(&low, " pow ");
        tail_start = pi;
        if let Some((a, b, _, e)) = first_pair(&low[pi..]) {
            u.hp = Some(a);
            u.hpmax = Some(b);
            tail_start = pi
                + low[pi..]
                    .char_indices()
                    .nth(e)
                    .map(|x| x.0)
                    .unwrap_or(low.len() - pi);
        } else if let Some(h) = num_after(&low[pi..], "viață") {
            u.hp = Some(h);
            u.hpmax = Some(h);
        }
    } else if let Some((a, b, s, e)) = first_pair(&low) {
        let bs = low.char_indices().nth(s).map(|x| x.0).unwrap_or(0);
        u.name = low[..bs].trim().trim_end_matches(':').to_string();
        u.atk = Some(a);
        u.hp = Some(b);
        u.hpmax = Some(b);
        tail_start = low.char_indices().nth(e).map(|x| x.0).unwrap_or(low.len());
    } else {
        return None;
    }
    if u.name.is_empty() {
        u.name = label.to_string();
    }
    let tail = &low[tail_start.min(low.len())..];
    if let Some(d) = num_after(tail, "daune") {
        u.dmg = d;
    }
    // cuvinte-cheie: [..], (..) fără „daune”, cuvinte libere
    let mut buf = String::new();
    let mut depth = 0;
    let mut group = String::new();
    for ch in tail.chars() {
        match ch {
            '[' | '(' => {
                depth += 1;
                group.clear();
            }
            ']' | ')' => {
                if depth > 0 {
                    depth -= 1;
                    if !group.trim().starts_with("daune") && !group.trim().is_empty() {
                        for k in group.split(',') {
                            let k = k.trim();
                            if !k.is_empty() {
                                u.kws.push(k.to_string());
                            }
                        }
                    }
                    group.clear();
                }
            }
            c if depth > 0 => group.push(c),
            c => buf.push(c),
        }
    }
    let words: Vec<&str> = buf.split_whitespace().collect();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        if w == "daune" {
            i += 2;
            continue;
        }
        if w == "faimă" || w == "faima" {
            if i + 1 < words.len() {
                u.kws.push(format!("faimă {}", words[i + 1]));
            }
            i += 2;
            continue;
        }
        if matches!(w, "pow" | "viață" | "nivel") {
            i += 2;
            continue;
        }
        match w {
            "obosit" => u.tired = true,
            "nou" => u.fresh = true,
            "gata" => {}
            "se" if i + 1 < words.len() && words[i + 1] == "usucă" => {
                u.tired = true;
                i += 1;
            }
            _ => {
                if w.chars().any(|c| c.is_alphabetic()) {
                    u.kws.push(w.to_string());
                }
            }
        }
        i += 1;
    }
    u.kws.truncate(3);
    // „viață 3/3” la formatul pow: dmg = max - cur
    if let (Some(h), Some(m)) = (u.hp, u.hpmax) {
        if u.dmg == 0 && m > h && low.contains("pow") {
            u.dmg = m - h;
            u.hp = Some(m);
        }
    }
    Some(u)
}

/// Eticheta unei linii de unitate: `e0:`, `1)`, `[1]`, `m1:`, `Activ:`.
fn unit_label(t: &str) -> Option<(String, &str)> {
    let t = t.trim_start();
    if let Some(r) = t.strip_prefix("Activ:") {
        return Some(("activ".into(), r.trim()));
    }
    let c: Vec<char> = t.chars().collect();
    let mut i = 0;
    let br = !c.is_empty() && c[0] == '[';
    if br {
        i = 1;
    }
    let ls = i;
    if i < c.len() && c[i].is_ascii_alphabetic() && i + 1 < c.len() && c[i + 1].is_ascii_digit() {
        i += 1;
    }
    let ds = i;
    while i < c.len() && c[i].is_ascii_digit() {
        i += 1;
    }
    if i == ds {
        return None;
    }
    let lab: String = c[ls..i].iter().collect::<String>().to_lowercase();
    if i < c.len() && matches!(c[i], ']' | ')' | ':' | '.') {
        i += 1;
    } else if !br {
        return None;
    }
    let rest: String = c[i..].iter().collect();
    let off = t.len() - rest.len();
    Some((lab, t[off..].trim()))
}

fn parse_hand_card(id: &str, text: &str) -> HandCard {
    let mut h = HandCard {
        id: id.to_string(),
        ..Default::default()
    };
    let t = text.trim();
    let low = t.to_lowercase();
    // tip
    for k in KINDS {
        if let Some(p) = low.find(k) {
            // cuvânt întreg
            let ok_l = p == 0
                || !low[..p]
                    .chars()
                    .last()
                    .map(|c| c.is_alphabetic())
                    .unwrap_or(false);
            if ok_l {
                h.kind = (*k).to_string();
                break;
            }
        }
    }
    h.source = matches!(
        h.kind.as_str(),
        "carte-sursă" | "resursă" | "resursa" | "energie"
    ) || low.contains("carte-sursă")
        || low.starts_with("sudoare (sursă");
    if low.contains("(sursă)") {
        h.source = true;
    }
    // nume
    let mut name = if let Some(i) = t.find(" (") {
        t[..i].to_string()
    } else if let Some(i) = t.find(" cost ") {
        t[..i].to_string()
    } else if let Some(i) = t.find(" · ") {
        t[..i].to_string()
    } else {
        t.to_string()
    };
    for k in KINDS {
        if let Some(r) = name.strip_prefix(&format!("{k} ")) {
            name = r.to_string();
            break;
        }
    }
    if let Some(i) = name.find(" cost ") {
        name.truncate(i);
    }
    h.name = name.trim().to_string();
    // cost
    h.cost = num_after(&low, "cost ").or_else(|| {
        low.find(" mană").and_then(|i| {
            let pre: Vec<char> = low[..i].chars().collect();
            let mut j = pre.len();
            while j > 0 && pre[j - 1].is_ascii_digit() {
                j -= 1;
            }
            pre[j..].iter().collect::<String>().parse().ok()
        })
    });
    // atac / viață
    if let Some(p) = num_after(&low, " pow ") {
        h.atk = Some(p);
        h.hp = num_after(&low, "viață");
    } else if let Some(a) = num_after(&low, "forță") {
        h.atk = Some(a);
        h.hp = num_after(&low, "voință");
    } else if let Some(a) = num_after(&low, "atk") {
        h.atk = Some(a);
        h.hp = num_after(&low, "ap ");
    } else if let Some((a, b, _, _)) = first_pair(&low) {
        if !low.contains("efect")
            || low
                .find("efect")
                .map(|e| {
                    low.find(&format!("{a}/{b}"))
                        .map(|x| x < e)
                        .unwrap_or(false)
                })
                .unwrap_or(false)
        {
            h.atk = Some(a);
            h.hp = Some(b);
        }
    }
    // text descriptiv
    let mut desc = String::new();
    if let (Some(a), Some(b)) = (t.find('('), t.rfind(')')) {
        if b > a {
            let inner = &t[a + 1..b];
            if let Some(ci) = inner.find(':') {
                desc = inner[ci + 1..].trim().to_string();
            } else {
                let segs: Vec<&str> = inner
                    .split(|c| c == ',' || c == ';')
                    .map(|s| s.trim())
                    .collect();
                let keep: Vec<&str> = segs
                    .into_iter()
                    .filter(|s| {
                        let l = s.to_lowercase();
                        !(KINDS.iter().any(|k| l.starts_with(k))
                            || l.starts_with("cost")
                            || first_pair(&l).is_some()
                                && l.chars().filter(|c| c.is_alphabetic()).count() == 0
                            || l.starts_with("forță")
                            || l.starts_with("voință")
                            || l.starts_with("atk"))
                    })
                    .collect();
                desc = keep.join(", ");
            }
        }
    }
    if desc.is_empty() {
        if let Some(i) = t.find(" · ") {
            let tail = &t[i + 5..];
            // „creatură pow 2 viață 4 nivel 0 gardian” → cuvinte-cheie finale
            let w: Vec<&str> = tail.split_whitespace().collect();
            let mut kw = vec![];
            let mut k = 0;
            while k < w.len() {
                if matches!(w[k], "pow" | "viață" | "nivel" | "efect" | "valoare") {
                    k += 2;
                    continue;
                }
                if !KINDS.contains(&w[k]) {
                    kw.push(w[k]);
                }
                k += 1;
            }
            desc = kw.join(", ");
        }
    }
    h.text = desc;
    h
}

pub fn parse(render: &str) -> Model {
    let mut m = Model {
        hand_j1: true,
        ..Default::default()
    };
    let lines: Vec<&str> = render.lines().collect();
    let mut cur: Option<usize> = None;
    let mut in_hand = false;
    for (li, raw) in lines.iter().enumerate() {
        let line = raw.trim_end();
        if line.trim().is_empty() {
            in_hand = false;
            continue;
        }
        let indented = line.starts_with(' ');
        if li == 0 || (li == 1 && m.turn.is_none() && line.contains("Tura ")) {
            // antet: „... — tura 8/16 — faza” sau „Tura 4/24 · la mutare: J2”
            let low = line.to_lowercase();
            if let Some(p) = low.find("tura ") {
                let rest = &line[p + 5..];
                let c: Vec<char> = rest.chars().collect();
                let (j, a) = digits_at(&c, 0);
                if let Some(a) = a {
                    let mut b = 0;
                    if j < c.len() && c[j] == '/' {
                        b = digits_at(&c, j + 1).1.unwrap_or(0);
                    }
                    m.turn = Some((a, b));
                }
            }
            let parts: Vec<&str> = line.split(" — ").collect();
            if parts.len() >= 3 {
                let ph = parts[parts.len() - 1].trim();
                if !ph.to_lowercase().starts_with("la mutare") && !ph.contains("tura") {
                    m.phase = ph.to_string();
                }
            }
            continue;
        }
        if !indented {
            in_hand = false;
            let low = line.to_lowercase();
            if low.starts_with("mâna") || low.starts_with("mana ") {
                in_hand = true;
                let owner = line.split(':').next().unwrap_or("");
                m.hand_j1 = side_of(owner).unwrap_or(true);
                // inline: „1) A; 2) B”
                if let Some(ci) = line.find(':') {
                    let rest = line[ci + 1..].trim();
                    if !rest.is_empty() {
                        for part in rest.split("; ") {
                            if let Some((lab, r)) = unit_label_hand(part) {
                                m.hand.push(parse_hand_card(&lab, r));
                            }
                        }
                    }
                }
                continue;
            }
            if low.starts_with("la mutare")
                || low.starts_with("mutări")
                || low.starts_with("mutari")
            {
                continue;
            }
            if low.starts_with("ultima") {
                continue;
            }
            // linie de jucător?
            let head_end = line.find(':').unwrap_or(line.len());
            let head = &line[..head_end];
            let lh = head.to_lowercase();
            let is_player = lh.starts_with("j1")
                || lh.starts_with("j2")
                || lh.starts_with("jucătorul")
                || lh.starts_with("adversar")
                || lh.starts_with("tu (");
            if is_player && (line.contains('|') || line.contains('·')) {
                let who = if lh.starts_with("adversar") {
                    Some(false)
                } else if lh.starts_with("tu (") {
                    Some(true)
                } else {
                    side_of(head)
                };
                let idx = if who.unwrap_or(true) { 1 } else { 0 };
                cur = Some(idx);
                let s = &mut m.sides[idx];
                s.present = true;
                // nume: paranteză care nu e J1/J2
                if let (Some(a), Some(b)) = (head.find('('), head.find(')')) {
                    let inner = head[a + 1..b].trim();
                    if !inner.to_lowercase().starts_with('j') || inner.len() > 2 {
                        if side_of(inner).is_none() {
                            s.name = inner.to_string();
                        }
                    }
                }
                let stats_src = if lh.starts_with("adversar") || lh.starts_with("tu (") {
                    line.find(')').map(|p| &line[p + 1..]).unwrap_or("")
                } else {
                    line.find(':').map(|p| &line[p + 1..]).unwrap_or("")
                };
                s.stats = split_stats(stats_src);
                continue;
            }
            // „Câmp J1:” / „Câmp:” — antet de câmp
            if low.starts_with("câmp") {
                if let Some(w) = side_of(head) {
                    cur = Some(if w { 1 } else { 0 });
                    m.sides[cur.unwrap()].present = true;
                }
                continue;
            }
            if low.starts_with("memorie") || low.starts_with("puncte de acțiune") {
                m.notes.push(line.trim().to_string());
                continue;
            }
            m.notes.push(line.trim().to_string());
            continue;
        }
        // linie indentată
        let t = line.trim();
        if in_hand {
            if let Some((lab, r)) = unit_label_hand(t) {
                m.hand.push(parse_hand_card(&lab, r));
                continue;
            }
        }
        let Some(ci) = cur else {
            m.notes.push(t.to_string());
            continue;
        };
        if t.ends_with(": —") || t.ends_with(":—") || t == "—" {
            continue;
        }
        let low = t.to_lowercase();
        if low.starts_with("căpitan") && low.contains("pow") {
            m.sides[ci].leader = parse_unit("lead", t);
            continue;
        }
        if let Some((lab, rest)) = unit_label(t) {
            if let Some(u) = parse_unit(&lab, rest) {
                m.sides[ci].units.push(u);
                continue;
            }
        }
        m.sides[ci].extra.push(t.to_string());
    }
    m
}

fn unit_label_hand(t: &str) -> Option<(String, &str)> {
    let t = t.trim();
    let c: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < c.len() && c[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i >= c.len() || !matches!(c[i], '.' | ')' | ':') {
        return None;
    }
    let lab: String = c[..i].iter().collect();
    let rest: String = c[i + 1..].iter().collect();
    let off = t.len() - rest.len();
    Some((lab, t[off..].trim()))
}

fn kind_color(th: &Theme, h: &HandCard) -> Color {
    if h.source {
        return th.gold;
    }
    match h.kind.as_str() {
        "vrajă" | "vraja" | "acțiune" | "actiune" | "eveniment" => th.tint(4),
        "capcană" | "capcana" => th.tint(7),
        "echipament" | "armă" => th.tint(5),
        _ => th.tint(3),
    }
}

fn kind_label(h: &HandCard) -> &str {
    if h.source {
        return "sursă";
    }
    if h.kind.is_empty() {
        "carte"
    } else {
        &h.kind
    }
}

impl<'a> Cv<'a> {
    /// Zonă clicabilă doar dacă jetonul poate începe / continua selecția curentă (fără zone „moarte”).
    pub(crate) fn add_hit_live(&mut self, shape: Shape, tok: &str, label: &str) {
        if self.cx.next.contains(tok) || !self.cx.pick.is_empty() {
            self.add_hit(shape, tok, label);
        } else if self.cx.union.contains(tok) {
            // ținte valabile doar după o selecție: mutările nu mai apar și ca butoane
            self.claimed.insert(tok.to_string());
        }
    }

    /// Cartea unei unități pe câmpul de luptă.
    fn tcg_unit(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        u: &Unit,
        side: Color,
        tok: &str,
        st: State,
    ) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let dark = th.dark;
        let r = 8.0;
        self.sc.push(Prim::Rect {
            x,
            y,
            w,
            h,
            r,
            fill: Paint::VGrad(
                p.panel.lighten(if dark { 0.06 } else { 0.4 }),
                p.panel.mix(side, 0.22),
            ),
            stroke: Some(Stroke {
                color: side.a(220),
                w: 1.6,
            }),
            shadow: 5.0,
        });
        let pad = 4.0;
        let ah = h * 0.42;
        motif(
            &mut self.sc,
            x + pad,
            y + pad,
            w - 2.0 * pad,
            ah,
            gfx::hash(&u.name),
            side.mix(th.tint(gfx::hash(&u.name) % 8), 0.5),
            dark,
        );
        let ny = y + pad + ah + 9.0;
        let size = if w < 72.0 { 9.5 } else { 10.5 };
        let lines = wrap(&u.name, size, w - 8.0);
        for (i, l) in lines.iter().take(2).enumerate() {
            self.sc.text(
                x + w / 2.0,
                ny + i as f32 * (size + 2.0),
                &fit(l, size, w - 6.0),
                size,
                p.ink,
                Align::Center,
                true,
            );
        }
        // cuvinte-cheie: etichetă pe marginea de jos a ilustrației
        if !u.kws.is_empty() {
            let ky = y + pad + ah - 1.0;
            let kk = fit(
                &u.kws.iter().take(2).cloned().collect::<Vec<_>>().join("·"),
                8.5,
                w - 14.0,
            );
            let kw = tw(&kk, 8.5) + 8.0;
            self.sc.rect_s(
                x + w / 2.0 - kw / 2.0,
                ky - 6.0,
                kw,
                12.0,
                6.0,
                Paint::Solid(p.panel.mix(th.gold, 0.35)),
                Stroke {
                    color: th.gold.a(200),
                    w: 0.8,
                },
                1.0,
            );
            self.sc
                .text(x + w / 2.0, ky, &kk, 8.5, p.ink, Align::Center, false);
        }
        if let Some(a) = u.atk {
            badge(
                &mut self.sc,
                x + 12.0,
                y + h - 12.0,
                11.0,
                th.tint(0),
                &a.to_string(),
                None,
            );
        }
        if let Some(hp) = u.hp {
            let cur = hp - u.dmg;
            let col = if u.dmg > 0 { th.tint(2) } else { th.tint(1) };
            badge(
                &mut self.sc,
                x + w - 12.0,
                y + h - 12.0,
                11.0,
                col,
                &cur.max(0).to_string(),
                None,
            );
            if u.dmg > 0 {
                self.sc.text(
                    x + w - 12.0,
                    y + h - 27.0,
                    &format!("-{}", u.dmg),
                    9.0,
                    th.tint(0),
                    Align::Center,
                    true,
                );
            }
        }
        if u.tired {
            self.sc.push(Prim::Rect {
                x,
                y,
                w,
                h,
                r,
                fill: Paint::Solid(p.panel.a(if dark { 90 } else { 105 })),
                stroke: None,
                shadow: 0.0,
            });
            self.sc.text(
                x + w - 11.0,
                y + 11.0,
                "z",
                12.0,
                p.dim,
                Align::Center,
                true,
            );
        } else if u.fresh {
            self.sc
                .rect(x + 3.0, y + 3.0, 15.0, 11.0, 5.0, Paint::Solid(th.good));
            self.sc.text(
                x + 10.5,
                y + 8.8,
                "nou",
                7.0,
                Color(255, 255, 255, 255),
                Align::Center,
                true,
            );
        }
        ring(&mut self.sc, th, x, y, w, h, r, st);
        if !tok.is_empty() {
            self.add_hit_live(Shape::Rect(x, y, w, h), tok, &u.name);
        }
    }

    fn tcg_hand_card(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        c: &HandCard,
        tok: &str,
        st: State,
    ) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let dark = th.dark;
        let col = kind_color(th, c);
        let r = 9.0;
        let lift = if matches!(st, State::Hint | State::Selected) {
            -6.0
        } else {
            0.0
        };
        let y = y + lift;
        self.sc.push(Prim::Rect {
            x,
            y,
            w,
            h,
            r,
            fill: Paint::VGrad(
                p.panel.lighten(if dark { 0.07 } else { 0.5 }),
                p.panel.mix(col, 0.2),
            ),
            stroke: Some(Stroke {
                color: col.a(230),
                w: 1.8,
            }),
            shadow: 6.0,
        });
        self.sc.push(Prim::Rect {
            x: x + 2.5,
            y: y + 2.5,
            w: w - 5.0,
            h: h - 5.0,
            r: r - 2.0,
            fill: Paint::None,
            stroke: Some(Stroke {
                color: col.a(70),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        let pad = 6.0;
        let ah = h * 0.36;
        let ay = y + 16.0;
        // panglică tip
        let kl = kind_label(c);
        self.sc.text(
            x + w - pad - 1.0,
            y + 9.0,
            &fit(kl, 8.5, w - 36.0),
            8.5,
            col,
            Align::Right,
            true,
        );
        if c.source {
            // cristal mare
            self.sc.push(Prim::Rect {
                x: x + pad,
                y: ay,
                w: w - 2.0 * pad,
                h: ah,
                r: 5.0,
                fill: Paint::VGrad(th.gold.a(70), th.gold.a(150)),
                stroke: Some(Stroke {
                    color: th.gold.a(200),
                    w: 1.0,
                }),
                shadow: 0.0,
            });
            icon(
                &mut self.sc,
                Icon::Gem,
                x + w / 2.0,
                ay + ah / 2.0,
                ah * 0.36,
                th.gold,
            );
        } else {
            motif(
                &mut self.sc,
                x + pad,
                ay,
                w - 2.0 * pad,
                ah,
                gfx::hash(&c.name),
                col.mix(th.tint(gfx::hash(&c.name) % 8), 0.45),
                dark,
            );
        }
        let size = if w < 84.0 { 10.0 } else { 11.0 };
        let ny = ay + ah + 10.0;
        let nm = if c.source && c.name.is_empty() {
            "Carte-sursă".to_string()
        } else {
            c.name.clone()
        };
        let lines = wrap(&nm, size, w - 2.0 * pad);
        for (i, l) in lines.iter().take(2).enumerate() {
            self.sc.text(
                x + w / 2.0,
                ny + i as f32 * (size + 2.0),
                &fit(l, size, w - 8.0),
                size,
                p.ink,
                Align::Center,
                true,
            );
        }
        let ty = ny + lines.len().min(2) as f32 * (size + 2.0) + 4.0;
        if !c.text.is_empty() {
            let room = ((y + h - 22.0 - ty) / 10.0).floor().max(0.0) as usize;
            for (i, l) in wrap(&c.text, 8.5, w - 2.0 * pad)
                .iter()
                .take(room.min(3))
                .enumerate()
            {
                self.sc.text(
                    x + w / 2.0,
                    ty + 3.0 + i as f32 * 10.0,
                    &fit(l, 8.5, w - 8.0),
                    8.5,
                    p.dim,
                    Align::Center,
                    false,
                );
            }
        }
        if let Some(a) = c.atk {
            badge(
                &mut self.sc,
                x + 13.0,
                y + h - 13.0,
                11.0,
                th.tint(0),
                &a.to_string(),
                None,
            );
        }
        if let Some(hp) = c.hp {
            badge(
                &mut self.sc,
                x + w - 13.0,
                y + h - 13.0,
                11.0,
                th.tint(1),
                &hp.to_string(),
                None,
            );
        }
        // cost
        if let Some(cost) = c.cost {
            self.sc.push(Prim::Circle {
                x: x + 12.0,
                y: y + 12.0,
                r: 11.0,
                fill: Paint::Radial(th.tint(3).lighten(0.5), th.tint(3)),
                stroke: Some(Stroke {
                    color: Color(255, 255, 255, 200),
                    w: 1.4,
                }),
                shadow: 3.0,
            });
            self.sc.text(
                x + 12.0,
                y + 12.5,
                &cost.to_string(),
                12.0,
                Color(255, 255, 255, 255),
                Align::Center,
                true,
            );
        }
        ring(&mut self.sc, th, x, y, w, h, r, st);
        if !tok.is_empty() {
            self.add_hit_live(Shape::Rect(x, y, w, h), tok, &c.name);
        }
    }

    /// Banner de jucător. Întoarce înălțimea.
    fn tcg_banner(&mut self, s: &Side, j1: bool, is_enemy: bool, face_tok: bool, zone_toks: bool) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let x0 = M;
        let w = self.w - 2.0 * M;
        let side_col = if j1 { th.tint(3) } else { th.tint(0) };
        let y0 = self.y;
        // stat-uri
        let mut life: Option<(String, String)> = None;
        let mut crystals: Vec<(String, i32, i32)> = vec![];
        let mut zones: Vec<(String, i32)> = vec![];
        let mut pills: Vec<(Icon, String, String)> = vec![];
        for (k, v) in &s.stats {
            let ic = icon_for_key(k);
            let nums: Vec<i32> = v
                .split(|c: char| !(c.is_ascii_digit() || c == '-'))
                .filter(|t| !t.is_empty() && *t != "-")
                .filter_map(|t| t.parse().ok())
                .collect();
            let kl = k.to_lowercase();
            if (kl.contains("zone") || kl.contains("zonă")) && nums.len() >= 2 {
                for (i, n) in nums.iter().enumerate() {
                    zones.push((format!("z{}", i + 1), *n));
                }
                continue;
            }
            if ic == Icon::Heart && life.is_none() {
                life = Some((k.clone(), v.clone()));
                pills.insert(0, (ic, k.clone(), v.clone()));
                continue;
            }
            if ic == Icon::Drop {
                if let Some((a, b)) = v.split_once('/') {
                    if let (Ok(a), Ok(b)) = (a.trim().parse::<i32>(), b.trim().parse::<i32>()) {
                        if b <= 12 {
                            crystals.push((k.clone(), a, b));
                            continue;
                        }
                    }
                }
            }
            pills.push((ic, k.clone(), v.clone()));
        }
        let name = if s.name.is_empty() {
            if j1 {
                "J1".to_string()
            } else {
                "J2".to_string()
            }
        } else {
            s.name.clone()
        };
        // înălțime: rând 1 = 52; pastile pe rând 2
        let pill_h = 22.0;
        let mut px = x0 + 66.0;
        let mut rows = 1;
        let right = x0 + w - 8.0;
        let mut pill_pos = vec![];
        let mut py = y0 + 30.0;
        // rezervă pentru titlu pe rândul 1: pastilele încep sub nume
        for (ic, k, v) in &pills {
            let txt = format!("{v}");
            let pw = gfx::pill_w(&txt, 11.0);
            if px + pw > right && px > x0 + 66.0 {
                px = x0 + 66.0;
                py += pill_h + 5.0;
                rows += 1;
            }
            pill_pos.push((px, py, *ic, k.clone(), txt));
            px += pw + 6.0;
        }
        let crys_h = if crystals.is_empty() {
            0.0
        } else {
            20.0 * crystals.len() as f32
        };
        let zone_h = if zones.is_empty() { 0.0 } else { 34.0 };
        let h = 34.0 + rows as f32 * (pill_h + 5.0) + crys_h + zone_h + 8.0;
        let top = if is_enemy { 0.0 } else { 0.0 };
        let _ = top;
        self.sc.push(Prim::Rect {
            x: x0,
            y: y0,
            w,
            h,
            r: 14.0,
            fill: Paint::VGrad(
                p.panel.lighten(0.2).mix(side_col, 0.06),
                p.panel.mix(side_col, 0.16),
            ),
            stroke: Some(Stroke {
                color: side_col.a(190),
                w: 1.4,
            }),
            shadow: 5.0,
        });
        // avatar
        let (ax, ay) = (x0 + 32.0, y0 + 30.0);
        let _ = &life;
        self.sc.push(Prim::Circle {
            x: ax,
            y: ay,
            r: 22.0,
            fill: Paint::Radial(side_col.lighten(0.45), side_col.darken(0.15)),
            stroke: Some(Stroke {
                color: p.frame,
                w: 2.0,
            }),
            shadow: 4.0,
        });
        let ch: String = name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        self.sc.text(
            ax,
            ay,
            &ch,
            20.0,
            Color(255, 255, 255, 255),
            Align::Center,
            true,
        );
        // nume + rol
        self.sc.text(
            x0 + 62.0,
            y0 + 14.0,
            &fit(&name, 15.0, w - 62.0 - 60.0),
            15.0,
            p.ink,
            Align::Left,
            true,
        );
        let tag = if j1 { "J1" } else { "J2" };
        self.sc.rect_s(
            x0 + w - 36.0,
            y0 + 7.0,
            28.0,
            15.0,
            7.5,
            Paint::Solid(side_col.a(40)),
            Stroke {
                color: side_col.a(170),
                w: 1.0,
            },
            0.0,
        );
        self.sc.text(
            x0 + w - 22.0,
            y0 + 14.5,
            tag,
            10.0,
            side_col,
            Align::Center,
            true,
        );
        // pastile
        for (px, py, ic, k, txt) in &pill_pos {
            let col = match ic {
                Icon::Deck => th.tint(4),
                Icon::Grave => p.dim,
                Icon::Hand => th.tint(3),
                Icon::Star => th.gold,
                Icon::Coin => th.gold,
                Icon::Heart => th.tint(0),
                _ => th.tint(gfx::hash(k)),
            };
            pill(
                &mut self.sc,
                *px,
                *py,
                pill_h,
                *ic,
                txt,
                col,
                p.ink,
                p.panel,
            );
            let _ = k;
        }
        let mut cy = y0 + 34.0 + rows as f32 * (pill_h + 5.0) + 3.0;
        for (k, a, b) in &crystals {
            let gs: f32 = 7.5;
            let step = (gs * 2.0 + 3.0).min((w - 120.0) / (*b as f32).max(1.0));
            self.sc.text(
                x0 + 12.0,
                cy + 7.0,
                &fit(k, 10.5, 74.0),
                10.5,
                p.dim,
                Align::Left,
                true,
            );
            for i in 0..*b {
                let gx = x0 + 90.0 + i as f32 * step + gs;
                if i < *a {
                    icon(&mut self.sc, Icon::Drop, gx, cy + 7.0, gs, th.tint(3));
                } else {
                    self.sc.push(Prim::Circle {
                        x: gx,
                        y: cy + 8.0,
                        r: gs * 0.55,
                        fill: Paint::Solid(p.dim.a(40)),
                        stroke: Some(Stroke {
                            color: p.dim.a(130),
                            w: 1.0,
                        }),
                        shadow: 0.0,
                    });
                }
            }
            self.sc.text(
                x0 + w - 10.0,
                cy + 7.0,
                &format!("{a}/{b}"),
                11.0,
                p.ink,
                Align::Right,
                true,
            );
            cy += 20.0;
        }
        if !zones.is_empty() {
            let n = zones.len() as f32;
            let zw = ((w - 24.0) / n - 8.0).clamp(46.0, 110.0);
            let mut zx = x0 + 12.0;
            for (tk, v) in &zones {
                let st = if zone_toks {
                    self.state_of(tk)
                } else {
                    State::Normal
                };
                let col = if *v <= 0 { th.tint(0) } else { th.tint(2) };
                self.sc.push(Prim::Rect {
                    x: zx,
                    y: cy,
                    w: zw,
                    h: 26.0,
                    r: 8.0,
                    fill: Paint::VGrad(p.panel.lighten(0.2), p.panel.mix(col, 0.2)),
                    stroke: Some(Stroke {
                        color: col.a(200),
                        w: 1.3,
                    }),
                    shadow: 2.0,
                });
                icon(&mut self.sc, Icon::Shield, zx + 14.0, cy + 13.0, 8.0, col);
                self.sc.text(
                    zx + 28.0,
                    cy + 13.5,
                    &format!("{} · {}", &tk[1..], v),
                    12.0,
                    p.ink,
                    Align::Left,
                    true,
                );
                ring(&mut self.sc, th, zx, cy, zw, 26.0, 8.0, st);
                if zone_toks {
                    self.add_hit_live(Shape::Rect(zx, cy, zw, 26.0), tk, tk);
                }
                zx += zw + 8.0;
            }
        }
        if face_tok {
            let st = self.state_of("face");
            ring(&mut self.sc, th, x0, y0, w, h, 14.0, st);
            self.add_hit_live(Shape::Rect(x0, y0, w, h), "face", "adversar");
        }
        self.y = y0 + h + 6.0;
    }

    fn tcg_field(&mut self, s: &Side, j1: bool, mover_side: bool) {
        let p = self.cx.pal.clone();
        let th = self.cx.th;
        let x0 = M;
        let w = self.w - 2.0 * M;
        let side_col = if j1 { th.tint(3) } else { th.tint(0) };
        let cw = if w >= 520.0 { 88.0 } else { 74.0 };
        let ch = cw * 1.38;
        let mut items: Vec<(Option<&Unit>, bool)> =
            s.units.iter().map(|u| (Some(u), false)).collect();
        if let Some(l) = &s.leader {
            items.insert(0, (Some(l), true));
        }
        let per = (((w - 16.0) + 6.0) / (cw + 6.0)).floor().max(1.0) as usize;
        let rows = if items.is_empty() {
            1
        } else {
            items.len().div_ceil(per)
        };
        let h = if items.is_empty() {
            30.0
        } else {
            rows as f32 * (ch + 8.0) + 14.0
        } + if s.extra.is_empty() {
            0.0
        } else {
            14.0 * s.extra.len().min(3) as f32
        };
        let y0 = self.y;
        self.sc.push(Prim::Rect {
            x: x0,
            y: y0,
            w,
            h: h.max(30.0),
            r: 16.0,
            fill: Paint::VGrad(
                p.sq_a
                    .mix(side_col, 0.05)
                    .a(if th.dark { 120 } else { 150 }),
                p.sq_b
                    .mix(side_col, 0.09)
                    .a(if th.dark { 130 } else { 140 }),
            ),
            stroke: Some(Stroke {
                color: p.panel_edge.a(200),
                w: 1.0,
            }),
            shadow: 0.0,
        });
        if items.is_empty() && s.extra.is_empty() {
            self.sc.text(
                x0 + w / 2.0,
                y0 + 16.0,
                "câmp liber",
                12.0,
                p.dim,
                Align::Center,
                false,
            );
        }
        for (i, (u, is_leader)) in items.iter().enumerate() {
            let (col, row) = (i % per, i / per);
            let n_in_row = (items.len() - row * per).min(per);
            let rw = n_in_row as f32 * (cw + 6.0) - 6.0;
            let x = x0 + (w - rw) / 2.0 + col as f32 * (cw + 6.0);
            let y = y0 + 8.0 + row as f32 * (ch + 8.0);
            let u = u.unwrap();
            let tok = unit_token(u, mover_side, *is_leader);
            let st = if tok.is_empty() {
                State::Normal
            } else {
                self.state_of(&tok)
            };
            self.tcg_unit(x, y, cw, ch, u, side_col, &tok, st);
        }
        let mut yy = y0
            + if items.is_empty() {
                18.0
            } else {
                rows as f32 * (ch + 8.0) + 12.0
            };
        for e in s.extra.iter().take(3) {
            self.sc.text(
                x0 + 10.0,
                yy,
                &fit(e, 10.5, w - 20.0),
                10.5,
                p.dim,
                Align::Left,
                false,
            );
            yy += 14.0;
        }
        self.y = y0 + h.max(30.0) + 6.0;
    }
}

fn unit_token(u: &Unit, mover_side: bool, is_leader: bool) -> String {
    if is_leader {
        return "lead".to_string();
    }
    let l = &u.label;
    if l.chars()
        .next()
        .map(|c| c.is_ascii_alphabetic())
        .unwrap_or(false)
        && l.chars().skip(1).all(|c| c.is_ascii_digit())
        && l.len() >= 2
    {
        return l.clone();
    }
    if l.chars().all(|c| c.is_ascii_digit()) && !l.is_empty() {
        return if mover_side {
            format!("m{l}")
        } else {
            format!("e{l}")
        };
    }
    String::new()
}

/// Desenează scena tcg. Întoarce `false` dacă textul nu a putut fi interpretat (cade pe scena generică).
pub fn draw(cv: &mut Cv, render: &str, title: &str, mover_one: bool) -> bool {
    let m = parse(render);
    if !(m.sides[0].present && m.sides[1].present) {
        return false;
    }
    let p = cv.cx.pal.clone();
    let th = cv.cx.th;
    if !title.is_empty() {
        cv.title(title);
    }
    // bară de stare: tura + faza + jucătorul la mutare
    {
        let x0 = M;
        let w = cv.w - 2.0 * M;
        let y0 = cv.y;
        cv.sc.push(Prim::Rect {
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
        if let Some((t, tot)) = m.turn {
            icon(&mut cv.sc, Icon::Clock, x + 7.0, y0 + 17.0, 7.5, th.tint(5));
            let lab = if tot > 0 {
                format!("tura {t}/{tot}")
            } else {
                format!("tura {t}")
            };
            cv.sc
                .text(x + 20.0, y0 + 17.5, &lab, 12.5, p.ink, Align::Left, true);
            x += tw(&lab, 12.5) + 30.0;
            if tot > 0 {
                cv.sc.push(Prim::Gauge {
                    x,
                    y: y0 + 14.0,
                    w: 54.0_f32.min(w * 0.14),
                    h: 6.0,
                    value: t as f32,
                    max: tot as f32,
                    color: th.tint(5),
                    label: String::new(),
                });
                x += 54.0_f32.min(w * 0.14) + 10.0;
            }
        }
        if !m.phase.is_empty() {
            let ph = fit(&m.phase, 11.5, (x0 + w - x - 120.0).max(40.0));
            cv.sc
                .text(x, y0 + 17.5, &ph, 11.5, p.dim, Align::Left, true);
        }
        let who = if mover_one { "J1" } else { "J2" };
        let col = if mover_one { th.tint(3) } else { th.tint(0) };
        let lab = format!("la mutare: {who}");
        let lw = tw(&lab, 11.5) + 26.0;
        cv.sc.rect_s(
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
        cv.sc.circle(
            x0 + w - lw + 6.0,
            y0 + 17.0,
            5.0,
            Paint::Radial(col.lighten(0.4), col),
        );
        cv.sc.text(
            x0 + w - lw + 15.0,
            y0 + 17.5,
            &lab,
            11.5,
            p.ink,
            Align::Left,
            true,
        );
        cv.y = y0 + 34.0 + 8.0;
    }
    let mover_idx = if mover_one { 1 } else { 0 };
    let has_face = cv.cx.union.contains("face");
    // jucătorul de sus (J2)
    let (top, bot) = (&m.sides[0], &m.sides[1]);
    cv.tcg_banner(
        top,
        false,
        mover_idx != 0,
        has_face && mover_idx != 0,
        mover_idx != 0,
    );
    cv.tcg_field(top, false, mover_idx == 0);
    // separator
    cv.sc.push(Prim::Line {
        x1: M + 20.0,
        y1: cv.y + 2.0,
        x2: cv.w - M - 20.0,
        y2: cv.y + 2.0,
        w: 1.2,
        color: p.dim.a(110),
        dash: true,
    });
    cv.y += 10.0;
    cv.tcg_field(bot, true, mover_idx == 1);
    cv.tcg_banner(
        bot,
        true,
        mover_idx != 1,
        has_face && mover_idx != 1,
        mover_idx != 1,
    );
    // mâna
    if !m.hand.is_empty() {
        let w = cv.w - 2.0 * M;
        let own = m.hand_j1 == mover_one;
        let lab = if m.hand_j1 {
            "Mâna lui J1"
        } else {
            "Mâna lui J2"
        };
        cv.sc.text(
            M + 6.0,
            cv.y + 8.0,
            lab,
            12.0,
            p.dim.mix(p.ink, 0.3),
            Align::Left,
            true,
        );
        cv.sc.text(
            cv.w - M - 6.0,
            cv.y + 8.0,
            &format!("{} cărți", m.hand.len()),
            11.0,
            p.dim,
            Align::Right,
            false,
        );
        cv.y += 20.0;
        let cw = if w >= 560.0 {
            96.0
        } else {
            ((w - 6.0 - 3.0 * 6.0) / 4.0).floor().clamp(70.0, 90.0)
        };
        let ch = cw * 1.46;
        let per = (((w - 6.0) + 6.0) / (cw + 6.0)).floor().max(1.0) as usize;
        let n = m.hand.len();
        let rows = n.div_ceil(per);
        let y0 = cv.y + 8.0;
        for (i, c) in m.hand.iter().enumerate() {
            let (col, row) = (i % per, i / per);
            let n_in_row = (n - row * per).min(per);
            let rw = n_in_row as f32 * (cw + 6.0) - 6.0;
            let x = M + (w - rw) / 2.0 + col as f32 * (cw + 6.0);
            // evantai: ușoară curbură verticală pe un singur rând
            let arc = if rows == 1 && n > 2 {
                let t = (i as f32 / (n as f32 - 1.0)) * 2.0 - 1.0;
                t * t * 10.0
            } else {
                0.0
            };
            let y = y0 + row as f32 * (ch + 8.0) + arc;
            let tok = if own {
                format!("h{}", c.id)
            } else {
                String::new()
            };
            let st = if tok.is_empty() {
                State::Normal
            } else {
                cv.state_of(&tok)
            };
            cv.tcg_hand_card(x, y, cw, ch, c, &tok, st);
        }
        let _ = th;
        cv.y = y0 + rows as f32 * (ch + 8.0) + 12.0;
    }
    // note
    for n in m.notes.iter().take(4) {
        let ls = wrap(n, 11.5, cv.w - 2.0 * M - 16.0);
        for l in ls.iter().take(2) {
            cv.sc
                .text(M + 8.0, cv.y + 8.0, l, 11.5, p.dim, Align::Left, false);
            cv.y += 15.0;
        }
    }
    cv.y += 4.0;
    true
}
