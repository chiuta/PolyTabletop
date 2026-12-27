[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · **Українська** · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Версія: 1.0.0 · Останнє оновлення: 2026-11-28

## Що це

PolyTabletop — це clean-room колекція настільних ігор, написана на Rust: 1200 ігор, у які можна грати проти комп'ютера, у терміналі або в графічному вікні, а також гра за однією клавіатурою та мережева гра для двох.

## Використання

- Збірка: `cargo build --release`. Список ігор: `polytabletop list`. Гра: `polytabletop play chess`.
- Мова: `--lang xx` або змінна `POLYTABLETOP_LANG` (коди: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` виводить їх список.
- Графічний інтерфейс: `cargo run --release -p polytabletop-gui`; мову обирають у налаштуваннях.
- Нова версія? `polytabletop check-update` запитує в `api.github.com` (GitHub бачить вашу IP-адресу), чи є новіша версія. Лише на ваше прохання; нічого не завантажується.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang uk play go --you two
```

## Ігри

Зараз можна грати в 1200 ігор, у терміналі та в графічному інтерфейсі, у таких категоріях:

| Категорія | Ігри |
|---|---|
| Абстрактні | 100 |
| Класичні | 100 |
| Родинні | 100 |
| Стратегії | 100 |
| Вечірки | 100 |
| Кооперативні | 100 |
| Карти | 100 |
| Рольові (RPG) | 100 |
| Мініатюри | 100 |
| Колекційні карти (TCG) | 100 |
| Дитячі | 100 |
| Кості | 100 |
| **Усього** | **1200** |

## Мови

PolyTabletop говорить 27 мовами (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Командний рядок, графічний інтерфейс і вебсайт перекладено всіма 27; назви й правила ігор перекладено там, де переклад є, а інакше показано англійською. Їдиш пишеться справа наліво. Переклади не перевіряли носії мови.

## Clean-room і торговельні марки

Правила беруться лише з публічних описів ігор; код, текст, графіка й дані комерційних продуктів не використовуються. Назви торговельних марок ніколи не використовуються в ідентифікаторах, назвах чи вмісті.

## Ліцензія

`Apache-2.0`; повні тексти в [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Автори

Автор: Alexio (Alexandru-Ionuț Chiuță), частина серії trade-free застосунків «Fără Frontiere» («без кордонів»). Контакт: alexio@trom.tf. Сторінка проєкту: <https://polytabletop.chiuta.ro>.

Повна документація (англійською та румунською): [README.md](README.md), [docs/](docs/).
