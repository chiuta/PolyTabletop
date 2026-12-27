[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · **Hrvatski** · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Verzija: 1.0.0 · Zadnje ažuriranje: 2026-11-28

## Što je to

PolyTabletop je clean-room zbirka društvenih igara napisana u Rustu: 1200 igara koje se mogu igrati protiv računala, u terminalu ili u grafičkom prozoru, uz igru za jednom tipkovnicom i mrežnu igru za dvoje.

## Uporaba

- Izgradnja: `cargo build --release`. Popis igara: `polytabletop list`. Igranje: `polytabletop play chess`.
- Jezik: `--lang xx` ili varijabla `POLYTABLETOP_LANG` (kodovi: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` ih ispisuje.
- Grafičko sučelje: `cargo run --release -p polytabletop-gui`; jezik se bira u postavkama.
- Nova verzija? `polytabletop check-update` pita `api.github.com` (GitHub vidi vašu IP adresu) postoji li novija verzija. Samo na zahtjev; ništa se ne preuzima.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang hr play go --you two
```

## Igre

Sada se može igrati 1200 igara, u terminalu i u grafičkom sučelju, u ovim kategorijama:

| Kategorija | Igre |
|---|---|
| Apstraktne | 100 |
| Klasične | 100 |
| Obiteljske | 100 |
| Strategija | 100 |
| Društvene (party) | 100 |
| Kooperativne | 100 |
| Karte | 100 |
| Igranje uloga (RPG) | 100 |
| Minijature | 100 |
| Zbirne karte (TCG) | 100 |
| Dječje | 100 |
| Kocke | 100 |
| **Ukupno** | **1200** |

## Jezici

PolyTabletop govori 27 jezika (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Naredbeni redak, grafičko sučelje i web-stranica prevedeni su na svih 27; nazivi i pravila igara prevedeni su gdje prijevod postoji, a inače se prikazuju na engleskom. Jidiš se piše zdesna nalijevo. Prijevode nisu provjerili izvorni govornici.

## Clean-room i zaštitni znakovi

Pravila potječu samo iz javnih opisa igara; ne koristi se kod, tekst, grafika ni podaci komercijalnih proizvoda. Nazivi robnih marki nikad se ne koriste u identifikatorima, naslovima ni sadržaju.

## Licencija

`Apache-2.0`; potpuni tekstovi u [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Zasluge

Autor: Alexio (Alexandru-Ionuț Chiuță), dio serije trade-free aplikacija «Fără Frontiere» («bez granica»). Kontakt: alexio@trom.tf. Prezentacijska stranica: <https://polytabletop.chiuta.ro>.

Potpuna dokumentacija (na engleskom i rumunjskom): [README.md](README.md), [docs/](docs/).
