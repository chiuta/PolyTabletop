//! Model + parser de jetoane de carte/zar/domino (fără dependențe grafice).

// ───────────────────────────── model ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Deck {
    French,
    Italian,
    Spanish,
    Tarot,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Suit {
    Hearts,
    Diamonds,
    Clubs,
    Spades,
    Coins,
    Cups,
    Swords,
    Batons,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Rank {
    Ace,
    /// 2..=10
    Num(u8),
    Jack,
    Queen,
    King,
    /// calul (italiană/spaniolă) sau cavalerul (tarot)
    Knight,
    Joker,
    /// atu de tarot 1..=21
    Trump(u8),
    Excuse,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Option<Suit>,
    pub deck: Deck,
}

impl Card {
    /// Eticheta de colț (text: cifre și litere, fără simboluri speciale).
    pub fn label(&self) -> String {
        match self.rank {
            Rank::Ace => "A".into(),
            Rank::Num(n) => n.to_string(),
            Rank::Jack => match self.deck {
                Deck::Italian => "F".into(),
                Deck::Spanish => "10".into(),
                Deck::Tarot => "V".into(),
                Deck::French => "J".into(),
            },
            Rank::Queen => match self.deck {
                Deck::Tarot => "D".into(),
                _ => "Q".into(),
            },
            Rank::King => match self.deck {
                Deck::Italian | Deck::Tarot => "R".into(),
                Deck::Spanish => "12".into(),
                Deck::French => "K".into(),
            },
            Rank::Knight => match self.deck {
                Deck::Spanish => "11".into(),
                _ => "C".into(),
            },
            Rank::Joker => "Jk".into(),
            Rank::Trump(n) => n.to_string(),
            Rank::Excuse => "Ex".into(),
        }
    }

    /// Jetonul canonic ca în randările jocurilor (`10h`, `As`, `Fc`, `T12`, `Jk`).
    pub fn token(&self) -> String {
        match self.rank {
            Rank::Joker => return "Jk".into(),
            Rank::Excuse => return "Ex".into(),
            Rank::Trump(n) => return format!("T{n}"),
            _ => {}
        }
        let r = match (self.rank, self.deck) {
            (Rank::Ace, Deck::Italian | Deck::Spanish | Deck::Tarot) => "1".to_string(),
            (Rank::Ace, _) => "A".to_string(),
            _ => self.label(),
        };
        format!(
            "{r}{}",
            self.suit.map_or('?', |s| suit_letter(s, self.deck))
        )
    }
}

pub fn suit_letter(s: Suit, deck: Deck) -> char {
    match (s, deck) {
        (Suit::Hearts, _) => 'h',
        (Suit::Diamonds, _) => 'd',
        (Suit::Clubs, _) => 'c',
        (Suit::Spades, _) => 's',
        (Suit::Coins, Deck::Spanish) => 'o',
        (Suit::Coins, _) => 'd',
        (Suit::Cups, _) => 'c',
        (Suit::Swords, Deck::Spanish) => 'e',
        (Suit::Swords, _) => 's',
        (Suit::Batons, _) => 'b',
    }
}

/// Reguli de recunoaștere pentru un joc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub kind: SpecKind,
    pub jokers: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecKind {
    Cards(Deck),
    Domino,
}

/// Jocurile pentru care jetoanele sunt cunoscute cu certitudine (verificate pe sursele jocurilor).
pub fn spec_for(id: &str) -> Option<Spec> {
    let cards = |d: Deck, jokers: bool| {
        Some(Spec {
            kind: SpecKind::Cards(d),
            jokers,
        })
    };
    match id {
        "popa" | "treizeci1" | "casino" | "septica" | "macao" | "66" | "rummy" | "blackjack"
        | "poker" | "durak" | "skat" | "cribbage" | "euchre" | "inimi" | "pica" | "prinde"
        | "tarneeb" | "baloot" | "tablanet" | "trix" | "bridge" | "whist" | "belote"
        | "teenpatti" | "pescuit" => cards(Deck::French, false),
        "canasta" => cards(Deck::French, true),
        "briscola" | "scopa" => cards(Deck::Italian, false),
        "truco" => cards(Deck::Spanish, false),
        "tarot" => cards(Deck::Tarot, false),
        "domino" | "paigow" => Some(Spec {
            kind: SpecKind::Domino,
            jokers: false,
        }),
        _ => crate::layout_cards::extra_spec(id),
    }
}

// ───────────────────────────── parser ─────────────────────────────

fn parse_rank(r: &str, deck: Deck) -> Option<Rank> {
    Some(match (deck, r) {
        (Deck::French, "A") => Rank::Ace,
        (Deck::French, "J") => Rank::Jack,
        (Deck::French, "Q") => Rank::Queen,
        (Deck::French, "K") => Rank::King,
        (Deck::French, n) => match n.parse::<u8>().ok()? {
            v @ 2..=10 => Rank::Num(v),
            _ => return None,
        },
        (Deck::Italian, "A" | "1") => Rank::Ace,
        (Deck::Italian, "F") => Rank::Jack,
        (Deck::Italian, "C") => Rank::Knight,
        (Deck::Italian, "R") => Rank::King,
        (Deck::Italian, n) => match n.parse::<u8>().ok()? {
            v @ 2..=7 => Rank::Num(v),
            _ => return None,
        },
        (Deck::Spanish, n) => match n.parse::<u8>().ok()? {
            1 => Rank::Ace,
            v @ 2..=7 => Rank::Num(v),
            10 => Rank::Jack,
            11 => Rank::Knight,
            12 => Rank::King,
            _ => return None,
        },
        (Deck::Tarot, "V") => Rank::Jack,
        (Deck::Tarot, "C") => Rank::Knight,
        (Deck::Tarot, "D") => Rank::Queen,
        (Deck::Tarot, "R") => Rank::King,
        (Deck::Tarot, n) => match n.parse::<u8>().ok()? {
            1 => Rank::Ace,
            v @ 2..=10 => Rank::Num(v),
            _ => return None,
        },
    })
}

fn parse_suit(c: char, deck: Deck) -> Option<Suit> {
    Some(match (deck, c) {
        (Deck::French | Deck::Tarot, 'h' | '♥') => Suit::Hearts,
        (Deck::French | Deck::Tarot, 'd' | '♦') => Suit::Diamonds,
        (Deck::French | Deck::Tarot, 'c' | '♣') => Suit::Clubs,
        (Deck::French | Deck::Tarot, 's' | '♠') => Suit::Spades,
        (Deck::Italian, 'd') => Suit::Coins,
        (Deck::Italian, 'c') => Suit::Cups,
        (Deck::Italian, 's') => Suit::Swords,
        (Deck::Italian, 'b') => Suit::Batons,
        (Deck::Spanish, 'o') => Suit::Coins,
        (Deck::Spanish, 'c') => Suit::Cups,
        (Deck::Spanish, 'e') => Suit::Swords,
        (Deck::Spanish, 'b') => Suit::Batons,
        _ => return None,
    })
}

/// Un jeton izolat: `10h`, `As`, `7♥`, `Fc`, `T12`, `Ex`, `Jk` (dacă jokerii sunt permiși).
/// Sufixul în paranteze pătrate (`A♦[Ad]`) este ignorat.
pub fn parse_card(tok: &str, deck: Deck, jokers: bool) -> Option<Card> {
    let t = match tok.find('[') {
        Some(i) if i > 0 => &tok[..i],
        _ => tok,
    };
    if t.is_empty() || t.chars().count() > 4 {
        return None;
    }
    if jokers && t == "Jk" {
        return Some(Card {
            rank: Rank::Joker,
            suit: None,
            deck,
        });
    }
    if deck == Deck::Tarot {
        if t == "Ex" {
            return Some(Card {
                rank: Rank::Excuse,
                suit: None,
                deck,
            });
        }
        if let Some(n) = t.strip_prefix('T') {
            let v: u8 = n.parse().ok()?;
            if (1..=21).contains(&v) {
                return Some(Card {
                    rank: Rank::Trump(v),
                    suit: None,
                    deck,
                });
            }
            return None;
        }
    }
    let last = t.chars().last()?;
    let suit = parse_suit(last, deck)?;
    let rank_s = &t[..t.len() - last.len_utf8()];
    let rank = parse_rank(rank_s, deck)?;
    Some(Card {
        rank,
        suit: Some(suit),
        deck,
    })
}

/// O piesă de domino `a-b` / `a|b` (0..=9).
pub fn parse_domino(tok: &str) -> Option<(u8, u8)> {
    let t = match tok.find('[') {
        Some(i) if i > 0 => &tok[..i],
        _ => tok,
    };
    let (a, b) = t.split_once('-').or_else(|| t.split_once('|'))?;
    if a.len() != 1 || b.len() != 1 {
        return None;
    }
    let (a, b) = (a.parse::<u8>().ok()?, b.parse::<u8>().ok()?);
    Some((a, b))
}

/// Părțile unei mutări / ale unui jeton compus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Card(Card),
    Domino(u8, u8),
    /// alegerea unei culori (`7h:h`)
    Suit(Suit),
    /// separator sau cuvânt
    Text(String),
    /// sfârșitul lanțului de domino: stânga (`:S`) / dreapta (`:D`)
    Arrow(bool),
}

