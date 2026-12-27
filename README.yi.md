[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

<div dir="rtl">

# **PolyTabletop**

ווערסיע: 1.0.0 · לעצטע דערנײַערונג: 2026-11-28

## וואָס עס איז

PolyTabletop איז אַ clean-room זאַמלונג פֿון טיש־שפּילן, געשריבן אין Rust: 1200 שפּילן וואָס מען קען שפּילן קעגן דעם קאָמפּיוטער, אין דער טערמינאַל אָדער אין אַ גראַפֿישן פֿענצטער, פּלוס שפּיל ביי איין קלאַוויאַטור און נעץ־שפּיל פֿאַר צוויי מענטשן.

## נוצן

- בויען: `cargo build --release`. ליסטע פֿון שפּילן: `polytabletop list`. שפּילן: `polytabletop play chess`.
- שפּראַך: `--lang xx` אָדער די וועריאַבלע `POLYTABLETOP_LANG` (קאָדן: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` ווײַזט זיי.
- גראַפֿישער אינטערפֿייס: `cargo run --release -p polytabletop-gui`; די שפּראַך װערט אויסגעקליבן אין די איינשטעלונגען.
- נײַע ווערסיע? `polytabletop check-update` פֿרעגט `api.github.com` (GitHub זעט אײַער IP־אַדרעס) צי ס׳איז פֿאַראַן אַ נײַערע ווערסיע. נאָר ווען איר בעט; גאָרנישט ווערט נישט אַראָפּגעלאָדן.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang yi play go --you two
```

## שפּילן

איצט קען מען שפּילן 1200 שפּילן, אין דער טערמינאַל און אין דעם גראַפֿישן אינטערפֿייס, אין די קאַטעגאָריעס:

| קאַטעגאָריע | שפּילן |
|---|---|
| אַבסטראַקטע | 100 |
| קלאַסישע | 100 |
| משפּחה־שפּילן | 100 |
| סטראַטעגיע | 100 |
| פּאַרטי־שפּילן | 100 |
| קאָאָפּעראַטיװע | 100 |
| קאָרטן | 100 |
| ראָלן־שפּילן (RPG) | 100 |
| מיניאַטורן | 100 |
| זאַמלקאָרטן (TCG) | 100 |
| קינדער־שפּילן | 100 |
| װערפֿל־שפּילן | 100 |
| **סך־הכּל** | **1200** |

## שפּראַכן

PolyTabletop רעדט 27 שפּראַכן (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). די קאָמאַנד־שורה, דער גראַפֿישער אינטערפֿייס און דער וועבזײַטל זענען איבערגעזעצט אין אַלע 27; די טיטלען און כּללים פֿון די שפּילן זענען איבערגעזעצט וווּ עס איז פֿאַראַן אַן איבערזעצונג, אַנדערש װערן זיי געוויזן אויף ענגליש. ייִדיש װערט געשריבן פֿון רעכטס צו לינקס. די איבערזעצונגען זענען נישט איבערגעקוקט געוואָרן דורך מוטערשפּראַכיקע רעדנער.

## Clean-room און האַנדל־צייכנס

די כּללים קומען נאָר פֿון עפֿנטלעכע באַשרײַבונגען פֿון די שפּילן; עס װערט נישט גענוצט קיין קאָד, טעקסט, גראַפֿיק אָדער דאַטן פֿון האַנדל־פּראָדוקטן. מאַרקע־נעמען װערן קיינמאָל נישט גענוצט אין אידענטיפֿיצירערס, טיטלען אָדער אינהאַלט.

## דערלויבעניש

`Apache-2.0`; פֿולע טעקסטן אין [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## קרעדיטן

מחבר: Alexio (Alexandru-Ionuț Chiuță), טייל פֿון דער סעריע trade-free אַפּליקאַציעס «Fără Frontiere» («אָן גרענעצן»). קאָנטאַקט: alexio@trom.tf. פּרעזענטאַציע־בלאַט: <https://polytabletop.chiuta.ro>.

פֿולע דאָקומענטאַציע (אויף ענגליש און רומעניש): [README.md](README.md), [docs/](docs/).

</div>
