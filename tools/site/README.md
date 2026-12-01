# Site de prezentare (docs/)

Ordinea de generare:

1. `capture.py` / `capture_gui.py`: capturi (WebP lossless, `shot1-3.webp`, `gui_shot1-3.webp`; posterul clipului este `shot2.webp`/`gui_shot2.webp`, fără fișier separat) și clipuri H.264 (`clip.mp4` 800x450, `gui_clip.mp4` 800x500, 12 fps, CRF 34, `+faststart`, fără audio) în `docs/media/<id>/` (+ `manifest.json`, `gui_manifest.json`). Doar `chess/gui_shot1.png` și `go/gui_shot1.png` rămân PNG (capturi din manifestul PWA). `optimize_media.py` aduce în același format un arbore mai vechi (idempotent, reluabil, în loc: `--only id,id`, `--start N --limit M`); `test_media_budget.py` verifică bugetul (total, 600 KB/imagine, 1,5 MB/clip, formate, `<video>` cu poster/muted/loop/preload=none).
1b. `python3 -I tools/data/build_cat100.py` (idempotent) îmbină cercetarea din `tools/data/cat100/*.json` (+ `extra.json`, înlocuitori pentru locurile eliberate de dublurile dintre categorii) în `tools/data/data_cat100.py`; apoi `python3 -I tools/gen_catalog.py` + `cargo fmt -p polytabletop-games` regenerează `catalog.rs` (12 categorii × 100 de intrări). URL-urile `sources` din date rămân doar în fișierele de date, nu apar pe site.
2. `python3 -I tools/site/build_continent_sheets.py [fișier.xlsx]` (opțional) scrie în tabel foile Africa, Asia, America de Nord, America de Sud, Oceania din `tools/data/data_cont.py`, apoi `python3 -I tools/site/build_category_sheets.py [fișier.xlsx]` (foile „Top <categorie>” din catalog + foaia Note), apoi `python3 -I tools/site/extract_rankings.py [fișier.xlsx]` — doar când se schimbă tabelul de topuri (9 topuri a câte 100 pe regiuni + 12 topuri pe categorii, câte unul pe categorie, de exact 100 de intrări distincte, în ordinea din `data_cat100.py`; cere `openpyxl`); scrie `data/rankings.json` și mapează fiecare intrare la catalogul PolyTabletop (status: `play`, `var`, `kit`, `brand`, `plan`, + id-ul jocului).
3. `python3 -I tools/site/gen_games.py` — `docs/index.html` din `template.html` (+ `rank.js`, `data/rankings.json`, `data/origins.json`, `ui_i18n.py`).
4. `python3 -I tools/site/gen_pages.py` — `docs/jocuri/<id>.html` (câte una pe joc jucabil, 240), `docs/jocuri/index.html`, `sitemap.xml`, `robots.txt`, `sw.js`, din `page_template.html`. Secțiunea media a fiecărei pagini apare doar dacă fișierele există la rulare (`gui_shot1-3.png`, `gui_clip.mp4`, `gui_poster.png`, `shot1-3.png`, `clip.mp4`, `poster.png`): regenerați după ce apar capturile. `--docs DIR` folosește alt director (teste).

`python3 -I tools/site/gen_site.py` rulează gen_games, gen_pages, gen_landing, gen_extras și gen_csp (în această ordine). **Generarea este deterministă** (fără ceas, seturi sortate): două rulări consecutive dau `docs/` identic octet cu octet (`git diff --stat` gol la a doua rulare); orice dată „de calendar” vine din `site_common.py` (`LASTMOD`, `SECURITY_EXPIRES` — de reînnoit la fiecare versiune).

Structura paginilor mici (ținta: `docs/index.html` și `docs/jocuri/index.html` sub 150 KB):