impl Part {
    pub fn is_piece(&self) -> bool {
        matches!(self, Part::Card(_) | Part::Domino(..))
    }
}

fn word_part(w: &str, spec: Spec, after_colon: bool) -> Part {
    match spec.kind {
        SpecKind::Cards(deck) => {
            if let Some(c) = parse_card(w, deck, spec.jokers) {
                return Part::Card(c);
            }
            if after_colon && w.chars().count() == 1 {
                if let Some(s) = parse_suit(w.chars().next().unwrap_or(' '), deck) {
                    return Part::Suit(s);
                }
            }
        }
        SpecKind::Domino => {
            if let Some((a, b)) = parse_domino(w) {
                return Part::Domino(a, b);
            }
            if after_colon && (w == "S" || w == "D") {
                return Part::Arrow(w == "S");
            }
        }
    }
    if w == "d" && matches!(spec.kind, SpecKind::Cards(_)) {
        return Part::Text("aruncă".into());
    }
    Part::Text(w.to_string())
}

/// Descompune o mutare în părți. Întoarce `None` dacă nu conține nicio carte/piesă.
pub fn parse_move(raw: &str, spec: Spec) -> Option<Vec<Part>> {
    let mut parts: Vec<Part> = Vec::new();
    let mut word = String::new();
    let mut after_colon = false;
    let flush = |word: &mut String, parts: &mut Vec<Part>, after_colon: bool| {
        if !word.is_empty() {
            parts.push(word_part(word, spec, after_colon));
            word.clear();
        }
    };
    for ch in raw.chars() {
        match ch {
            c if c.is_whitespace() => {
                flush(&mut word, &mut parts, after_colon);
                after_colon = false;
            }
            ':' | '>' | '+' => {
                flush(&mut word, &mut parts, after_colon);
                parts.push(Part::Text(ch.to_string()));
                after_colon = ch == ':';
            }
            c => word.push(c),
        }
    }
    flush(&mut word, &mut parts, after_colon);
    if parts.iter().any(Part::is_piece) {
        Some(parts)
    } else {
        None
    }
}

