[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · **Esperanto** · [Latina](README.la.md)

# **PolyTabletop**

Versio: 1.0.0 · Lasta ĝisdatigo: 2026-11-28

## Kio ĝi estas

PolyTabletop estas clean-room kolekto de tabulludoj verkita en Rust: 1200 ludeblaj ludoj kontraŭ la komputilo, en la terminalo aŭ en grafika fenestro, plie ludo ĉe unu klavaro kaj reta ludo por du personoj.

## Uzado

- Konstruo: `cargo build --release`. Listo de ludoj: `polytabletop list`. Ludi: `polytabletop play chess`.
- Lingvo: `--lang xx` aŭ la variablo `POLYTABLETOP_LANG` (kodoj: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` listigas ilin.
- Grafika interfaco: `cargo run --release -p polytabletop-gui`; la lingvo estas elektata en la agordoj.
- Nova versio? `polytabletop check-update` demandas al `api.github.com` (GitHub vidas vian IP-adreson), ĉu ekzistas pli nova versio. Nur laŭ via peto; nenio estas elŝutata.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang eo play go --you two
```

## Ludoj

Nun eblas ludi 1200 ludojn, en la terminalo kaj en la grafika interfaco, en ĉi tiuj kategorioj:

| Kategorio | Ludoj |
|---|---|
| Abstraktaj | 100 |
| Klasikaj | 100 |
| Familiaj | 100 |
| Strategio | 100 |
| Festaj | 100 |
| Kunlaboraj | 100 |
| Kartoj | 100 |
| Rolludoj (RPG) | 100 |
| Miniaturoj | 100 |
| Kolekteblaj kartoj (TCG) | 100 |
| Porinfanaj | 100 |
| Ĵetkuboj | 100 |
| **Entute** | **1200** |

## Lingvoj

PolyTabletop parolas 27 lingvojn (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). La komandlinio, la grafika interfaco kaj la retejo estas tradukitaj en ĉiujn 27; titoloj kaj reguloj de ludoj estas tradukitaj kie traduko ekzistas, alie ili aperas angle. La jida estas skribata de dekstre maldekstren. La tradukoj ne estas kontrolitaj de denaskaj parolantoj.

## Clean-room kaj varmarkoj

La reguloj venas nur el publikaj priskriboj de ludoj; neniu kodo, teksto, grafikaĵo aŭ datumo de komercaj produktoj estas uzata. Markonomoj neniam estas uzataj en identigiloj, titoloj aŭ enhavo.

## Permesilo

`Apache-2.0`; plenaj tekstoj en [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Dankoj

Aŭtoro: Alexio (Alexandru-Ionuț Chiuță), parto de la serio de trade-free aplikaĵoj «Fără Frontiere» («sen limoj»). Kontakto: alexio@trom.tf. Prezenta paĝo: <https://polytabletop.chiuta.ro>.

Plena dokumentaro (angle kaj rumane): [README.md](README.md), [docs/](docs/).
