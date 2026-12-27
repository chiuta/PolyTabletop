[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · **Türkçe** · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Sürüm: 1.0.0 · Son güncelleme: 2026-11-28

## Nedir

PolyTabletop, Rust ile yazılmış clean-room bir masa oyunları koleksiyonudur: bilgisayara karşı terminalde veya grafik pencerede oynanabilen 1200 oyun; ayrıca tek klavyede sırayla oynama ve iki kişilik ağ oyunu.

## Kullanım

- Derleme: `cargo build --release`. Oyun listesi: `polytabletop list`. Oynama: `polytabletop play chess`.
- Dil: `--lang xx` veya `POLYTABLETOP_LANG` değişkeni (kodlar: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); `polytabletop langs` bunları listeler.
- Grafik arayüz: `cargo run --release -p polytabletop-gui`; dil ayarlardan seçilir.
- Yeni sürüm mü? `polytabletop check-update`, daha yeni bir sürüm olup olmadığını `api.github.com` adresine sorar (GitHub IP adresinizi görür). Yalnızca siz istediğinizde; hiçbir şey indirilmez.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang tr play go --you two
```

## Oyunlar

Şu anda 1200 oyun oynanabilir, hem terminalde hem grafik arayüzde, şu kategorilerde:

| Kategori | Oyunlar |
|---|---|
| Soyut | 100 |
| Klasik | 100 |
| Aile | 100 |
| Strateji | 100 |
| Parti | 100 |
| Kooperatif | 100 |
| Kartlar | 100 |
| Rol yapma (RPG) | 100 |
| Minyatürler | 100 |
| Koleksiyon kartları (TCG) | 100 |
| Çocuk | 100 |
| Zarlar | 100 |
| **Toplam** | **1200** |

## Diller

PolyTabletop 27 dil konuşur (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Komut satırı, grafik arayüz ve web sitesi 27 dilin hepsine çevrilmiştir; oyunların adları ve kuralları çevirisi olan yerde çevrilmiş, olmayan yerde İngilizce gösterilir. Yidiş sağdan sola yazılır. Çeviriler anadili konuşanlar tarafından gözden geçirilmemiştir.

## Clean-room ve ticari markalar

Kurallar yalnızca oyunların kamuya açık tanımlarından gelir; ticari ürünlere ait kod, metin, grafik veya veri kullanılmaz. Marka adları kimliklerde, başlıklarda veya içerikte asla kullanılmaz.

## Lisans

`Apache-2.0`; tam metinler [LICENSE](LICENSE) dosyalarında. Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Katkıda bulunanlar

Yazar: Alexio (Alexandru-Ionuț Chiuță), trade-free uygulamalar serisi «Fără Frontiere» («sınırsız») içindedir. İletişim: alexio@trom.tf. Tanıtım sayfası: <https://polytabletop.chiuta.ro>.

Tam belgeler (İngilizce ve Rumence): [README.md](README.md), [docs/](docs/).