/// Un element dintr-un rând din randare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Card(Card),
    Domino(u8, u8),
    Back,
    /// durak: atac peste care se apără (`?>As`): (apărare, atac)
    Pair(Option<Card>, Card),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// mâna jucătorului (interactivă)
    Hand,
    /// masă / talon / capcană / aruncate
    Table,
    /// cărți ascunse ale adversarului (doar numărul)
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub label: String,
    pub role: Role,
    pub slots: Vec<Slot>,
}

fn clean_tok(t: &str) -> &str {
    let t = t.trim_matches(|c: char| matches!(c, ',' | '.' | ';' | '(' | ')' | '{' | '}'));
    // prefix „1:” (casino) sau „W:” (bridge)
    if let Some((p, rest)) = t.split_once(':') {
        let numeric = !p.is_empty() && p.chars().all(|c| c.is_ascii_digit());
        let dir = p.len() == 1 && p.chars().all(|c| matches!(c, 'N' | 'S' | 'E' | 'W' | 'V'));
        if (numeric || dir) && !rest.is_empty() {
            return rest;
        }
    }
    t
}

fn slot_of(tok: &str, spec: Spec) -> Option<Slot> {
    let t = clean_tok(tok);
    let t2 = t.trim_matches(|c: char| c == '[' || c == ']');
    if t2 == "??" {
        return Some(Slot::Back);
    }
    match spec.kind {
        SpecKind::Cards(deck) => {
            if let Some((l, r)) = t.split_once('>') {
                let att = parse_card(r, deck, spec.jokers)?;
                if l == "?" {
                    return Some(Slot::Pair(None, att));
                }
                return Some(Slot::Pair(Some(parse_card(l, deck, spec.jokers)?), att));
            }
            parse_card(t2, deck, spec.jokers)
                .or_else(|| parse_card(t, deck, spec.jokers))
                .map(Slot::Card)
        }
        SpecKind::Domino => parse_domino(t2).map(|(a, b)| Slot::Domino(a, b)),
    }
}

