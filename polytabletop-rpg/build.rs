// Version (from ../VERSION) and Windows resources (icon, version info, manifest) without extra dependencies.
#[path = "../tools/release/winres.rs"]
mod winres;

fn main() {
    winres::emit_for_cargo("polytabletop-rpg", "PolyTabletop-RPG command-line toolkit");
}
