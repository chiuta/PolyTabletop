[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · **Slovenčina** · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Verzia: 1.0.0 · Posledná aktualizácia: 2026-11-28

## Čo to je

PolyTabletop je clean-room zbierka stolových hier napísaná v Ruste: 1200 hier, ktoré možno hrať proti počítaču, v termináli alebo v grafickom okne, a tiež hru pri jednej klávesnici a sieťovú hru pre dvoch.

## Použitie

- Zostavenie: `cargo build --release`. Zoznam hier: `polytabletop list`. Hra: `polytabletop play chess`.
- Jazyk: `--lang xx` alebo premenná `POLYTABLETOP_LANG` (kódy: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` ich vypíše.
- Grafické rozhranie: `cargo run --release -p polytabletop-gui`; jazyk sa vyberá v nastaveniach.
- Nová verzia? `polytabletop check-update` sa opýta `api.github.com` (GitHub uvidí vašu IP adresu), či existuje novšia verzia. Len na požiadanie; nič sa nesťahuje.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang sk play go --you two
```

## Hry

Teraz možno hrať 1200 hier, v termináli aj v grafickom rozhraní, v týchto kategóriách:

| Kategória | Hry |
|---|---|
| Abstraktné | 100 |
| Klasické | 100 |
| Rodinné | 100 |
| Stratégia | 100 |
| Spoločenské (party) | 100 |
| Kooperatívne | 100 |
| Karty | 100 |
| Hranie rolí (RPG) | 100 |
| Miniatúry | 100 |
| Zberateľské karty (TCG) | 100 |
| Detské | 100 |
| Kocky | 100 |
| **Spolu** | **1200** |

## Jazyky

PolyTabletop hovorí 27 jazykmi (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Príkazový riadok, grafické rozhranie aj web sú preložené do všetkých 27; názvy a pravidlá hier sú preložené tam, kde preklad existuje, inak sa zobrazia po anglicky. Jidiš sa píše sprava doľava. Preklady nekontrolovali rodení hovoriaci.

## Clean-room a ochranné známky

Pravidlá pochádzajú len z verejných opisov hier; nepoužíva sa kód, text, grafika ani údaje komerčných produktov. Názvy značiek sa nikdy nepoužívajú v identifikátoroch, názvoch ani obsahu.

## Licencia

`Apache-2.0`; úplné znenia v [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Autori

Autor: Alexio (Alexandru-Ionuț Chiuță), súčasť série trade-free aplikácií «Fără Frontiere» («bez hraníc»). Kontakt: alexio@trom.tf. Prezentačná stránka: <https://polytabletop.chiuta.ro>.

Úplná dokumentácia (po anglicky a rumunsky): [README.md](README.md), [docs/](docs/).