const DENY: [&str; 5] = ["contract", "licita", "scor", "puncte", "levate"];

fn role_of(label: &str) -> Role {
    let l = label.to_lowercase();
    if l.starts_with("mâna")
        || l.starts_with("mana")
        || l.starts_with("cărțile tale")
        || l.starts_with("cartile tale")
        || l.starts_with("piesele tale")
        || l.ends_with("(tu)")
        || l.contains("mâna ta")
        || l.contains("mana ta")
    {
        Role::Hand
    } else {
        Role::Table
    }
}

/// Numărul de cărți ascunse dintr-o linie („J2 are 13 cărți”, „Jucătorul 2: 7 piese”).
fn hidden_count(seg: &str) -> Option<(String, usize)> {
    let words: Vec<&str> = seg.split_whitespace().collect();
    for (i, w) in words.iter().enumerate() {
        let nxt = words.get(i + 1).copied().unwrap_or("");
        let is_unit =
            nxt.starts_with("cărți") || nxt.starts_with("carți") || nxt.starts_with("piese");
        if is_unit {
            if let Ok(n) = w
                .trim_matches(|c: char| !c.is_ascii_digit())
                .parse::<usize>()
            {
                let pre = words[..i].join(" ");
                let is_have = pre.ends_with("are")
                    || pre.ends_with("ține")
                    || pre.ends_with(':')
                    || pre.contains("(ascuns)");
                let who = pre.starts_with("J") || pre.starts_with("Adversar");
                let no_extra = i + 2 >= words.len()
                    || words[i + 2..]
                        .iter()
                        .all(|x| x.len() < 3 || x.starts_with('('));
                if is_have && who && n > 0 && n <= 60 && no_extra && !pre.contains("a luat") {
                    let label = pre
                        .trim_end_matches("are")
                        .trim_end_matches(':')
                        .trim()
                        .to_string();
                    return Some((label, n));
                }
            }
        }
    }
    None
}

/// Rândurile de cărți / piese dintr-o randare `render()`.
pub fn rows(spec: Spec, render: &str) -> Vec<Row> {
    let mut out = Vec::new();
    for line in render.lines() {
        // segmente independente: „…  — Jucător 2: [??] [??]” sau „… | libere: …”
        for seg in line.split(" | ").flat_map(|s| s.split(" — ")) {
            let seg = seg.trim();
            if seg.is_empty() {
                continue;
            }
            if let Some((label, tail)) = seg.split_once(": ") {
                let ll = label.to_lowercase();
                if DENY.iter().any(|d| ll.contains(d)) || label.is_empty() {
                    continue;
                }
                let tail = match tail.rfind(" a jucat ") {
                    Some(i) => &tail[i + 9..],
                    None => tail,
                };
                let mut slots = Vec::new();
                for tok in tail.split_whitespace() {
                    if let Some(s) = slot_of(tok, spec) {
                        slots.push(s);
                    } else if matches!(tok, "♥" | "♦" | "♣" | "♠") && !slots.is_empty() {
                        continue;
                    } else {
                        break;
                    }
                }
                if !slots.is_empty() {
                    let only_back = slots.iter().all(|s| *s == Slot::Back);
                    out.push(Row {
                        label: label.trim().to_string(),
                        role: if only_back {
                            Role::Hidden
                        } else {
                            role_of(label)
                        },
                        slots,
                    });
                    continue;
                }
            }
            if let Some((label, n)) = hidden_count(seg) {
                if matches!(spec.kind, SpecKind::Cards(_) | SpecKind::Domino) {
                    out.push(Row {
                        label,
                        role: Role::Hidden,
                        slots: vec![Slot::Back; n],
                    });
                }
            }
        }
    }
    out
}

