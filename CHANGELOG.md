# Changelog

## v1.1.0
- Release and supply chain: all workflow actions pinned to commit SHAs, read-only tokens (write only in the `publish` job), concurrency groups, no script injection from inputs; `cargo-deny` (advisories, crates.io-only sources) and a workflow/Cargo.lock policy check in CI (`tools/release/check_workflows.py`); deterministic archives (`tools/release/pack.py`) and a reproducibility job; `SHA256SUMS` + build provenance attestation; every packaged artifact is extracted fresh and smoke-tested (`tools/release/smoke.sh`); `--version` in all three binaries, taken from the `VERSION` file; application icon, macOS `.app.zip` bundle and Windows icon/version-info resources (no rc.exe: `tools/release/winres.rs`); `pages` workflow no longer loses `/play/pkg` to GitHub's implicit branch deploy.
- Site media: docs/media shrunk from 720 MB to a fraction (screenshots as lossless WebP, clips as smaller H.264, duplicate posters removed); `tools/site/optimize_media.py`, capture scripts and generators produce the new formats by default; size-budget test `tools/site/test_media_budget.py`.
- 3D interfaces for all 1200 games (egui and browser canvas): free orbit at any angle, zoom, pan, top view, reset (like Monstrarium).
- 27 languages everywhere: UI, game titles and rules, ELI5/ELI10 tutorials (the 19 added: Albanian, Armenian, Bulgarian, Croatian, Czech, Esperanto, Greek, Latin, Macedonian, Polish, Romani, Rusyn, Russian, Serbian, Slovak, Tatar, Turkish, Ukrainian, Yiddish).
- Adversarial hardening: network server (handshake deadlines, connection caps, chat rate limit, panic isolation), CLI/RPG overflow and allocation bugs, hostile save/config files, `play` exact-text move matching, site CSP/XSS/service-worker fixes, index.html 1.6 MB -> 0.4 MB.
- Release builds: fat LTO, stripped binaries, Linux built against glibc 2.31 (works on Ubuntu 20.04+ / Debian 11+), static musl CLI, Windows GUI without console window.
- 3D camera: a single huge drag jump can no longer throw the camera under the table (per-event orbit clamp, the table is a stop for orbit, inertia and arrow keys; same rules in `Camera::orbit` for the GUI and in `docs/play/scene3d.js`). Non-finite camera/pointer/wheel values are ignored; the default view now auto-fits the table to the viewport (`dist = 1` is computed from the real perspective projection).
- Adversarial tests: hostile camera/viewport/click numbers on all games (`polytabletop-scene/tests/hostile3d.rs`, `polytabletop-web/tests/hostile_cam.rs`), hostile pointer sequences in `tools/site/test_scene3d.mjs`.
- i18n: French and Italian rules of 27 games were still English copies and are now translated; Latin look-alike letters inside Cyrillic words (Macedonian, Rusyn, Serbian, Ukrainian, Tatar) fixed; Tatar titles of three Vietnamese games transliterated; the site now ships `rules_hy/tr/tt.json`. New audits: `polytabletop-core/tests/i18n_audit.rs`, `polytabletop-games/tests/i18n_audit.rs`, `tools/site/test_glyphs.js`, GUI Yiddish bidi fuzz.

## v1.0.0
- 1200 playable games: every catalog entry now maps to its own distinct playable game (own variants, original titles, public mechanics only), in the terminal and in the GUI.
- Play in the browser: new `polytabletop-web` crate (WebAssembly) and the `/play/` page on the site, with 8 interface languages, AI levels, human-vs-AI and two humans on one screen; built by CI.
- AI honesty audit across ~150 hidden-information engines: the AI no longer reads hidden cards or dice; hot-seat safe viewers.
- Site: 1200 game pages with terminal and GUI media, rankings 100% playable, play-in-browser links.
- Known limits: terminal outcome of a few games (mima, karuta, burako, litere, loteria) still depends on hidden information; translations of rules for fr/it/es/pt/de/hu are family templates.

