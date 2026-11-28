//! Descompunerea mutărilor pentru familiile tcg / miniaturi: jetoane semantice
//! (`h3` = cartea 3 din mână, `m1` = unitatea mea 1, `e0` = unitatea adversă 0, `face` = adversarul).

/// Familii cu jetoane extinse (câmpul `ext` din `Tk`).
pub const EXT_NONE: u8 = 0;
pub const EXT_TCG: u8 = 1;

/// Mutări „de unitate”: primul număr este o unitate proprie, nu o carte din mână.
fn unit_verb(v: &str) -> bool {
    matches!(v, "atac" | "ataca" | "miss" | "bloc" | "retragere" | "provocare" | "lovitura")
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
                if unit { format!("m{wl}") } else { format!("h{wl}") }
            } else if verb == "evo" {
                format!("m{wl}")
            } else if unit {
                format!("e{wl}")
            } else {
                format!("t{wl}")
            };
            toks.push(t);
        } else if wl.len() >= 2 && wl.len() <= 4 && wl.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) && wl[1..].chars().all(|c| c.is_ascii_digit()) {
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