- `docs/index.html` conține doar engleza (T/TX); cele 7 limbi „vechi” sunt la cerere în `docs/i18n/<cod>.js` (ca cele 19 noi); jocurile (`docs/data/games.json`) se încarcă la pornire, topurile (`docs/data/rank.json`, ~150 KB) doar când secțiunea Clasamente e aproape de ecran sau e folosită (`#rankings-<lista>`, taburi, căutare).
- `docs/jocuri/index.html`: 14 secțiuni pe categorii randate static (primele 8 jocuri + link la `jocuri/cat/<categorie>.html`); lista completă (`docs/jocuri/list/<lang>.json`, ~55–80 KB) și titlurile în toate limbile (`i18n/titles_all.json`) se încarcă doar la căutare/filtrare; `?q=` precompletează căutarea (ținta `SearchAction` din JSON-LD). `docs/jocuri/cat/<categorie>.html`: pagina statică (crawlabilă, fără JS) cu toate jocurile categoriei.
- `sitemap.xml` este un **index** → `sitemap-pages.xml` + `sitemap-games-<n>.xml` (câte 400 de jocuri; fiecare < 5 MB și < 10000 de URL-uri); hreflang reciproc (27 + x-default) în fiecare `<url>`; `robots.txt` trimite la index.

Alte fișiere generate: `gen_extras.py` → `docs/404.html` (27 de limbi, limba din `navigator.languages`, căi absolute, noindex, căutare spre `/jocuri/?q=`; texte în `data/i18n_404.tsv`), `docs/.well-known/security.txt` (RFC 9116), `docs/humans.txt`, `docs/manifest.webmanifest` (lang, id, categorii, shortcuts, screenshots). `gen_og.py` (separat, cere Pillow + fontul Inter; PNG-urile sunt versionate, ieșire deterministă) → `docs/og.png` + `docs/og/<categorie>.png` (1200×630). Meta Open Graph/Twitter (`og:locale` + `og:locale:alternate` pe paginile de aterizare) și JSON-LD (WebSite + SearchAction, Organization, SoftwareApplication) vin din `site_common.py`.

Texte `alt`/`aria-label`: fiecare `<img>` și `<video>` are în HTML-ul static un text în engleză cu titlul jocului („GUI screenshot 1 of 3: Chess”), iar JS-ul îl localizează în cele 27 de limbi (chei existente `pg_gui_shot_alt`, `pg_shot_alt`, `pg_gui_clip`, `pg_clip`, `tu_alt`); `check_site.py` și `test_site_adv.py` eșuează la orice `<img>` fără alt sau `<video>` fără `aria-label`. Verificări: `python3 -I tools/site/check_site.py` și `node tools/site/test_i18n.js`.

Traducerile de interfață sunt în `ui_i18n.py` (8 limbi), iar originile și observațiile din clasamente în `data/origins.json`; nu au fost revizuite de vorbitori nativi.

## Tutoriale „Explained simply” (ELI5 / ELI10)

- Date: `tools/data/tutorial/part_*.tsv` (id, level, step, snap, ro, en) și, opțional, `tr_<lang>.tsv` (id, level, step, text); încărcate de `tutorial_data.py` (fallback pe engleză).
- Imagini: `cargo run -p polytabletop-scene --example tutorial_snaps` (din rădăcină; env cargo ca în CI) scrie `docs/jocuri/img/<id>/s0..s3.svg` (≤ 45 KB fiecare, determinist).
- Pagini: `python3 -I tools/site/gen_pages.py` (secțiunea `#tu`, `docs/jocuri/tut/<id>.json` pentru limbile non-en, imagini în sitemap).
- Player: `python3 -I tools/site/gen_tutorial_json.py` → `docs/play/tutorials.json` + `docs/play/tut_<lang>.json`.
- Verificare: `python3 -I tools/site/check_site.py` (limita paginii: 84 000 B).

## Vederea 3D din /play

- Sursele `scene.js`, `scene_fx.js`, `scene3d.js` sunt în `tools/site/play/` și se copiază în `docs/play/` de `gen_embed.py` (nu se editează în `docs/`). Vederea 2D (`scene.js`) desenează scena „plată” (`scene.flat`, vezi `polytabletop-scene/src/flat.rs`), 3D (`scene3d.js`) modele cu perspectivă; `createStage3` încadrează automat camera (`Match.cam3_home` / `cam3_fit`) la start de joc și la redimensionare până când utilizatorul mișcă vederea; test: `node tools/site/test_scene_flat.mjs`.

