//! Căutarea familiei și a skin-ului unui joc după id.
#[path = "table_data.rs"]
mod data;

pub use data::TABLE;

/// Familiile recunoscute.
pub const FAMILIES: &[&str] = &[
    "board", "cards", "dice", "tcg", "rpg", "coop", "strategy", "party", "kids", "family", "word",
    "deduce", "mini", "generic",
];

fn fam_static(f: &str) -> &'static str {
    FAMILIES
        .iter()
        .find(|x| **x == f)
        .copied()
        .unwrap_or("generic")
}

fn skin_static(s: &str) -> &'static str {
    crate::skin::SKINS
        .iter()
        .find(|x| **x == s)
        .copied()
        .unwrap_or("generic")
}

/// (familie, skin) pentru un id; dacă lipsește din tabel, deduce din categorie.
pub fn lookup(id: &str, category: &str) -> (&'static str, &'static str) {
    if let Ok(i) = TABLE.binary_search_by(|e| e.0.cmp(id)) {
        let e = TABLE[i];
        return (fam_static(e.1), skin_static(e.2));
    }
    match category {
        "Cărți" => ("cards", "felt"),
        "Zaruri" => ("dice", "ember"),
        "TCG" => ("tcg", "neon"),
        "Rol (RPG)" => ("rpg", "parchment"),
        "Cooperativ" => ("coop", "forest"),
        "Strategie" => ("strategy", "ocean"),
        "Party" => ("party", "candy"),
        "Copii" => ("kids", "candy"),
        "Familie" => ("family", "paper"),
        "Miniaturi" => ("mini", "slate"),
        "Abstract" | "Clasic" => ("board", "wood"),
        _ => ("generic", "generic"),
    }
}
