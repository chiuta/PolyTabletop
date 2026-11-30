# Redesign A / B / C: comparison and recommendation (round 2)

Live sites: `/redesign/A/` (Dock), `/redesign/B/` (Palette), `/redesign/C/` (Table, 3D room). Generators in `tools/site/gen_redesign_{A,B,C}.py` are the source of truth.

## How it was tested (and its limits)
The Chrome tool could not change the real viewport (`resize_window` leaves `innerWidth` at 1680), so phone size was tested with a 390x844 same-origin iframe, which applies the real CSS media queries and touch layout rules. Tablet (820) and desktop (1440) were not re-measured at pixel level this round; layout code for them was read (A: rail at 700px, sidebar plus inspector at 1100px). Orientation and real touch gestures were not exercised. Sweep: 20 games per design (hex, go, backgammon, ludo, zaruri5, barbut, poker, blackjack, briscola, belote, tcg, miniaturi, mahjong, battleship, mastermind, bridge, tarot, umbra, spionii, cripta) plus chess, at 390px: horizontal overflow, interactive targets under 40px, unnamed controls, h1 count, canvas presence, console-visible error text. Language sweep (lobby and chess) in yi (the only RTL language shipped), hy, ru, el, tt. There is no Arabic, Hebrew, Japanese, Chinese or Korean in the 27 shipped languages; those could not be tested.

Screenshots (left to right A, B, C, phone width, all showing Tatar for A and C and Romanian for B, which keeps its own saved language):
- `shots/phone-lobby-ACB.jpg` lobby
- `shots/phone-backgammon-ABC.jpg` backgammon game page (dice game, 3D board)

## Results
| Check (390px, 20 games) | A Dock | B Palette | C Table |
|---|---|---|---|
| Horizontal page overflow | none | none | none |
| Targets under 40px | none | none | none |
| Unnamed controls | none | none | 1 (room canvas, fixed) |
| Back button (lobby to game to back) | ok | ok | ok |
| Deep link to `/g/<id>.html` | ok | ok | ok |
| yi RTL: dir, no overflow | ok | ok | ok |
| Tab arrow keys follow RTL | ok | ok | was wrong (fixed) |
| 2D/3D toggle on game page | yes ("Top view", "2D view", "Reset view") | yes | yes (2D tab and 3D board) |
| Phone game layout | full-bleed board, floating toolbar, dock | full-bleed board, bottom toolbar | board plus tall rules/moves panel, board is smaller |
| Offline | runtime-cached after a visit (site service worker is network-first) | same | same |

Notes seen:
- B's game drawer tabs row scrolls horizontally (735px wide in a 376px box) with no visible scroll hint; touch users may not discover "Mod / Nivel AI".
- A loaded one game (battleship) slowly while other iframes were loading; not reproduced alone, treated as a harness artifact.
- B keeps a separate saved language from A and C, so switching designs can change language.
- The service worker precache list has no `/redesign/` entries. Unvisited redesign pages offline fall back to the main site's home page, not to the redesign.

## Recommendation: make A the main site
1. A is the only design with a complete, responsive app shell: bottom dock on phone, rail on tablet, sidebar plus inspector on desktop, with the same game list and the game controls in one place. It had no layout or target defects in the sweep and its keyboard handling already respects RTL.
2. The board stays the hero on a phone (full-bleed stage plus a small toolbar), which matters most for 1200 games of very different kinds.
3. Take from B: the search-first command palette (Ctrl-K pill) and the swipe-feed discovery for the home page on phones; add a scroll hint to its tab strip if reused.
4. Take from C: the 3D "room" as an optional lobby mode (a toggle, not the default), because its canvas-only lobby is heavy and depends on gestures; keep its category fan and shelf metaphor as the discovery view.
5. Before switching: share one saved-language key across designs, and add the redesign lobby and game shell to the service worker precache.

## Fixed this round (generators, then regenerated)
- C: arrow-key tab navigation ignored RTL (ArrowLeft went to the previous tab in Yiddish). Now matches A and B.
- C: the lobby canvas (`role=application`) had no accessible name; it now gets the translated "room" label.
- Tests: `tools/site/test_redesign_C.mjs` gained an RTL tab-key test and a canvas-name test.

## Still open
Real-device checks (orientation, touch gestures, tablet/desktop pixel audit), RTL/CJK beyond Yiddish, the items under "Before switching", and a pre-existing failing test in `test_redesign_C.mjs` ("sah -> Șah", with the stub engine in a sparse checkout).
