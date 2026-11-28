//! Din textul `render()` la o listă de blocuri structurate (grile, rânduri de jetoane,
//! zaruri, statistici, liste numerotate, text). Detecția este euristică și generică:
//! funcționează pentru orice joc, fără să cunoască formatul exact.

/// O grilă de caractere/jetoane (poate fi „zdrențuită”: rânduri cu lungimi diferite = hex).
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    /// celule pe rânduri (sus → jos)
    pub cells: Vec<Vec<String>>,
    /// numele fiecărei celule (`e2`, `4`…) sau gol dacă nu se cunoaște
    pub names: Vec<Vec<String>>,
    pub col_labels: Vec<String>,
    pub row_labels: Vec<String>,
    pub ragged: bool,
    /// rândurile din text, ca să știm ce linii au fost consumate
    pub first_line: usize,
    pub last_line: usize,
}

impl Grid {
    pub fn cols(&self) -> usize {
        self.cells.iter().map(|r| r.len()).max().unwrap_or(0)
    }
    pub fn rows(&self) -> usize {
        self.cells.len()
    }
}

/// Un element dintr-o listă numerotată.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub n: usize,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Title(String),
    Grid(Grid),
    /// șir compact de celule fără spații (`+...*..`) ; mai multe șiruri = rânduri
    Strip {
        label: String,
        chars: Vec<char>,
    },
    /// rând de jetoane scurte (`R2 R6 G5`, `3m 4m`)
    Tiles {
        label: String,
        toks: Vec<String>,
    },
    Dominoes {
        label: String,
        pairs: Vec<(u8, u8)>,
    },
    Dice {
        label: String,
        values: Vec<u8>,
    },
    Stats {
        label: String,
        items: Vec<(String, String)>,
    },
    Items {
        label: String,
        items: Vec<Item>,
    },
    /// desen ASCII (linii cu +--|)
    Art(Vec<String>),
    Note {
        label: String,
        text: String,
    },
    /// «La mutare: J1» — jucătorul la mutare (`Some(true)` = J1)
    Turn {
        who: Option<bool>,
        text: String,
    },
    /// legendă de sintaxă a mutărilor (estompată)
    Hint(String),
}

fn is_cell_tok(t: &str) -> bool {
    let n = t.chars().count();
    if n == 0 || n > 3 {
        return false;
    }
    // cuvinte mici minuscule (la, de, cu…) nu sunt celule
    if n >= 2 && t.chars().all(|c| c.is_lowercase()) {
        return false;
    }
    if t.chars()
        .any(|c| matches!(c, ':' | ',' | ';' | '(' | ')' | '[' | ']'))
    {
        return false;
    }
    if n >= 2 && t.ends_with('.') && t.chars().any(|c| c.is_alphabetic()) {
        return false;
    }
    true
}

