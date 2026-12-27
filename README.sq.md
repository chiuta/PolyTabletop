[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Shqip** · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Versioni: 1.0.0 · Përditësuar së fundi: 2026-11-28

## Çfarë është

PolyTabletop është një koleksion lojërash tavoline clean-room, i shkruar në Rust: 1200 lojëra të luajtshme kundër kompjuterit, në terminal ose në dritare grafike, plus lojë me një tastierë të përbashkët dhe lojë në rrjet për dy vetë.

## Përdorimi

- Ndërtimi: `cargo build --release`. Lista e lojërave: `polytabletop list`. Luaj: `polytabletop play chess`.
- Gjuha: `--lang xx` ose ndryshorja `POLYTABLETOP_LANG` (kodet: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` i liston.
- Ndërfaqja grafike: `cargo run --release -p polytabletop-gui`; gjuha zgjidhet te cilësimet.
- Version i ri? `polytabletop check-update` pyet `api.github.com` (GitHub sheh adresën tënde IP) nëse ka version më të ri. Vetëm kur e kërkon ti; nuk shkarkohet asgjë.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang sq play go --you two
```

## Lojërat

Tani mund të luhen 1200 lojëra, në terminal dhe në ndërfaqen grafike, në këto kategori:

| Kategoria | Lojëra |
|---|---|
| Abstrakte | 100 |
| Klasike | 100 |
| Familjare | 100 |
| Strategji | 100 |
| Festive | 100 |
| Bashkëpunuese | 100 |
| Letra | 100 |
| Me role (RPG) | 100 |
| Miniatura | 100 |
| Letra koleksioni (TCG) | 100 |
| Fëmijë | 100 |
| Zare | 100 |
| **Gjithsej** | **1200** |

## Gjuhët

PolyTabletop flet 27 gjuhë (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Komandat, ndërfaqja grafike dhe faqja e internetit janë përkthyer në të 27; titujt dhe rregullat e lojërave janë përkthyer ku ekziston përkthim, përndryshe shfaqen në anglisht. Jidishja shkruhet nga e djathta në të majtë. Përkthimet nuk janë rishikuar nga folës amtarë.

## Clean-room dhe shenjat tregtare

Rregullat vijnë vetëm nga përshkrime publike të lojërave; nuk përdoret kod, tekst, grafikë apo të dhëna të produkteve tregtare. Emrat e markave nuk përdoren kurrë për identifikues, tituj apo përmbajtje.

## Licenca

`Apache-2.0`; tekstet e plota te [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Kreditet

Autori: Alexio (Alexandru-Ionuț Chiuță), pjesë e serisë «Fără Frontiere» (pa kufij) të aplikacioneve trade-free. Kontakt: alexio@trom.tf. Faqja e prezantimit: <https://polytabletop.chiuta.ro>.

Dokumentacioni i plotë (anglisht dhe rumanisht): [README.md](README.md), [docs/](docs/).
