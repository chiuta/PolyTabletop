[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · **Polski** · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Wersja: 1.0.0 · Ostatnia aktualizacja: 2026-11-28

## Czym jest

PolyTabletop to clean-room kolekcja gier planszowych napisana w Rust: 1200 gier, w które można grać przeciwko komputerowi, w terminalu lub w oknie graficznym, a także grę przy jednej klawiaturze i grę sieciową dla dwóch osób.

## Użycie

- Budowanie: `cargo build --release`. Lista gier: `polytabletop list`. Gra: `polytabletop play chess`.
- Język: `--lang xx` lub zmienna `POLYTABLETOP_LANG` (kody: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` je wypisuje.
- Interfejs graficzny: `cargo run --release -p polytabletop-gui`; język wybiera się w ustawieniach.
- Nowa wersja? `polytabletop check-update` pyta `api.github.com` (GitHub widzi Twój adres IP), czy istnieje nowsza wersja. Tylko na żądanie; nic nie jest pobierane.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang pl play go --you two
```

## Gry

Obecnie można zagrać w 1200 gier, w terminalu i w interfejsie graficznym, w tych kategoriach:

| Kategoria | Gry |
|---|---|
| Abstrakcyjne | 100 |
| Klasyczne | 100 |
| Rodzinne | 100 |
| Strategiczne | 100 |
| Imprezowe | 100 |
| Kooperacyjne | 100 |
| Karty | 100 |
| Fabularne (RPG) | 100 |
| Miniatury | 100 |
| Karty kolekcjonerskie (TCG) | 100 |
| Dla dzieci | 100 |
| Kości | 100 |
| **Razem** | **1200** |

## Języki

PolyTabletop mówi w 27 językach (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Wiersz poleceń, interfejs graficzny i strona internetowa są przetłumaczone na wszystkie 27; tytuły i zasady gier są przetłumaczone tam, gdzie istnieje tłumaczenie, a w pozostałych przypadkach pokazywane po angielsku. Jidysz zapisuje się od prawej do lewej. Tłumaczeń nie sprawdzili rodzimi użytkownicy języków.

## Clean-room i znaki towarowe

Zasady pochodzą wyłącznie z publicznych opisów gier; nie używa się kodu, tekstu, grafiki ani danych produktów komercyjnych. Nazwy marek nigdy nie są używane w identyfikatorach, tytułach ani treści.

## Licencja

`Apache-2.0`; pełne teksty w [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Autorzy

Autor: Alexio (Alexandru-Ionuț Chiuță), część serii aplikacji trade-free «Fără Frontiere» («bez granic»). Kontakt: alexio@trom.tf. Strona prezentacyjna: <https://polytabletop.chiuta.ro>.

Pełna dokumentacja (po angielsku i rumuńsku): [README.md](README.md), [docs/](docs/).