- `docs/play/scene3d.js`: backend canvas 2D pentru cadrele `Match::scene3d_json` (poligoane, elipse rotite, text cu skew/rotație, umbre estompate prin `shadowBlur`), plus `createStage3` (drag = orbită liberă, inclusiv de sub masă; rotiță / ciupire = zoom; click dreapta, Shift+drag sau două degete = pan; dublu-click = revenire animată; fără drag = `scene3d_click`; săgeți, `+`/`-`, `0`, `T` de sus, `B` de jos; inerție la eliberare; `requestAnimationFrame` doar cât durează animația, hover-ul sau drag-ul).
- Comutatorul 2D/3D și butoanele de resetare / vedere de sus sunt în `tools/site/play/play_index.html` (sursa; `docs/play/index.html` se generează din ea de gen_pages.py) (alegerea rămâne în `localStorage`, cheia `ptt_3d`; textele sunt în cele 8 limbi, obiectul `Y`).
- Test headless (context canvas fals): `node tools/site/test_scene3d.mjs` (rulat în CI, jobul `web`).

## Teste adversariale și CSP

- `python3 -I tools/site/gen_csp.py` (rulat ultimul de `gen_site.py`): pune în fiecare `docs/**/*.html` un `<meta http-equiv="Content-Security-Policy">` cu hash-urile sha256 ale scripturilor inline (fără `unsafe-inline` pentru scripturi, fără eval; `wasm-unsafe-eval` doar în `/play/`). Orice modificare a unui script inline cere regenerarea.
- `docs/sw.js` e generat integral de `gen_pages.py`; numele cache-ului conține un hash al paginilor-cheie, deci fiecare deploy invalidează cache-ul vechi.
- Titlurile jocurilor în celelalte 26 de limbi nu sunt în `index.html`: `docs/i18n/titles_<cod>.json` (la schimbarea limbii) și `titles_all.json` (la prima căutare), scrise de `gen_games.py`.
- `python3 -I tools/site/test_site_adv.py`: crawl de linkuri/ancore, hreflang reciproc (27 + x-default), sitemap fără 404 și complet, JSON valid, tutoriale (1200 jocuri × 27 limbi, pași consecutivi, imagini existente), lang/dir (rtl pentru yi), alt, id-uri unice, CSP, title/description.
- `node tools/site/test_browser.mjs` (Chrome headless + puppeteer-core; sare dacă lipsesc): payload-uri XSS în `?lang=`, `?g=`, hash, localStorage, titluri/categorii/mutări ostile prin wasm fals, localStorage blocat sau cu valori invalide, wasm lipsă, căutare în alte limbi, service worker offline.

## Motorul wasm: disponibilitate (docs/play/pkg)
- Motorul se construiește doar în `.github/workflows/pages.yml` (`tools/wasm/build.sh`, în `target/pkg-build`, mutat în `docs/play/pkg` după testul de fum). Deploy-ul implicit „pages build and deployment” (sursa „Deploy from a branch”) publică la fiecare push `docs/` așa cum e în git, în ~1 minut, și ar fi lăsat site-ul fără motor până la sfârșitul build-ului (~7 minute). De aceea `docs/play/pkg` este și **comis** în repo: jobul `snapshot` din pages.yml îl actualizează (commit de bot, doar `docs/play/pkg`) cel mult o dată la 7 zile sau la cerere (`workflow_dispatch`, `snapshot=true`). Testele folosesc motorul de test (stub) dacă nu e setat `PT_REAL_PKG=1`.
- `node tools/site/smoke_live.mjs [URL] [--wait S] [--sample N]`: testul de fum al site-ului LIVE (glue + wasm + fișiere de limbă, pagină de joc, /play, redesign A/B/C, sitemap-uri, sw.js, eșantion din `docs/`); rulat de jobul `verify` din pages.yml și de `.github/workflows/pages-watchdog.yml` (la 15 minute și după fiecare rulare pages), care redeclanșează pages.yml (max. 4/oră) dacă lipsește ceva.
- Client: `tools/site/engine_retry.js` → `docs/play/engine_retry.js` (generat de gen_pages.py; șirurile `pg_eng_down`, `pg_retry` din ui_i18n.py, 27 de limbi). Pagina de joc, /play și redesign A/B/C încearcă o dată singure; la eșec încarcă modulul: reîncercări cu backoff (cache ocolit), mesaj tradus + buton Reîncearcă, reluare la `online` / revenirea în tab.