fn tokens(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

fn is_row_cand(line: &str) -> bool {
    let t = tokens(line);
    t.len() >= 3 && t.iter().all(|x| is_cell_tok(x))
}

fn is_header(t: &[&str]) -> bool {
    if t.len() < 3 {
        return false;
    }
    if t.iter()
        .all(|x| x.chars().count() == 1 && x.chars().all(|c| c.is_ascii_alphabetic()))
    {
        // litere consecutive
        let v: Vec<u32> = t
            .iter()
            .map(|x| x.to_ascii_lowercase().chars().next().unwrap() as u32)
            .collect();
        return v.windows(2).all(|w| w[1] == w[0] + 1);
    }
    if t.iter()
        .all(|x| x.chars().all(|c| c.is_ascii_digit()) && x.len() <= 2)
    {
        let v: Vec<i32> = t.iter().filter_map(|x| x.parse().ok()).collect();
        return v.windows(2).all(|w| w[1] == w[0] + 1) || v.windows(2).all(|w| w[1] == w[0] - 1);
    }
    false
}

fn is_label_tok(x: &str) -> bool {
    (x.len() <= 2 && x.chars().all(|c| c.is_ascii_digit()))
        || (x.chars().count() == 1 && x.chars().all(|c| c.is_alphabetic()))
}

fn compact_ok(line: &str) -> bool {
    let n = line.chars().count();
    n >= 6
        && !line.contains(' ')
        && line.chars().all(|c| {
            matches!(
                c,
                '.' | '*'
                    | '#'
                    | '+'
                    | '-'
                    | 'x'
                    | 'X'
                    | 'o'
                    | 'O'
                    | '@'
                    | '&'
                    | '·'
                    | '_'
                    | '?'
                    | '0'..='9'
            )
        })
        && line
            .chars()
            .any(|c| matches!(c, '.' | '·' | '_' | '#' | '*'))
}

/// Caută grile; întoarce (grilă, interval de linii consumate).
fn find_grids(lines: &[&str]) -> Vec<Grid> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        // șiruri compacte (≥3 linii consecutive de aceeași lungime)
        if compact_ok(lines[i].trim_end()) {
            let len = lines[i].trim_end().chars().count();
            let mut j = i;
            while j < lines.len()
                && compact_ok(lines[j].trim_end())
                && lines[j].trim_end().chars().count() == len
            {
                j += 1;
            }
            if j - i >= 3 {
                let cells: Vec<Vec<String>> = lines[i..j]
                    .iter()
                    .map(|l| l.trim_end().chars().map(|c| c.to_string()).collect())
                    .collect();
                let names = cells.iter().map(|r| vec![String::new(); r.len()]).collect();
                out.push(Grid {
                    cells,
                    names,
                    col_labels: vec![],
                    row_labels: vec![],
                    ragged: false,
                    first_line: i,
                    last_line: j - 1,
                });
                i = j;
                continue;
            }
        }
        if !is_row_cand(lines[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && is_row_cand(lines[j]) {
            j += 1;
        }
        // bloc i..j ; elimină linii care nu seamănă (ex. 3 simboluri într-o legendă) – cerem ≥2 linii
        if let Some(g) = grid_from(&lines[i..j], i) {
            let last = g.last_line;
            out.push(g);
            i = last + 1;
        } else {
            i = j;
        }
    }
    out
}

fn grid_from(blk: &[&str], base: usize) -> Option<Grid> {
    let toks: Vec<Vec<&str>> = blk.iter().map(|l| tokens(l)).collect();
    // antet: prima sau ultima linie
    let hdr_top = is_header(&toks[0]);
    let hdr_bot = toks.len() > 1 && is_header(toks.last().unwrap());
    let mut start = 0;
    let mut end = toks.len();
    let mut header: Option<Vec<String>> = None;
    if hdr_top {
        header = Some(toks[0].iter().map(|s| s.to_string()).collect());
        start = 1;
    }
    if hdr_bot {
        if header.is_none() {
            header = Some(toks[end - 1].iter().map(|s| s.to_string()).collect());
        }
        end -= 1;
    }
    let data = &toks[start..end];
    let need = if header.is_some() { 1 } else { 3 };
    if data.len() < need {
        return None;
    }
    // numărul de coloane
    let n = match &header {
        Some(h) => h.len(),
        None => {
            let mut counts = std::collections::BTreeMap::new();
            for r in data {
                *counts.entry(r.len()).or_insert(0usize) += 1;
            }
            // cel mai frecvent; la egalitate cel mai mare
            let (&len, _) = counts.iter().max_by_key(|(l, c)| (**c, **l)).unwrap();
            // dacă rândurile au etichete numerice la stânga, len include eticheta
            len
        }
    };
    let ragged = header.is_none()
        && data
            .iter()
            .map(|r| r.len())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            > 1;
    let mut row_labels = Vec::new();
    let mut cells = Vec::new();
    let mut right_lab = false;
    let mut left_lab = false;
    if header.is_some() {
        for r in data {
            if r.len() == n + 1 && is_label_tok(r[0]) {
                left_lab = true;
            } else if r.len() == n + 2 && is_label_tok(r[0]) && r[0] == r[r.len() - 1] {
                left_lab = true;
                right_lab = true;
            } else if r.len() == n + 1 && is_label_tok(r[r.len() - 1]) {
                right_lab = true;
            }
        }
        for r in data {
            let mut a = 0;
            let mut b = r.len();
            if left_lab && r.len() > n {
                row_labels.push(r[0].to_string());
                a = 1;
            } else if right_lab && r.len() > n {
                row_labels.push(r[r.len() - 1].to_string());
            } else {
                row_labels.push(String::new());
            }
            if right_lab && b > a + n {
                b -= 1;
            }
            if b - a != n {
                // rând care nu se potrivește: tăiem/umplem
                b = (a + n).min(r.len());
            }
            cells.push(r[a..b].iter().map(|s| s.to_string()).collect::<Vec<_>>());
        }
    } else {
        // fără antet: etichetă numerică la stânga dacă toate rândurile încep cu număr descrescător/crescător
        let first: Vec<&str> = data.iter().map(|r| r[0]).collect();
        let nums: Vec<i32> = first.iter().filter_map(|s| s.parse().ok()).collect();
        let labelled = nums.len() == first.len()
            && nums.len() >= 2
            && (nums.windows(2).all(|w| w[1] == w[0] - 1)
                || nums.windows(2).all(|w| w[1] == w[0] + 1));
        // etichetă literă (hex: `a . . .`) dacă literele sunt consecutive
        let letters: Vec<u32> = first
            .iter()
            .filter(|s| s.chars().count() == 1 && s.chars().all(|c| c.is_ascii_alphabetic()))
            .map(|s| s.to_ascii_lowercase().chars().next().unwrap() as u32)
            .collect();
        let lab_letters = letters.len() == first.len()
            && letters.windows(2).all(|w| w[1] == w[0] + 1)
            && first.len() >= 3;
        for r in data {
            if labelled || lab_letters {
                row_labels.push(r[0].to_string());
                cells.push(r[1..].iter().map(|s| s.to_string()).collect::<Vec<_>>());
            } else {
                row_labels.push(String::new());
                cells.push(r.iter().map(|s| s.to_string()).collect::<Vec<_>>());
            }
        }
        if labelled || lab_letters {
            // eliminăm eticheta de la dreapta dacă e identică
            for (k, r) in data.iter().enumerate() {
                if r.len() > 2 && r[r.len() - 1] == r[0] && cells[k].len() > 2 {
                    cells[k].pop();
                }
            }
        }
    }
    let cols = cells.iter().map(|r| r.len()).max().unwrap_or(0);
    if cols < 2 {
        return None;
    }
    let col_labels: Vec<String> = header.clone().unwrap_or_default();
    let mut names = Vec::new();
    for (ri, r) in cells.iter().enumerate() {
        let mut nr = Vec::new();
        for ci in 0..r.len() {
            let cl = col_labels
                .get(ci)
                .map(|s| s.to_lowercase())
                .unwrap_or_default();
            let rl = row_labels.get(ri).cloned().unwrap_or_default();
            let nm = if !cl.is_empty() && !rl.is_empty() {
                format!("{cl}{rl}")
            } else if !cl.is_empty() {
                cl
            } else {
                String::new()
            };
            nr.push(nm);
        }
        names.push(nr);
    }
    let last_line = if hdr_bot {
        base + toks.len() - 1
    } else {
        base + end - 1
    };
    let first_line = base + start - if hdr_top { 1 } else { 0 };
    Some(Grid {
        cells,
        names,
        col_labels,
        row_labels,
        ragged,
        first_line,
        last_line,
    })
}

fn domino_tok(t: &str) -> Option<(u8, u8)> {
    let (a, b) = t.split_once('-')?;
    if a.len() > 2 || b.len() > 2 {
        return None;
    }
    let a: u8 = a.parse().ok()?;
    let b: u8 = b.parse().ok()?;
    (a <= 12 && b <= 12).then_some((a, b))
}

fn is_tile_tok(t: &str) -> bool {
    let n = t.chars().count();
    (1..=4).contains(&n)
        && !t.chars().any(|c| matches!(c, ',' | ';' | ':' | '(' | ')'))
        && t.chars().any(|c| c.is_ascii_digit() || c.is_uppercase())
        && !(n > 1 && t.chars().all(|c| c.is_lowercase()))
}

/// Lista de zaruri `[1, 2, 3]` → valori 1..=6.
fn dice_list(s: &str) -> Option<Vec<u8>> {
    let a = s.find('[')?;
    let b = s[a..].find(']')? + a;
    let mut v = Vec::new();
    for p in s[a + 1..b].split(',') {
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
    (!v.is_empty() && v.len() <= 8).then_some(v)
}

fn split_label(line: &str) -> (String, &str) {
    // „Eticheta: restul” — eticheta scurtă, fără ':' în ea
    if let Some((l, r)) = line.split_once(": ") {
        if l.chars().count() <= 40 && !l.contains(" — ") && !l.contains('|') {
            return (l.trim().to_string(), r.trim());
        }
    }
    (String::new(), line.trim())
}

fn stat_pair(seg: &str) -> Option<(String, String)> {
    let s = seg.trim().trim_matches(|c: char| c == '.' || c == ';');
    let (k, v) = s.rsplit_once(' ')?;
    let ok = !v.is_empty()
        && v.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '/' | '-' | '+' | '.' | '%'))
        && v.chars().any(|c| c.is_ascii_digit());
    if ok && !k.trim().is_empty() && k.chars().count() <= 28 {
        return Some((k.trim().to_string(), v.to_string()));
    }
    // „cheie: valoare”
    if let Some((k, v)) = s.split_once(": ") {
        if k.chars().count() <= 24 && v.chars().count() <= 16 {
            return Some((k.trim().to_string(), v.trim().to_string()));
        }
    }
    // „valoare cheie” (ex. „96 plăcuțe”)
    if let Some((v, k)) = s.split_once(' ') {
        if v.chars().all(|c| c.is_ascii_digit()) && !v.is_empty() && k.chars().count() <= 24 {
            return Some((k.trim().to_string(), v.to_string()));
        }
    }
    None
}

