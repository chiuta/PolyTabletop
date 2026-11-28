//! JSON manual (fără serde).
use std::fmt;

/// Număr cu cel mult 2 zecimale, fără NaN/inf.
pub struct Jn(pub f32);

impl fmt::Display for Jn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = if self.0.is_finite() { self.0 } else { 0.0 };
        let r = (v * 100.0).round() / 100.0;
        if r == r.trunc() {
            write!(f, "{}", r as i64)
        } else {
            write!(f, "{r}")
        }
    }
}

/// Șir JSON cu ghilimele.
pub fn jstr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => {}
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Validator JSON minimal (pentru teste): `true` dacă `s` este un JSON corect format.
pub fn is_valid(s: &str) -> bool {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    let ok = value(&b, &mut i, 0);
    ws(&b, &mut i);
    ok && i == b.len()
}

fn ws(b: &[char], i: &mut usize) {
    while *i < b.len() && b[*i].is_whitespace() {
        *i += 1;
    }
}

fn value(b: &[char], i: &mut usize, d: usize) -> bool {
    if d > 64 {
        return false;
    }
    ws(b, i);
    match b.get(*i) {
        Some('{') => {
            *i += 1;
            ws(b, i);
            if b.get(*i) == Some(&'}') {
                *i += 1;
                return true;
            }
            loop {
                ws(b, i);
                if !string(b, i) {
                    return false;
                }
                ws(b, i);
                if b.get(*i) != Some(&':') {
                    return false;
                }
                *i += 1;
                if !value(b, i, d + 1) {
                    return false;
                }
                ws(b, i);
                match b.get(*i) {
                    Some(',') => *i += 1,
                    Some('}') => {
                        *i += 1;
                        return true;
                    }
                    _ => return false,
                }
            }
        }
        Some('[') => {
            *i += 1;
            ws(b, i);
            if b.get(*i) == Some(&']') {
                *i += 1;
                return true;
            }
            loop {
                if !value(b, i, d + 1) {
                    return false;
                }
                ws(b, i);
                match b.get(*i) {
                    Some(',') => *i += 1,
                    Some(']') => {
                        *i += 1;
                        return true;
                    }
                    _ => return false,
                }
            }
        }
        Some('"') => string(b, i),
        Some('t') => lit(b, i, "true"),
        Some('f') => lit(b, i, "false"),
        Some('n') => lit(b, i, "null"),
        Some(c) if c.is_ascii_digit() || *c == '-' => {
            let s = *i;
            *i += 1;
            while *i < b.len()
                && (b[*i].is_ascii_digit() || matches!(b[*i], '.' | 'e' | 'E' | '+' | '-'))
            {
                *i += 1;
            }
            b[s..*i].iter().collect::<String>().parse::<f64>().is_ok()
        }
        _ => false,
    }
}

fn lit(b: &[char], i: &mut usize, w: &str) -> bool {
    for c in w.chars() {
        if b.get(*i) != Some(&c) {
            return false;
        }
        *i += 1;
    }
    true
}

fn string(b: &[char], i: &mut usize) -> bool {
    if b.get(*i) != Some(&'"') {
        return false;
    }
    *i += 1;
    while *i < b.len() {
        match b[*i] {
            '"' => {
                *i += 1;
                return true;
            }
            '\\' => *i += 2,
            c if (c as u32) < 0x20 => return false,
            _ => *i += 1,
        }
    }
    false
}
