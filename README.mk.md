[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · **Македонски** · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Верзија: 1.0.0 · Последно ажурирање: 2026-11-28

## Што е ова

PolyTabletop е clean-room збирка на друштвени игри напишана во Rust: 1200 игри што може да се играат против компјутерот, во терминал или во графички прозорец, како и игра на една тастатура и мрежна игра за двајца.

## Употреба

- Градење: `cargo build --release`. Список на игри: `polytabletop list`. Играње: `polytabletop play chess`.
- Јазик: `--lang xx` или променливата `POLYTABLETOP_LANG` (кодови: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` ги прикажува.
- Графички интерфејс: `cargo run --release -p polytabletop-gui`; јазикот се избира во поставките.
- Нова верзија? `polytabletop check-update` прашува на `api.github.com` (GitHub ја гледа вашата IP адреса) дали има понова верзија. Само на барање; ништо не се презема.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang mk play go --you two
```

## Игри

Сега може да се играат 1200 игри, во терминал и во графичкиот интерфејс, во овие категории:

| Категорија | Игри |
|---|---|
| Апстрактни | 100 |
| Класични | 100 |
| Семејни | 100 |
| Стратегија | 100 |
| Забавни (party) | 100 |
| Кооперативни | 100 |
| Карти | 100 |
| Играње улоги (RPG) | 100 |
| Минијатури | 100 |
| Збирачки карти (TCG) | 100 |
| Детски | 100 |
| Коцки | 100 |
| **Вкупно** | **1200** |

## Јазици

PolyTabletop зборува 27 јазици (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Командната линија, графичкиот интерфејс и веб-страницата се преведени на сите 27; насловите и правилата на игрите се преведени таму каде што има превод, а инаку се прикажуваат на англиски. Јидишот се пишува оддесно налево. Преводите не ги провериле мајчини говорители.

## Clean-room и трговски марки

Правилата доаѓаат само од јавни описи на игрите; не се користат код, текст, графика или податоци од комерцијални производи. Имињата на марки никогаш не се користат во идентификатори, наслови или содржина.

## Лиценца

`Apache-2.0`; целосните текстови се во [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Автор

Автор: Alexio (Alexandru-Ionuț Chiuță), дел од серијата trade-free апликации «Fără Frontiere» («без граници»). Контакт: alexio@trom.tf. Презентациска страница: <https://polytabletop.chiuta.ro>.

Целосна документација (на англиски и романски): [README.md](README.md), [docs/](docs/).