## v0.9.2
- 240 playable games (was 171): 69 new. Împletitura, Cursa probelor and Itinerar; 16 role-playing adventures on the new `aventura` engine (Turnul Zorilor, Arhiva Abisală, Ruinele Cartografilor, Noapte de Catifea, Pădurea de Sticlă, Neon și Rune, Târgul Ciumat, Insula celor Două Luni, Hoții din Ceață, Crucea de Cenușă, Strada de Oțel, Ținutul Furtunilor, Epava din Inelul Șapte, Fiordul Gheții Negre, Mlaștina Strigoilor, Satul Lanternelor); 15 African and Middle-Eastern games (Oware, Bao, Seega, Yote, Hus, Tâb, Senet, Whot!, Chkobba, Ronda, Sholo Guti, Aadu Puli, Mangala, Dama, Okey); 12 Asian and Iranian games (Riichi Mahjong, Sic Bo, Ashta Chamma, Daifugo, Tiến lên, Big Two, Tongits, Pasur, Hokm, Pishti, Court Piece, Call Break); 12 North American games (Pinochle, Gin Rummy, Crazy Eights, Pitch, Bid Whist, All Fours, Conquián, Chicken Foot, Bunco, Farkle, Liar's Dice, Crokinole); 11 Latin American and Oceanian games (Chinchón, Burako, Escoba, Cuarenta, Generala, Parqués, Five Hundred, Pontoon, Two-up, Ancora, Mu Torere). Titles and short rules of all 69 are translated into the 8 languages; rules pages in `docs/reguli/` (the 16 adventures are still pending).
- Catalog: 1200 entries, the new games marked as implemented (239 implemented, 214 traditional planned, 475 own variants planned, 272 generic toolkit: 84 RPG systems, 93 miniatures, 95 collectible cards); `docs/CATALOG.md` and `docs/JOCURI.md` (240 games) regenerated; shell completions regenerated for 240 ids.
- GUI: embedded fonts (Cormorant Garamond, Lora, JetBrains Mono, DejaVu Sans fallback), the "Fără Frontiere" light/dark theme, persistent language setting, and playing cards, dice and dominoes drawn as vectors (French, Italian, Spanish and tarot decks).
- Site: the number of games is derived from the data (no hardcoded count); 240 game pages, each under 60 KB, also for games without screenshots or clip yet (the media section appears only when the files exist); the lightbox for screenshots (keyboard, swipe, full screen) with its test; the page markup is minified to stay under 60 KB.
- Site: twelve world rankings by category (Abstract, Classic, Family, Strategy, Party, Cooperative, Cards, Role-playing, Miniatures, Collectible cards, Children, Dice) in a second tab group "By category", each of exactly 100 distinct games, with a summary "X of 100 playable" that updates from the catalog status; game pages show the place in the category list; 8 languages.
- Site: nine top-100 lists instead of four (added Africa, Asia, North America, South America, Oceania; Antarctica has no list, noted in 8 languages). Regional rankings are editorial estimates.
- Catalog: 50 new traditional regional games with public rules (Oware, Bao, Seega, Yote, Hus, Tâb, Senet, Whot!, Chkobba, Ronda, Sholo Guti, Okey, Mangala, Riichi Mahjong, Daifugo, Pasur, Hokm, Pinochle, Gin Rummy, Conquián, Crokinole, Burako, Escoba, Cuarenta, Generala, Parqués, Two-up, Mu Torere and others), all now playable.
- Catalog: 12 categories of exactly 100 distinct entries each (Abstract, Classic, Family, Strategy, Party, Cooperative, Cards, Role-playing, Miniatures, Collectible cards, Children, Dice): 1200 entries in total; 959 new entries from the researched lists in `tools/data/cat100/` (merged by `tools/data/build_cat100.py` into `tools/data/data_cat100.py`). Duplicates were unified: Battleship/Bătălia navală, Guess Who?/Cine e?, Ludo/Mensch ärgere dich nicht/Nu te supăra, frate, Moara/Țintar, Santase/Șase-zeci și șase, Remi/Rummy (13 cărți), the three Werewolf entries; the old names keep resolving in the regional rankings. Dice games moved to the new Dice category (Yahtzee, Generala, Sic Bo, Bunco, Farkle, Liar's Dice, Barbut, Crown and Anchor).
- Docs: `docs/reguli/INDEX.md` (games 1–120) and `INDEX2.md` (121–240) generated by `tools/gen_reguli_index.py`; READMEs in 8 languages, man page and architecture notes updated to 240 games.

## v0.9.1
- Help/`rules` texts aligned with the code (no gameplay changes): pachisi (cowrie table: none open = 25, 1 = 10, 5 = 5; graces 6/10/25), roata (real branch labels `avansez facultate|ucenicie|afacere|salariu`), reverdire (forced move `generatie`), fanorona (every prefix of a capture chain is a separate move; the chosen move ends the turn), tcg_cerneala (`pesca` is a forced move every turn; P1 draws no card on the first turn), tinuturi (24 tiles drawn from the set of 48), portret (`verdict corect` / `verdict gresit` given by the opponent). Titles/rules in all 8 languages and `docs/reguli/*.md` updated.
- magistrale: module header now says 42 routes (38 + 4 extra), like the code and tests.
- schita: fixed the unsubstituted placeholder in the hints for `patru_picioare` / `doua_picioare`; new test rejects `_`, `{`, `}` in any hint text.
- New tests: pachisi rules vs cowry table, roata rules vs real move labels, reverdire/fanorona/tcg_cerneala/tinuturi/portret rules vs moves.

## v0.9
- 171 playable games (201 catalog entries).
- Interface in 8 languages (en ro fr it es pt de hu) for the CLI and the GUI: `--lang`, `POLYTABLETOP_LANG`; READMEs and install guides in all 8.
- AI levels `--level easy|normal|hard|expert` (`POLYTABLETOP_LEVEL`).
- `polytabletop arena`, `bench`, `ladder` (AI against AI); `host` / `join` for two-player network play; `--record`, `replay`, `export` (pgn for chess, text, json) and `import-pgn`.
- `install.sh` (installs the `ptt` alias), man page, shell completions, Dockerfile; CI and release workflows on Ubuntu 26.04.
- Titles and rules of all 171 games translated into the 8 languages (text inside the games is still Romanian).

## v0.8
- 10 new games: Coloane, Bile, Patru, Cupe, Poliedre, Inimi, Pica, Prinde, Whist (plus shared trick-taking helpers).
- `--seed N` makes deals and dice reproducible (CLI and GUI).
- GUI: 16 new graphical boards; 36 games with a board in total.
- AI: Tigri si capre re-evaluated; strength test `w6_strength` (ignored by default).
- Not implemented: Risca (no verifiable public rules).

## v0.7
- Correct hot-seat mode for 46 games.
- Better gomoku AI; fixes for expeditii; macao ~82%, hruba ~23%.
- 21 new games (Hex, Amazoane, Linii, Nim, Coridor, Drum, Konane, Fanorona, Tigri, Surakarta, Hasami, ... Cassino, Poker de zaruri).
- GUI: boards for Shogi, Table, Ludo/Pachisi, last-move highlight, undo.
- polytabletop-rpg: battle simulator, character generator, generators, balancing, hex map, Markdown export.
- Documentation in `docs/`; general QA tests (`z4_qa`).
- Fixed: chess (repetition with en passant, insufficient material), sideral (shield deadlock).

## v0.6
- New search engine (iterative deepening, transposition table, quiescence); time budget via `POLYTABLETOP_AI_MS`.
- Hot-seat mode (`--you both`) no longer shows Player 1's hand in safe-marked games; warning for the others.
- New games: Rezervatia, Hotar, Codru, Sideral, Ceasornic, Coroana.
- Not implemented: Twister, Campionii Distractiei, Turistico.

## v0.1 - v0.5
- Typed `Game` trait, `GameObj`, alpha-beta and MCTS (UCT) AI; command-line front-end (`list`, `catalog`, `play`).
- First waves of abstract, dice, card and classic games; clean-room policy; generated catalog of 176 entries.
- First egui GUI (`polytabletop-gui`) with graphical boards for chess, draughts, reversi, connect four, gomoku, go, morris, xiangqi.
- `polytabletop-rpg` toolkit (dice, sheets, ability checks, dungeon, journal).
