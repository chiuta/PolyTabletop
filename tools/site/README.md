# Site de prezentare (docs/)

Ordinea de generare:

1. `capture.py` (alt agent): capturi și clipuri în `docs/media/<id>/` (+ `manifest.json`, `gui_manifest.json`).
1b. `python3 -I tools/data/build_cat100.py` (idempotent) îmbină cercetarea din `tools/data/cat100/*.json` (+ `extra.json`, înlocuitori pentru locurile eliberate de dublurile dintre categorii) în `tools/data/data_cat100.py`; apoi `python3 -I tools/gen_catalog.py` + `cargo fmt -p polytabletop-games` regenerează `catalog.rs` (12 categorii × 100 de intrări). URL-urile `sources` din date rămân doar în fișierele de date, nu apar pe site.
2. `python3 -I tools/site/build_continent_sheets.py [fișier.xlsx]` (opțional) scrie în tabel foile Africa, Asia, America de Nord, America de Sud, Oceania din `tools/data/data_cont.py`, apoi `python3 -I tools/site/build_category_sheets.py [fișier.xlsx]` (foile „Top <categorie>” din catalog + foaia Note), apoi `python3 -I tools/site/extract_rankings.py [fișier.xlsx]` — doar când se schimbă tabelul de topuri (9 topuri a câte 100 pe regiuni + 12 topuri pe categorii, câte unul pe categorie, de exact 100 de intrări distincte, în ordinea din `data_cat100.py`; cere `openpyxl`); scrie `data/rankings.json` și mapează fiecare intrare la catalogul PolyTabletop (status: `play`, `var`, `kit`, `brand`, `plan`, + id-ul jocului).
3. `python3 -I tools/site/gen_games.py` — `docs/index.html` din `template.html` (+ `rank.js`, `data/rankings.json`, `data/origins.json`, `ui_i18n.py`).
4. `python3 -I tools/site/gen_pages.py` — `docs/jocuri/<id>.html` (câte una pe joc jucabil, 240), `docs/jocuri/index.html`, `sitemap.xml`, `robots.txt`, `sw.js`, din `page_template.html`. Secțiunea media a fiecărei pagini apare doar dacă fișierele există la rulare (`gui_shot1-3.png`, `gui_clip.mp4`, `gui_poster.png`, `shot1-3.png`, `clip.mp4`, `poster.png`): regenerați după ce apar capturile. `--docs DIR` folosește alt director (teste).

`python3 -I tools/site/gen_site.py` rulează pașii 3 și 4. Verificări: `python3 -I tools/site/check_site.py` și `node tools/site/test_i18n.js`.

Traducerile de interfață sunt în `ui_i18n.py` (8 limbi), iar originile și observațiile din clasamente în `data/origins.json`; nu au fost revizuite de vorbitori nativi.

## Tutoriale „Explained simply” (ELI5 / ELI10)

- Date: `tools/data/tutorial/part_*.tsv` (id, level, step, snap, ro, en) și, opțional, `tr_<lang>.tsv` (id, level, step, text); încărcate de `tutorial_data.py` (fallback pe engleză).
- Imagini: `cargo run -p polytabletop-scene --example tutorial_snaps` (din rădăcină; env cargo ca în CI) scrie `docs/jocuri/img/<id>/s0..s3.svg` (≤ 45 KB fiecare, determinist).
- Pagini: `python3 -I tools/site/gen_pages.py` (secțiunea `#tu`, `docs/jocuri/tut/<id>.json` pentru limbile non-en, imagini în sitemap).
- Player: `python3 -I tools/site/gen_tutorial_json.py` → `docs/play/tutorials.json` + `docs/play/tut_<lang>.json`.
- Verificare: `python3 -I tools/site/check_site.py` (limita paginii: 84 000 B).

## Vederea 3D din /play

- `docs/play/scene3d.js`: backend canvas 2D pentru cadrele `Match::scene3d_json` (poligoane, elipse rotite, text cu skew/rotație, umbre estompate prin `shadowBlur`), plus `createStage3` (drag = orbită liberă, inclusiv de sub masă; rotiță / ciupire = zoom; click dreapta, Shift+drag sau două degete = pan; dublu-click = revenire animată; fără drag = `scene3d_click`; săgeți, `+`/`-`, `0`, `T` de sus, `B` de jos; inerție la eliberare; `requestAnimationFrame` doar cât durează animația, hover-ul sau drag-ul).
- Comutatorul 2D/3D și butoanele de resetare / vedere de sus sunt în `docs/play/index.html` (alegerea rămâne în `localStorage`, cheia `ptt_3d`; textele sunt în cele 8 limbi, obiectul `Y`).
- Test headless (context canvas fals): `node tools/site/test_scene3d.mjs` (rulat în CI, jobul `web`).

## Teste adversariale și CSP

- `python3 -I tools/site/gen_csp.py` (rulat ultimul de `gen_site.py`): pune în fiecare `docs/**/*.html` un `<meta http-equiv="Content-Security-Policy">` cu hash-urile sha256 ale scripturilor inline (fără `unsafe-inline` pentru scripturi, fără eval; `wasm-unsafe-eval` doar în `/play/`). Orice modificare a unui script inline cere regenerarea.
- `docs/sw.js` e generat integral de `gen_pages.py`; numele cache-ului conține un hash al paginilor-cheie, deci fiecare deploy invalidează cache-ul vechi.
- Titlurile jocurilor în celelalte 26 de limbi nu sunt în `index.html`: `docs/i18n/titles_<cod>.json` (la schimbarea limbii) și `titles_all.json` (la prima căutare), scrise de `gen_games.py`.
- `python3 -I tools/site/test_site_adv.py`: crawl de linkuri/ancore, hreflang reciproc (27 + x-default), sitemap fără 404 și complet, JSON valid, tutoriale (1200 jocuri × 27 limbi, pași consecutivi, imagini existente), lang/dir (rtl pentru yi), alt, id-uri unice, CSP, title/description.
- `node tools/site/test_browser.mjs` (Chrome headless + puppeteer-core; sare dacă lipsesc): payload-uri XSS în `?lang=`, `?g=`, hash, localStorage, titluri/categorii/mutări ostile prin wasm fals, localStorage blocat sau cu valori invalide, wasm lipsă, căutare în alte limbi, service worker offline.
