[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · **Русиньскый** · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Верзія: 1.0.0 · Послїдня актуалізація: 2026-11-28

## Што то є

PolyTabletop є clean-room колекція столовых гур, написана в Rust: 1200 гур, в котры мож граты проти компутера, в терміналї або в графічным окнї, а тот так гра при єднім клавіатурї і сітёва гра про двох.

## Хоснованя

- Збудованя: `cargo build --release`. Список гур: `polytabletop list`. Гра: `polytabletop play chess`.
- Язык: `--lang xx` або перемінна `POLYTABLETOP_LANG` (коды: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` іх выпише.
- Графічный інтерфейс: `cargo run --release -p polytabletop-gui`; язык ся выбера в наставлёваніх.
- Нова верзія? `polytabletop check-update` звідує ся `api.github.com` (GitHub видить вашу IP-адресу), ці є новша верзія. Лем на вашу просьбу; нич ся не стягує.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang rue play go --you two
```

## Гры

Теперь мож граты в 1200 гур, в терміналї і в графічнім інтерфейсї, в тых катеґоріях:

| Катеґорія | Гры |
|---|---|
| Абстрактны | 100 |
| Класічны | 100 |
| Родинны | 100 |
| Стратегія | 100 |
| Забавны (party) | 100 |
| Кооперативны | 100 |
| Карты | 100 |
| Роловы (RPG) | 100 |
| Мініатуры | 100 |
| Збераны карты (TCG) | 100 |
| Детьскы | 100 |
| Коцькы | 100 |
| **Разом** | **1200** |

## Языкы

PolyTabletop говорить 27 языками (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Командный рядок, графічный інтерфейс і веб-сайт переложены на вшыткых 27; назвы і правила гур переложены там, де переклад єст, а ліпше ся указують по анґліцькы. Їдыш ся пише справа вліво. Переклады не перевірили родны бесідникы.

## Clean-room і торґовы значкы

Правила беруть ся лем з публічных описів гур; не хоснує ся код, текст, графіка ани дакы дані комерційных продуктів. Назвы торґовых значок ніґда не хоснують ся в ідентіфікаторах, назвах ани в обсягу.

## Ліцензія

`Apache-2.0`; повны тексты в [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Автор

Автор: Alexio (Alexandru-Ionuț Chiuță), часть серії trade-free проґрам «Fără Frontiere» («без граніць»). Контакт: alexio@trom.tf. Сторінка проєкту: <https://polytabletop.chiuta.ro>.

Повна документація (по анґліцькы і румунькы): [README.md](README.md), [docs/](docs/).
