[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · **Հայերեն** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Տարբերակ: 1.0.0 · Վերջին թարմացում: 2026-11-28

## Ինչ է սա

PolyTabletop-ը clean-room սկզբունքով ստեղծված սեղանի խաղերի հավաքածու է՝ գրված Rust-ով. 1200 խաղարկելի խաղ համակարգչի դեմ՝ տերմինալում կամ գրաֆիկական պատուհանում, ինչպես նաև խաղ մեկ ստեղնաշարի առաջ և ցանցային խաղ երկու հոգու համար։

## Օգտագործում

- Կառուցում՝ `cargo build --release`։ Խաղերի ցանկ՝ `polytabletop list`։ Խաղալ՝ `polytabletop play chess`։
- Լեզու՝ `--lang xx` կամ `POLYTABLETOP_LANG` փոփոխականը (կոդեր՝ en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs`-ը դրանք ցուցադրում է։
- Գրաֆիկական միջերես՝ `cargo run --release -p polytabletop-gui`; լեզուն ընտրվում է կարգավորումներում։
- Նոր տարբերա՞կ։ `polytabletop check-update` հրամանը հարցնում է `api.github.com` հասցեին (GitHub-ը տեսնում է ձեր IP հասցեն), թե արդյոք կա ավելի նոր թողարկում։ Միայն ձեր խնդրանքով․ ոչինչ չի ներբեռնվում։

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang hy play go --you two
```

## Խաղեր

Այժմ կարելի է խաղալ 1200 խաղ՝ տերմինալում և գրաֆիկական միջերեսում, հետևյալ կատեգորիաներում՝

| Կատեգորիա | Խաղեր |
|---|---|
| Աբստրակտ | 100 |
| Դասական | 100 |
| Ընտանեկան | 100 |
| Ռազմավարություն | 100 |
| Երեկույթի | 100 |
| Կոոպերատիվ | 100 |
| Թղթախաղեր | 100 |
| Դերային (RPG) | 100 |
| Մանրակերտներ | 100 |
| Հավաքովի թղթեր (TCG) | 100 |
| Երեխաների | 100 |
| Զառախաղեր | 100 |
| **Ընդամենը** | **1200** |

## Լեզուներ

PolyTabletop-ը խոսում է 27 լեզվով (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina)։ Հրամանի տողը, գրաֆիկական միջերեսը և կայքը թարգմանված են բոլոր 27 լեզուներով. խաղերի վերնագրերը և կանոնները թարգմանված են այնտեղ, որտեղ թարգմանություն կա, հակառակ դեպքում ցուցադրվում են անգլերեն։ Իդիշը գրվում է աջից ձախ։ Թարգմանությունները չեն ստուգվել մայրենի լեզվով խոսողների կողմից։

## Clean-room և ապրանքանիշեր

Կանոնները վերցված են միայն խաղերի հանրային նկարագրություններից. առևտրային արտադրանքի ոչ մի կոդ, տեքստ, գրաֆիկա կամ տվյալ չի օգտագործվում։ Ապրանքանիշերի անունները երբեք չեն օգտագործվում նույնացուցիչների, վերնագրերի կամ բովանդակության մեջ։

## Լիցենզիա

`Apache-2.0`; ամբողջական տեքստերը՝ [LICENSE](LICENSE)։ Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)։

## Հեղինակներ

Հեղինակ՝ Alexio (Alexandru-Ionuț Chiuță), trade-free հավելվածների «Fără Frontiere» («առանց սահմանների») շարքի մաս։ Կապ՝ alexio@trom.tf։ Ներկայացման էջ՝ <https://polytabletop.chiuta.ro>։

Ամբողջական փաստաթղթերը (անգլերեն և ռումիներեն)՝ [README.md](README.md), [docs/](docs/)։
