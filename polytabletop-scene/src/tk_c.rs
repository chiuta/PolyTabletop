//! Descompunerea mutărilor pentru familiile tcg / miniaturi: jetoane semantice
//! (`h3` = cartea 3 din mână, `m1` = unitatea mea 1, `e0` = unitatea adversă 0, `face` = adversarul).

/// Familii cu jetoane extinse (câmpul `ext` din `Tk`).
pub const EXT_NONE: u8 = 0;
pub const EXT_TCG: u8 = 1;

/// Mutări „de unitate”: primul număr este o unitate proprie, nu o carte din mână.
fn unit_verb(v: &str) -> bool {
    matches!(
        v,
        "atac" | "ataca" | "miss" | "bloc" | "retragere" | "provocare" | "lovitura"
    )
}

pub fn tcg(m: &str) -> Option<(Vec<String>, String)> {
    let words: Vec<&str> = m.split_whitespace().collect();
    if words.len() < 2 || m.contains(',') {
        return None;
    }
    let verb = words[0];
    let unit = unit_verb(verb);
    let mut toks: Vec<String> = Vec::new();
    let mut suf = String::from(verb);
    let mut nums = 0;
    for (i, w) in words.iter().enumerate().skip(1) {
        let wl = w.to_lowercase();
        if wl.chars().all(|c| c.is_ascii_digit()) && !wl.is_empty() {
            nums += 1;
            let t = if nums == 1 {
                if unit {
                    format!("m{wl}")
                } else {
                    format!("h{wl}")
                }
            } else if verb == "evo" {
                format!("m{wl}")
            } else if unit {
                format!("e{wl}")
            } else {
                format!("t{wl}")
            };
            toks.push(t);
        } else if wl.len() >= 2
            && wl.len() <= 4
            && wl
                .chars()
                .next()
                .map(|c| c.is_ascii_alphabetic())
                .unwrap_or(false)
            && wl[1..].chars().all(|c| c.is_ascii_digit())
        {
            toks.push(wl);
        } else if matches!(wl.as_str(), "f" | "p" | "direct") {
            toks.push("face".to_string());
        } else if (wl == "l" || wl == "c") && i == 1 && unit {
            toks.push("lead".to_string());
        } else {
            suf.push_str(&wl);
        }
    }
    if toks.is_empty() {
        None
    } else {
        Some((toks, suf))
    }
}

pub const EXT_MINI: u8 = 2;

fn single_upper(w: &str) -> bool {
    let mut c = w.chars();
    matches!((c.next(), c.next()), (Some(a), None) if a.is_ascii_uppercase())
}

/// Figurine cu literă: `A>c1`, `A>c1 xX`, `A pas`, `C xI` → jetoane `A`, `c1`, `X`.
pub fn mini(m: &str) -> Option<(Vec<String>, String)> {
    let words: Vec<&str> = m.split_whitespace().collect();
    let first = words.first()?;
    if matches!(*first, "mv" | "atq") && words.len() == 2 {
        if let Some((a, b)) = words[1].split_once('>') {
            return Some((vec![a.to_lowercase(), b.to_lowercase()], first.to_string()));
        }
    }
    let lead = first.split('>').next().unwrap_or("");
    if !single_upper(lead) {
        return None;
    }
    let mut toks = vec![];
    let mut suf = String::new();
    for w in &words {
        if let Some((l, r)) = w.split_once('>') {
            if single_upper(l) {
                toks.push(l.to_string());
            }
            if !r.is_empty() {
                toks.push(r.to_lowercase());
            }
        } else if single_upper(w) {
            toks.push(w.to_string());
        } else if w.len() == 2 && w.starts_with('x') && single_upper(&w[1..]) {
            toks.push(w[1..].to_string());
        } else {
            suf.push_str(w);
        }
    }
    if toks.is_empty() {
        None
    } else {
        Some((toks, suf))
    }
}

pub const EXT_STRAT: u8 = 3;

/// Strategie: `mut 5>0:1` → jetoanele `5`, `0` (sufix `mut1`); altfel generic.
pub fn strat(m: &str) -> Option<(Vec<String>, String)> {
    let words: Vec<&str> = m.split_whitespace().collect();
    if words.len() != 2 || !words[1].contains('>') || words[1].contains(',') {
        return None;
    }
    let (a, rest) = words[1].split_once('>')?;
    let (b, n) = rest.split_once(':').unwrap_or((rest, ""));
    if a.is_empty()
        || b.is_empty()
        || !a.chars().all(|c| c.is_ascii_digit())
        || !b.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    Some((
        vec![a.to_string(), b.to_string()],
        format!("{}{}", words[0], n),
    ))
}
