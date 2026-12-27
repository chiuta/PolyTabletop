[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Čeština** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Verze: 1.0.0 · Poslední aktualizace: 2026-11-28

## Co to je

PolyTabletop je clean-room sbírka deskových her napsaná v Rustu: 1200 her, které lze hrát proti počítači, v terminálu nebo v grafickém okně, a také hru u jedné klávesnice a síťovou hru pro dva.

## Použití

- Sestavení: `cargo build --release`. Seznam her: `polytabletop list`. Hra: `polytabletop play chess`.
- Jazyk: `--lang xx` nebo proměnná `POLYTABLETOP_LANG` (kódy: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` je vypíše.
- Grafické rozhraní: `cargo run --release -p polytabletop-gui`; jazyk se volí v nastavení.
- Nová verze? `polytabletop check-update` se zeptá `api.github.com` (GitHub uvidí vaši IP adresu), zda existuje novější verze. Jen na požádání; nic se nestahuje.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang cs play go --you two
```

## Hry

Nyní lze hrát 1200 her, v terminálu i v grafickém rozhraní, v těchto kategoriích:

| Kategorie | Hry |
|---|---|
| Abstraktní | 100 |
| Klasické | 100 |
| Rodinné | 100 |
| Strategie | 100 |
| Společenské (party) | 100 |
| Kooperativní | 100 |
| Karty | 100 |
| Hraní rolí (RPG) | 100 |
| Miniatury | 100 |
| Sběratelské karty (TCG) | 100 |
| Dětské | 100 |
| Kostky | 100 |
| **Celkem** | **1200** |

## Jazyky

PolyTabletop mluví 27 jazyky (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Příkazový řádek, grafické rozhraní i web jsou přeloženy do všech 27; názvy a pravidla her jsou přeloženy tam, kde překlad existuje, jinak se zobrazí anglicky. Jidiš se píše zprava doleva. Překlady nekontrolovali rodilí mluvčí.

## Clean-room a ochranné známky

Pravidla pocházejí jen z veřejných popisů her; nepoužívá se kód, text, grafika ani data komerčních produktů. Názvy značek se nikdy nepoužívají v identifikátorech, názvech ani obsahu.

## Licence

`Apache-2.0`; plná znění v [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Autoři

Autor: Alexio (Alexandru-Ionuț Chiuță), součást série trade-free aplikací «Fără Frontiere» («bez hranic»). Kontakt: alexio@trom.tf. Prezentační stránka: <https://polytabletop.chiuta.ro>.

Úplná dokumentace (anglicky a rumunsky): [README.md](README.md), [docs/](docs/).