fn parse_stats(rest: &str) -> Option<Vec<(String, String)>> {
    let segs: Vec<&str> = if rest.contains(" | ") {
        rest.split(" | ").collect()
    } else if rest.contains("; ") {
        rest.split("; ").collect()
    } else {
        rest.split(", ").collect()
    };
    if segs.len() < 2 {
        let only = segs.first().map(|x| x.trim()).unwrap_or("");
        let numeric = only.rsplit_once(' ').map_or(false, |(_, v)| {
            !v.is_empty()
                && v.chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '/' | '-' | '+' | '.' | '%'))
                && v.chars().any(|c| c.is_ascii_digit())
        });
        if !numeric || only.chars().count() > 34 {
            return None;
        }
    }
    let mut items = Vec::new();
    let mut matched = 0;
    for s in &segs {
        if let Some(p) = stat_pair(s) {
            matched += 1;
            items.push(p);
        } else {
            let t = s.trim();
            if !t.is_empty() {
                items.push((t.to_string(), String::new()));
            }
        }
    }
    if matched == 0 || matched * 2 < segs.len() || items.len() > 16 {
        return None;
    }
    Some(items)
}

fn numbered_items(rest: &str) -> Option<Vec<Item>> {
    // „1) text; 2) text” sau „[4] text | [5] text”
    let mut items = Vec::new();
    let b: Vec<char> = rest.chars().collect();
    let mut marks: Vec<(usize, usize, usize)> = Vec::new(); // (start, end_of_marker, n)
    let mut i = 0;
    while i < b.len() {
        let at_start = i == 0 || matches!(b[i - 1], ' ' | ';' | '|');
        if at_start && b[i].is_ascii_digit() {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j + 1 < b.len() && b[j] == ')' && b[j + 1] == ' ' && j - i <= 3 {
                let n: usize = b[i..j].iter().collect::<String>().parse().unwrap_or(0);
                marks.push((i, j + 1, n));
                i = j + 1;
                continue;
            }
        }
        if at_start && b[i] == '[' {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < b.len() && b[j] == ']' {
                let n: usize = b[i + 1..j].iter().collect::<String>().parse().unwrap_or(0);
                marks.push((i, j + 1, n));
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    // numerele trebuie să fie consecutive (1,2,3…) sau crescătoare
    let marks: Vec<(usize, usize, usize)> = {
        let mut out: Vec<(usize, usize, usize)> = Vec::new();
        for m in marks {
            if out.last().map_or(true, |l| m.2 > l.2) {
                out.push(m);
            }
        }
        out
    };
    if marks.len() < 2 {
        return None;
    }
    for (k, &(_, e, n)) in marks.iter().enumerate() {
        let end = marks.get(k + 1).map(|m| m.0).unwrap_or(b.len());
        let t: String = b[e..end].iter().collect();
        let t = t
            .trim()
            .trim_end_matches(|c| c == ';' || c == '|')
            .trim()
            .to_string();
        items.push(Item { n, text: t });
    }
    Some(items)
}

/// Parsează întregul text.
/// Parsează un text fără titlu (ex. subsolul unei table dedicate).
pub fn parse_body(text: &str) -> Vec<Block> {
    parse_inner(text, true, false)
}

pub fn parse(render: &str, has_title: bool) -> Vec<Block> {
    parse_inner(render, has_title, true)
}

fn parse_inner(render: &str, has_title: bool, strip_first: bool) -> Vec<Block> {
    let lines: Vec<&str> = render.lines().collect();
    let grids = find_grids(&lines);
    let mut out: Vec<Block> = Vec::new();
    let mut skip = vec![false; lines.len()];
    let mut grid_at: std::collections::BTreeMap<usize, Grid> = std::collections::BTreeMap::new();
    for g in grids {
        for l in g.first_line..=g.last_line {
            skip[l] = true;
        }
        grid_at.insert(g.first_line, g);
    }
    // desen ASCII: ≥3 linii consecutive cu +--, |
    let is_art = |l: &str| {
        l.contains("+--")
            || l.contains("--+")
            || (l.contains('|') && l.contains("  |"))
            || l.contains("+-----")
    };
    let mut i = 0;
    let mut first_text = strip_first;
    while i < lines.len() {
        if let Some(g) = grid_at.remove(&i) {
            let last = g.last_line;
            out.push(Block::Grid(g));
            i = last + 1;
            continue;
        }
        if skip[i] {
            i += 1;
            continue;
        }
        let line = lines[i];
        let tl = line.trim();
        if tl.is_empty() || tl.starts_with("---") {
            i += 1;
            continue;
        }
        // desen
        if is_art(line) {
            let mut j = i;
            let mut art = Vec::new();
            while j < lines.len()
                && !skip[j]
                && (is_art(lines[j])
                    || lines[j].trim_start().starts_with('|')
                    || lines[j].contains('+')
                    || lines[j].trim().is_empty() == false
                        && lines[j]
                            .chars()
                            .filter(|c| matches!(c, '|' | '+' | '-' | '/' | '\\'))
                            .count()
                            >= 2)
            {
                art.push(lines[j].to_string());
                j += 1;
            }
            if art.len() >= 3 {
                out.push(Block::Art(art));
                i = j;
                continue;
            }
        }
        if first_text && has_title {
            first_text = false;
            // titlul vine din afară: păstrăm doar ce urmează după „Titlu — ”
            let rest = match tl.split_once(" — ") {
                Some((a, b)) if a.chars().count() <= 48 => Some(b.to_string()),
                _ => Some(tl.to_string()),
            };
            if let Some(r) = rest {
                classify(&r, &mut out);
            }
            i += 1;
            continue;
        }
        if first_text {
            first_text = false;
            // titlu: prima linie; partea după " — " devine notă
            let (t, rest) = match tl.split_once(" — ") {
                Some((a, b)) if a.chars().count() <= 48 => (a.to_string(), Some(b.to_string())),
                _ => {
                    if tl.chars().count() <= 60 && !tl.contains(": ") {
                        (tl.to_string(), None)
                    } else {
                        // linie lungă: nu e titlu
                        (String::new(), Some(tl.to_string()))
                    }
                }
            };
            if !t.is_empty() {
                out.push(Block::Title(t));
            }
            if let Some(r) = rest {
                classify(&r, &mut out);
            }
            i += 1;
            continue;
        }
        classify(tl, &mut out);
        i += 1;
    }
    // listele numerotate pe linii consecutive „1: text” / „1. text”
    merge_numbered(out)
}

fn merge_numbered(blocks: Vec<Block>) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    for b in blocks {
        if let Block::Note { label, text } = &b {
            if let Some(n) = label.parse::<usize>().ok().filter(|_| label.len() <= 3) {
                let it = Item {
                    n,
                    text: text.clone(),
                };
                if let Some(Block::Items { label: l, items }) = out.last_mut() {
                    if l.is_empty() {
                        items.push(it);
                        continue;
                    }
                }
                out.push(Block::Items {
                    label: String::new(),
                    items: vec![it],
                });
                continue;
            }
        }
        out.push(b);
    }
    // liste cu un singur element rămân note
    out.into_iter()
        .map(|b| match b {
            Block::Items { label, items } if items.len() == 1 && label.is_empty() => {
                let it = &items[0];
                Block::Note {
                    label: it.n.to_string(),
                    text: it.text.clone(),
                }
            }
            b => b,
        })
        .collect()
}

fn classify(line: &str, out: &mut Vec<Block>) {
    if let Some(r) = line.strip_prefix("=== ") {
        if let Some((_, rest)) = r.split_once(" === ") {
            return classify(rest.trim(), out);
        }
    }
    if line.contains(" — ") && !line.contains('|') {
        let segs: Vec<&str> = line.split(" — ").collect();
        // segmentele care nu au conținut propriu rămân lipite (ex. proză cu cezură)
        if segs.len() <= 4
            && segs
                .iter()
                .all(|s| s.chars().count() <= 70 || s.contains(": "))
        {
            for sg in segs {
                if !sg.trim().is_empty() {
                    classify_seg(sg.trim(), out);
                }
            }
            return;
        }
    }
    classify_seg(line, out);
}

fn classify_seg(line: &str, out: &mut Vec<Block>) {
    let low = line.to_lowercase();
    if let Some(r) = low
        .strip_prefix("la mutare:")
        .or_else(|| low.strip_prefix("la rând:"))
    {
        let full = line[line.len() - r.len()..].trim().to_string();
        let (t, hint) = match full.split_once(" (") {
            Some((a, b)) => (a.trim().to_string(), Some(format!("({b}"))),
            None => (full.clone(), None),
        };
        let _ = &hint;
        let who = if t.starts_with("J1")
            || t.contains("Jucătorul 1")
            || t.contains("Jucător 1")
            || t.starts_with("X")
        {
            Some(true)
        } else if t.starts_with("J2")
            || t.contains("Jucătorul 2")
            || t.contains("Jucător 2")
            || t.starts_with("O")
        {
            Some(false)
        } else {
            None
        };
        out.push(Block::Turn { who, text: t });
        if let Some(h) = hint {
            out.push(Block::Hint(h));
        }
        return;
    }
    if low.starts_with("mutări:")
        || low.starts_with("mutare:")
        || low.starts_with("mutări posibile:")
    {
        out.push(Block::Hint(line.to_string()));
        return;
    }
    let (label, rest) = split_label(line);
    // zaruri
    if let Some(v) = dice_list(rest) {
        if rest.trim_start().starts_with('[') || !label.is_empty() {
            out.push(Block::Dice { label, values: v });
            return;
        }
    }
    if label.is_empty() {
        let lw = line.to_lowercase();
        for key in [
            "zar: ",
            "zarul: ",
            "zarul a dat ",
            "a dat ",
            "zar de început: ",
        ] {
            if let Some(ix) = lw.find(key) {
                let tail = &line[ix + key.len()..];
                if let Some(d) = tail.split_whitespace().next().and_then(|w| {
                    w.trim_matches(|c: char| !c.is_ascii_digit())
                        .parse::<u8>()
                        .ok()
                }) {
                    if (1..=6).contains(&d) {
                        out.push(Block::Dice {
                            label: "Zar".into(),
                            values: vec![d],
                        });
                        // restul liniei rămâne ca stare
                        let head = line[..ix]
                            .trim()
                            .trim_end_matches(|c: char| c == '(' || c == '—' || c == ',')
                            .trim();
                        if !head.is_empty() {
                            out.push(Block::Note {
                                label: String::new(),
                                text: head.to_string(),
                            });
                        }
                        return;
                    }
                }
            }
        }
    }
    // zaruri după „ aruncat: a și b”
    if let Some(ix) = line.find(" și ") {
        let l = &line[..ix];
        let r = &line[ix + 4..];
        let a = l
            .split_whitespace()
            .last()
            .and_then(|w| w.parse::<u8>().ok());
        let b = r.split_whitespace().next().and_then(|w| {
            w.trim_matches(|c: char| !c.is_ascii_digit())
                .parse::<u8>()
                .ok()
        });
        if let (Some(a), Some(b)) = (a, b) {
            let lw = l.to_lowercase();
            if (1..=6).contains(&a)
                && (1..=6).contains(&b)
                && (lw.contains("zar") || lw.contains("arunc"))
            {
                out.push(Block::Dice {
                    label: label.clone(),
                    values: vec![a, b],
                });
                return;
            }
        }
    }
    // șiruri de domino
    let toks: Vec<&str> = rest.split_whitespace().collect();
    if !toks.is_empty() && toks.len() <= 40 && toks.iter().all(|t| domino_tok(t).is_some()) {
        out.push(Block::Dominoes {
            label,
            pairs: toks.iter().filter_map(|t| domino_tok(t)).collect(),
        });
        return;
    }
    // liste numerotate
    if let Some(items) = numbered_items(rest) {
        out.push(Block::Items { label, items });
        return;
    }
    // șir de jetoane scurte
    if toks.len() >= 2
        && toks.len() <= 40
        && toks.iter().all(|t| is_tile_tok(t))
        && !label.is_empty()
    {
        out.push(Block::Tiles {
            label,
            toks: toks.iter().map(|s| s.to_string()).collect(),
        });
        return;
    }
    if label.is_empty()
        && !line.contains('|')
        && !line.contains(';')
        && toks.len() >= 3
        && toks.len() <= 40
        && toks.iter().all(|t| is_tile_tok(t))
    {
        out.push(Block::Tiles {
            label: String::new(),
            toks: toks.iter().map(|s| s.to_string()).collect(),
        });
        return;
    }
    // statistici
    if let Some(items) = parse_stats(rest) {
        out.push(Block::Stats { label, items });
        return;
    }
    // șir compact după etichetă (pistă)
    if !label.is_empty() && compact_ok(rest) {
        out.push(Block::Strip {
            label,
            chars: rest.chars().collect(),
        });
        return;
    }
    out.push(Block::Note {
        label,
        text: rest.to_string(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_chess_like() {
        let r = "    a b c d\n 4  . . X .  4\n 3  . O . .  3\n 2  . . . .  2\n 1  . . . .  1\n    a b c d\nLa mutare: J1";
        let b = parse(r, false);
        let g = b
            .iter()
            .find_map(|b| {
                if let Block::Grid(g) = b {
                    Some(g)
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(g.rows(), 4);
        assert_eq!(g.cols(), 4);
        assert_eq!(g.names[0][2], "c4");
        assert_eq!(g.cells[0][2], "X");
    }

    #[test]
    fn items_and_stats() {
        let r = "Joc — tura 1\nJ1 (Tribul): viață 20 | energie 1/1 | mână 5\nMâna ta (J1): 1) A (unitate cost 5, 6/5); 2) B (vrajă cost 2)";
        let b = parse(r, false);
        assert!(b.iter().any(|b| matches!(b, Block::Stats { .. })));
        assert!(b
            .iter()
            .any(|b| matches!(b, Block::Items { items, .. } if items.len() == 2)));
    }

    #[test]
    fn dice_dom() {
        let b = parse("T\nZaruri: [2, 3, 5]\nMâna: 3-4 0-3", false);
        assert!(b
            .iter()
            .any(|b| matches!(b, Block::Dice { values, .. } if values.len() == 3)));
        assert!(b
            .iter()
            .any(|b| matches!(b, Block::Dominoes { pairs, .. } if pairs.len() == 2)));
    }
}
