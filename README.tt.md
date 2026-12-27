[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Татарча** · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Версия: 1.0.0 · Соңгы яңарту: 2026-11-28

## Бу нәрсә

PolyTabletop — Rust телендә язылган clean-room өстәл уеннары җыелмасы: 1200 уен, аларны компьютерга каршы терминалда яки график тәрәзәдә уйнап була, шулай ук бер клавиатура артында уен һәм ике кеше өчен челтәр уены бар.

## Куллану

- Төзү: `cargo build --release`. Уеннар исемлеге: `polytabletop list`. Уйнау: `polytabletop play chess`.
- Тел: `--lang xx` яки `POLYTABLETOP_LANG` үзгәрүчәне (кодлар: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` аларны күрсәтә.
- График интерфейс: `cargo run --release -p polytabletop-gui`; тел көйләүләрдә сайлана.
- Яңа версия? `polytabletop check-update` `api.github.com` адресыннан (GitHub сезнең IP-адресыгызны күрә) яңарак версия бармы дип сорый. Бары тик сез сораганда; бернәрсә дә йөкләнми.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang tt play go --you two
```

## Уеннар

Хәзер 1200 уен уйнап була, терминалда да, график интерфейста да, түбәндәге категорияләрдә:

| Категория | Уеннар |
|---|---|
| Абстракт | 100 |
| Классик | 100 |
| Гаилә өчен | 100 |
| Стратегия | 100 |
| Күңел ачу (party) | 100 |
| Кооператив | 100 |
| Карталар | 100 |
| Рольле (RPG) | 100 |
| Миниатюралар | 100 |
| Коллекцион карталар (TCG) | 100 |
| Балалар өчен | 100 |
| Зарлар | 100 |
| **Барысы** | **1200** |

## Телләр

PolyTabletop 27 телдә сөйләшә (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Команда юлы, график интерфейс һәм сайт барлык 27 телгә тәрҗемә ителгән; уеннарның исемнәре һәм кагыйдәләре тәрҗемә булган җирдә тәрҗемәдә, булмаганда инглизчә күрсәтелә. Идиш уңнан сулга таба языла. Тәрҗемәләрне туган тел вәкилләре тикшермәгән.

## Clean-room һәм сәүдә билгеләре

Кагыйдәләр уеннарның ачык тасвирламаларыннан гына алына; коммерция продуктларының коды, тексты, графикасы яки мәгълүматы кулланылмый. Бренд исемнәре беркайчан да идентификаторларда, исемнәрдә яки эчтәлектә кулланылмый.

## Лицензия

`Apache-2.0`; тулы текстлар [LICENSE](LICENSE) файлларында. Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Авторлар

Автор: Alexio (Alexandru-Ionuț Chiuță), trade-free кушымталарның «Fără Frontiere» («чикләрсез») сериясе өлеше. Элемтә: alexio@trom.tf. Тәкъдим итү бите: <https://polytabletop.chiuta.ro>.

Тулы документация (инглиз һәм румын телләрендә): [README.md](README.md), [docs/](docs/).
