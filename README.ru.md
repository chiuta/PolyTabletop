[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Русский** · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Версия: 1.0.0 · Последнее обновление: 2026-11-28

## Что это

PolyTabletop — это clean-room коллекция настольных игр, написанная на Rust: 1200 игр, в которые можно играть против компьютера, в терминале или в графическом окне, а также игра за одной клавиатурой и сетевая игра для двоих.

## Использование

- Сборка: `cargo build --release`. Список игр: `polytabletop list`. Игра: `polytabletop play chess`.
- Язык: `--lang xx` или переменная `POLYTABLETOP_LANG` (коды: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` выводит их список.
- Графический интерфейс: `cargo run --release -p polytabletop-gui`; язык выбирается в настройках.
- Новая версия? `polytabletop check-update` спрашивает у `api.github.com` (GitHub видит ваш IP-адрес), есть ли более новая версия. Только по вашему запросу; ничего не скачивается.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang ru play go --you two
```

## Игры

Сейчас можно играть в 1200 игр, в терминале и в графическом интерфейсе, в таких категориях:

| Категория | Игры |
|---|---|
| Абстрактные | 100 |
| Классические | 100 |
| Семейные | 100 |
| Стратегии | 100 |
| Вечеринка | 100 |
| Кооперативные | 100 |
| Карточные | 100 |
| Ролевые (RPG) | 100 |
| Миниатюры | 100 |
| Коллекционные карты (TCG) | 100 |
| Детские | 100 |
| Кости | 100 |
| **Всего** | **1200** |

## Языки

PolyTabletop говорит на 27 языках (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Командная строка, графический интерфейс и сайт переведены на все 27; названия и правила игр переведены там, где перевод есть, а иначе показываются по-английски. Идиш пишется справа налево. Переводы не проверялись носителями языка.

## Clean-room и товарные знаки

Правила берутся только из публичных описаний игр; код, текст, графика и данные коммерческих продуктов не используются. Названия торговых марок никогда не используются в идентификаторах, названиях и содержимом.

## Лицензия

`Apache-2.0`; полные тексты в [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Авторы

Автор: Alexio (Alexandru-Ionuț Chiuță), часть серии trade-free приложений «Fără Frontiere» («без границ»). Контакт: alexio@trom.tf. Страница проекта: <https://polytabletop.chiuta.ro>.

Полная документация (на английском и румынском): [README.md](README.md), [docs/](docs/).
