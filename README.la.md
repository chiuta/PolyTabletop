[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · **Latina**

# **PolyTabletop**

Versio: 1.0.0 · Ultima renovatio: 2026-11-28

## Quid sit

PolyTabletop est collectio ludorum tabularium clean-room, lingua Rust scripta: 1200 ludi qui contra computatrum ludi possunt, in terminali vel in fenestra graphica, item ludus ad unam clavium tabulam et ludus retialis duobus hominibus.

## Usus

- Aedificatio: `cargo build --release`. Index ludorum: `polytabletop list`. Ludere: `polytabletop play chess`.
- Lingua: `--lang xx` vel variabilis `POLYTABLETOP_LANG` (codices: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` eos enumerat.
- Interfacies graphica: `cargo run --release -p polytabletop-gui`; lingua in optionibus eligitur.
- Nova versio? `polytabletop check-update` ab `api.github.com` (GitHub inscriptionem tuam IP videt) quaerit num recentior versio exstet. Solum cum rogas; nihil depromitur.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang la play go --you two
```

## Ludi

Nunc 1200 ludi ludi possunt, in terminali et in interfacie graphica, his in generibus:

| Genus | Ludi |
|---|---|
| Abstracti | 100 |
| Classici | 100 |
| Familiares | 100 |
| Consilium | 100 |
| Convivales | 100 |
| Cooperativi | 100 |
| Chartae | 100 |
| Ludi partium (RPG) | 100 |
| Miniaturae | 100 |
| Chartae collectibiles (TCG) | 100 |
| Puerorum | 100 |
| Tesserae | 100 |
| **Summa** | **1200** |

## Linguae

PolyTabletop XXVII linguis loquitur (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Linea mandatorum, interfacies graphica et situs interretialis in omnes XXVII translata sunt; tituli et regulae ludorum translata sunt ubi translatio exstat, aliter Anglice monstrantur. Iudaeogermanica a dextra ad sinistram scribitur. Translationes a nativis locutoribus non sunt recognitae.

## Clean-room et notae mercatoriae

Regulae ex publicis tantum ludorum descriptionibus veniunt; nullus codex, textus, imago vel datum productorum mercatoriorum adhibetur. Nomina notarum mercatoriarum numquam in identificatoribus, titulis vel contentis adhibentur.

## Licentia

`Apache-2.0`; textus pleni in [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Auctores

Auctor: Alexio (Alexandru-Ionuț Chiuță), pars seriei applicationum trade-free «Fără Frontiere» («sine finibus»). Contactus: alexio@trom.tf. Pagina praesentationis: <https://polytabletop.chiuta.ro>.

Documentatio plena (Anglice et Romanice): [README.md](README.md), [docs/](docs/).