// ───────────────────────────── zaruri ─────────────────────────────

/// Un rând de zaruri din randare: valori și dacă pot fi „ținute”.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiceRow {
    pub label: String,
    pub values: Vec<u8>,
    /// zarurile curente ale jucătorului (se pot ține)
    pub holdable: bool,
}

fn die_val(s: &str) -> Option<u8> {
    let v: u8 = s.trim_matches(|c: char| !c.is_ascii_digit()).parse().ok()?;
    (1..=6).contains(&v).then_some(v)
}

fn int_list(s: &str) -> Option<Vec<u8>> {
    let a = s.find('[')?;
    let b = s[a..].find(']')? + a;
    let inner = &s[a + 1..b];
    let mut v = Vec::new();
    for p in inner.split(',') {
        let t = p.trim();
        if t.len() != 1 {
            return None;
        }
        v.push(die_val(t)?);
    }
    (!v.is_empty() && v.len() <= 6).then_some(v)
}

/// Jocurile fără tablă grafică al căror `render()` conține zaruri recunoscute
/// (backgammon și ludo își desenează deja zarurile pe tablă).
pub fn has_dice(id: &str) -> bool {
    matches!(id, "zarpoker" | "zaruri5" | "barbut" | "snakes")
}

/// Rândurile de zaruri dintr-o randare (doar pentru [`has_dice`]).
pub fn dice_rows(render: &str) -> Vec<DiceRow> {
    let mut out = Vec::new();
    for line in render.lines() {
        let l = line.trim();
        // „Zaruri: [2, 3, 5, 6, 6] (pereche)”: zarurile curente, se pot ține
        if let Some(rest) = l.strip_prefix("Zaruri: ") {
            if let Some(v) = int_list(rest) {
                out.push(DiceRow {
                    label: "Zaruri".into(),
                    values: v,
                    holdable: true,
                });
            }
            continue;
        }
        for key in ["Ținute: ", "Mâna ta terminată: "] {
            if let Some(rest) = l.strip_prefix(key) {
                if let Some(v) = int_list(rest) {
                    out.push(DiceRow {
                        label: key.trim_end_matches(": ").into(),
                        values: v,
                        holdable: false,
                    });
                }
            }
        }
        // perechi „A și B”
        for key in [
            "Zaruri aruncate: ",
            "Zar de deschidere: ",
            "zar de început: ",
            "Ultima aruncare: ",
        ] {
            if let Some(i) = l.find(key) {
                let rest = &l[i + key.len()..];
                let mut it = rest.split_whitespace();
                if let (Some(a), Some("și"), Some(b)) = (it.next(), it.next(), it.next()) {
                    if let (Some(a), Some(b)) = (die_val(a), die_val(b)) {
                        out.push(DiceRow {
                            label: key.trim_end_matches(": ").trim().to_string(),
                            values: vec![a, b],
                            holdable: false,
                        });
                        break;
                    }
                }
            }
        }
        // „Runda 1: J1 [1, 1, 2, 3, 4] (pereche) contra J2 [3, 3, 3, 5, 6] (trei la fel)”
        if l.contains(" contra ") {
            for tag in ["J1 [", "J2 ["] {
                if let Some(i) = l.find(tag) {
                    if let Some(v) = int_list(&l[i + 2..]) {
                        out.push(DiceRow {
                            label: tag.trim_end_matches(" [").into(),
                            values: v,
                            holdable: false,
                        });
                    }
                }
            }
        }
        // „La mutare: jucătorul 1   Zar: 6”
        if let Some(i) = l.find("Zar: ") {
            if let Some(v) = l[i + 5..].split_whitespace().next().and_then(die_val) {
                out.push(DiceRow {
                    label: "Zar".into(),
                    values: vec![v],
                    holdable: false,
                });
            }
        }
    }
    out
}

