[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · **Български** · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Версия: 1.0.0 · Последна промяна: 2026-11-28

## Какво е това

PolyTabletop е clean-room колекция от настолни игри, написана на Rust: 1200 игри, в които може да се играе срещу компютъра, в терминала или в графичен прозорец, както и игра на един екран и мрежова игра за двама.

## Употреба

- Компилиране: `cargo build --release`. Списък на игрите: `polytabletop list`. Игра: `polytabletop play chess`.
- Език: `--lang xx` или променливата `POLYTABLETOP_LANG` (кодове: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` ги изброява.
- Графичен интерфейс: `cargo run --release -p polytabletop-gui`; езикът се избира в настройките.
- Нова версия? `polytabletop check-update` пита `api.github.com` (GitHub вижда вашия IP адрес) дали има по-нова версия. Само по ваше желание; нищо не се изтегля.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang bg play go --you two
```

## Игри

Сега могат да се играят 1200 игри, в терминала и в графичния интерфейс, в тези категории:

| Категория | Игри |
|---|---|
| Абстрактни | 100 |
| Класически | 100 |
| Семейни | 100 |
| Стратегии | 100 |
| Парти | 100 |
| Кооперативни | 100 |
| Карти | 100 |
| Ролеви (RPG) | 100 |
| Миниатюри | 100 |
| Колекционерски карти (TCG) | 100 |
| Детски | 100 |
| Зарове | 100 |
| **Общо** | **1200** |

## Езици

PolyTabletop говори 27 езика (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Командният ред, графичният интерфейс и сайтът са преведени на всичките 27; заглавията и правилата на игрите са преведени там, където има превод, а иначе се показват на английски. Идишът се пише отдясно наляво. Преводите не са проверени от носители на езика.

## Clean-room и търговски марки

Правилата идват само от публични описания на игрите; не се използват код, текст, графики или данни от търговски продукти. Имена на марки никога не се използват в идентификатори, заглавия или съдържание.

## Лиценз

`Apache-2.0`; пълните текстове са в [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Автор

Автор: Alexio (Alexandru-Ionuț Chiuță), част от серията trade-free приложения «Fără Frontiere» («без граници»). Контакт: alexio@trom.tf. Страница за представяне: <https://polytabletop.chiuta.ro>.

Пълна документация (на английски и румънски): [README.md](README.md), [docs/](docs/).
