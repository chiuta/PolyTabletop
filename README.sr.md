[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · **Српски** · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Верзија: 1.0.0 · Последње ажурирање: 2026-11-28

## Шта је ово

PolyTabletop је clean-room збирка друштвених игара написана у Rust-у: 1200 игара које се могу играти против рачунара, у терминалу или у графичком прозору, уз игру за једном тастатуром и мрежну игру за двоје.

## Употреба

- Изградња: `cargo build --release`. Списак игара: `polytabletop list`. Игра: `polytabletop play chess`.
- Језик: `--lang xx` или променљива `POLYTABLETOP_LANG` (кодови: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` их исписује.
- Графички интерфејс: `cargo run --release -p polytabletop-gui`; језик се бира у подешавањима.
- Нова верзија? `polytabletop check-update` пита `api.github.com` (GitHub види вашу IP адресу) да ли постоји новија верзија. Само на захтев; ништа се не преузима.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang sr play go --you two
```

## Игре

Сада се може играти 1200 игара, у терминалу и у графичком интерфејсу, у овим категоријама:

| Категорија | Игре |
|---|---|
| Апстрактне | 100 |
| Класичне | 100 |
| Породичне | 100 |
| Стратегија | 100 |
| Друштвене (party) | 100 |
| Кооперативне | 100 |
| Карте | 100 |
| Играње улога (RPG) | 100 |
| Минијатуре | 100 |
| Колекционарске карте (TCG) | 100 |
| Дечје | 100 |
| Коцке | 100 |
| **Укупно** | **1200** |

## Језици

PolyTabletop говори 27 језика (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Командна линија, графички интерфејс и веб-сајт преведени су на свих 27; наслови и правила игара преведени су тамо где превод постоји, а иначе се приказују на енглеском. Јидиш се пише здесна налево. Преводе нису проверили изворни говорници.

## Clean-room и жигови

Правила потичу само из јавних описа игара; не користе се ко̂д, текст, графика ни подаци комерцијалних производа. Називи робних марки никада се не користе у идентификаторима, насловима ни садржају.

## Лиценца

`Apache-2.0`; пуни текстови у [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Заслуге

Аутор: Alexio (Alexandru-Ionuț Chiuță), део серије trade-free апликација «Fără Frontiere» («без граница»). Контакт: alexio@trom.tf. Презентациона страница: <https://polytabletop.chiuta.ro>.

Потпуна документација (на енглеском и румунском): [README.md](README.md), [docs/](docs/).
