# PolyTabletop share links (format v1)

One link format for the web player (`/play/` and the game pages) and the native app (`polytabletop-gui`). A link made by one opens in
the other and restores the **exact position**: same deal, same moves, same side. This file is the specification; the code is
`polytabletop-core/src/link.rs` (Rust, used by the native app) and `tools/site/ptx/ptl.js` (JavaScript, used by the site), and the
golden vectors in `tools/share/vectors.json` are read by the tests of both.

Nothing is sent anywhere: a link is only text. Opening it needs no server (the fragment never reaches the server).

## 1. Forms

Canonical (primary) form: **fragment**, so that no request carries the position:

```
https://polytabletop.chiuta.ro/play/#play&v=1&g=nim&s=5&h=1&mv=d6~c4~b3~a1~c1~b1~a2&c=ee94c414488e7be4
https://polytabletop.chiuta.ro/jocuri/nim.html#play&v=1&g=nim&s=5&h=1&mv=d6~c4~b3~a1~c1~b1~a2&c=ee94c414488e7be4
```

* The native app makes the `/play/` form; the web Share dialog makes the page you are on (game page or `/play/`), with the page's own query
  (`?lang=xx`, `?g=<id>` on `/play/`) in front of the fragment.
* The first fragment word (`play`) is the tab of the game page; `/play/` ignores it.
* **Query form**: the same `key=value` pairs after `?` instead of `#play&` are accepted everywhere (`/play/?v=1&g=nim&s=5&h=1&...`). If a key
  occurs in both, the fragment wins. A key twice in one part is an error. Unknown keys are ignored.
* **Game link** (no position): `https://polytabletop.chiuta.ro/jocuri/<id>.html`.
* A reader accepts the whole URL, only its `#...` / `?...` part, bare `k=v&k=v`, or any text that contains a link (the first
  whitespace-separated word that has `g=` and `s=`), up to 200 000 characters.

## 2. Fields

| key | meaning | rules |
| --- | --- | --- |
| `v` | format version | `1`. Missing = an older link (section 9). A higher number is refused ("made by a newer version"). |
| `g` | game id | the catalogue id = the file name of the game page (`/jocuri/<g>.html`) = the engine id. `[A-Za-z0-9_-]{1,64}`. The identity mapping: there is no other slug. |
| `lang` | language of the sender | optional, `[a-z]{2,3}` (the 27 site languages). `/play/` uses it as the page language when the page has none chosen; the apps otherwise ignore it. Not in the check value. |
| `s` | seed | decimal integer, `0 .. 2^53 - 1` (a JavaScript number is exact up to there; the native app draws seeds in that range). The deal / shuffle / dice are those of the engine created with `Rng::set_global_seed(Some(seed))` (native) = `new Match(id, mode, seed)` (web). |
| `h` | the human side | `1` = plays first, `2` = plays second (the engine plays the other seat), `b` = both (hot-seat). The web player's mode 0 / 1 / 2. |
| `l` | AI level | optional, `0..9`, default `1` (omitted when 1). Only the web player has a level; it does not change the replay (the moves of the AI are in `mv`). Not in the check value. |
| `mv` | moves | all moves of both sides from the start, in order, each exactly as the engine returned it from `play` (its canonical text). Section 4. Omitted for the empty list. |
| `mz` | moves, compressed | alternative to `mv` (never both): section 6. |
| `c` | check value | 16 hex digits, required in v1. Section 5. |

Parameter order when writing: `v, g, lang, s, h, l, mv|mz, c`.

## 3. The position is replayed, not stored

A link holds no board: the reader creates game `g` from seed `s`, then plays the moves in order. Every move must be accepted by the engine and the
texts the engine returns must be the texts of the link; any rejected move makes the link unusable (section 8). This is why a position can only be
shared for games whose creation from a seed is deterministic: both apps compare a second instance created from the same seed with the first and hand out
only the game link otherwise (`share_nonrep` / the Share dialog without the "exact position" box).

## 4. Moves encoding

Each move is UTF-8 text, 1 to 256 bytes, without control characters (so no newline). It is percent-encoded **strictly**: every byte that is not
`A-Z a-z 0-9 - _ .` becomes `%XX` (upper-case hex). In particular `~ & = ? # , + %`, space and every non-ASCII character are escaped
(JavaScript: `encodeURIComponent` plus `! ' ( ) * ~`). Moves are joined with `~`. A reader decodes `%XX` and reads a bare `+` as a space; an invalid escape or
invalid UTF-8 refuses the link. At most 5000 moves.

## 5. Check value

`c` = FNV-1a 64-bit (offset `cbf29ce484222325`, prime `100000001b3`) over the UTF-8 bytes of

```
"PTL1\n" + g + "\n" + s + "\n" + h + "\n" + move_1 + "\n" + move_2 + ...        (moves decoded, joined by "\n"; none when there are no moves)
```

written as 16 lower-case hex digits (readers accept upper case). Example: `g=nim, s=5, h=1, mv=d6 c4 b3 a1 c1 b1 a2` gives `ee94c414488e7be4`.
It covers game, seed, side and moves; **not** `lang`, `l` or the rest of the URL. It catches typos, truncation, a changed side or seed, a swapped game; it is
not a signature (anyone can recompute it), so it is no protection against someone who *wants* to build another position - only against accidents and
casual edits. A link whose value does not match is **refused** and the reader says so with its own message (section 8); nothing is loaded.

## 6. Length

* Preferred: the whole link is at most **2000 characters** (safe for chat apps, mailers, QR codes).
* If the plain link (`mv`) is longer, the compressed form is tried: `mz` = base64url (alphabet `A-Za-z0-9-_`, no padding, no spare bits set) of the **raw deflate**
  (RFC 1951, no zlib / gzip header) of the moves joined by `\n`, **not** percent-encoded. Browsers: `CompressionStream('deflate-raw')`;
  native: `miniz_oxide`. Bytes differ between deflate implementations; readers accept any valid stream, inflating at most 1 MiB. `c` is still the
  check value of the decoded moves.
* If even that is longer than 2000 characters (very long games), the **long link** (the shorter of the two forms, up to 100 000 characters) is still produced: it is
  copied on request, but the apps warn ("some apps and mailers cut long links"), offer it as a **text file** (the native Share panel writes it to a `.txt`
  together with the moves and the board; the web dialog has "Save as text file"), and use the plain game link for chat apps, mail and QR code. The
  receiver pastes the text (any text containing the link works) or opens the link.
* Beyond 100 000 characters (or more than 5000 moves) only the seed link (no moves) is made.
* Largest golden case: the longest random transcript of the catalogue (`gin_rummy`, 2375 moves) = 2787 characters compressed, a "long link".

## 7. Hidden information

A link holds the seed and the **public** moves, never a hand: nothing in it is a card. Two rules keep private hands private:

* A game that hides information per player (`HOTSEAT_SAFE`; the `hidden` flag of the game list) gives **no position link in hot-seat (`h=b`)**, where one screen
  would carry both players' deals: the apps hand out the game link instead (`share_hidden`), and a reader refuses such a link (a hand-made one) as a bad link.
  With `h=1` / `h=2` the reader sees only the seat of the human (the engine's viewer), exactly as the sender did; changing `h` in the link breaks the check value.
* A game whose creation from the seed is not deterministic cannot be shared as a position at all (section 3). The native app's existing
  guard stays: no link while the screen is handed over, no text / PNG export during the hand-over.

## 8. Errors (all translated, in the 27 languages)

| result | when | web (`docs/ptx/i18n`) | native (`gui_x.tsv`) |
| --- | --- | --- | --- |
| `bad` | not a link, field out of range, unknown game, a move the engine rejects, hidden-information hot-seat | `n_bad` | `share_bad_link`, `unknown_game`, replay error |
| `tamper` | well formed, but `c` does not match | `n_tamper` | `share_tampered` |
| `version` | `v` higher than 1 | `n_bad` | `share_bad_link` |

The web player starts a fresh game and shows the message; the native app leaves the current game untouched and shows it in the Share panel.

## 9. Older links (still read)

* Web fragment: `#play&s=<seed>&m=<0|1|2>&l=<level>&mv=<move>,<move>` (moves percent-encoded with `encodeURIComponent`, comma separated, no `g` - the page knows the
  game, no check value). `m` = mode (0 = `h=1`, 1 = `h=2`, 2 = `h=b`). The native app cannot read it without a game id (it has none).
* Native query: `/play/?g=<id>&lang=<xx>&seed=<n>&h=<1|2|b>&mv=<m1~m2>&c=<hex>`, where `c` was a hash of the **rendered state** (checked by the native app after the replay;
  the web ignores it). Its seed was a full 64-bit number: seeds above `2^53 - 1` cannot be restored by the browser exactly, so the browser refuses them (bad link); the
  native app now draws seeds below that bound.

## 10. Where it lives, how it is tested

| | |
| --- | --- |
| `polytabletop-core/src/link.rs` | the Rust codec: `parse`, `url_plain`, `url_compressed`, `best`, `check`, limits |
| `polytabletop-gui/src/share.rs`, `access_ui.rs` | the native Share panel (copy link, paste to open, text export), uses `link` |
| `tools/site/ptx/ptl.js` (-> `docs/ptx/ptl.js`) | the JavaScript codec (ES module, no DOM) |
| `tools/site/ptx/ptx.js` (`PTX.readPos`), `ptx-ui.js` | read the address / build the link in the Share dialog; `embed/player.js`, `embed/game.js`, `play/play_index.html` restore the position |
| `tools/share/vectors.json` | golden vectors: real transcripts of the engine (10 games incl. 3 with private hands, the longest transcript), synthetic edge cases (reserved characters, Unicode, extreme seed, level, language), rejected links with the expected error, older links |
| `polytabletop-games/tests/share_links.rs` | Rust side: rebuilds every link byte for byte, parses all forms (fragment, query, game page, inside a text, compressed by Rust **and** by the browser), checks the length rule, replays each real transcript on the engine from its seed |
| `tools/site/test_share_links.mjs` | JavaScript side, same file: same forms, same errors, JavaScript-made compressed links |
| `tools/site/test_ptx.mjs` | in headless Chrome: Share dialog output, GUI-style links restore the same position on a game page and on `/play/`, altered / foreign / long links |

CI: job `check` (`cargo test` runs `share_links`), job `web` (`node tools/site/test_share_links.mjs`, `test_ptx.mjs`), job `gui` (`cargo test -p polytabletop-gui`).

Regenerate the vectors after a deliberate change of the format or of an engine (the test then fails until you do):

```
PTL_REGEN=1 cargo test --release -p polytabletop-games --test share_links
node tools/share/add_js_compressed.mjs
cargo test --release -p polytabletop-games --test share_links && node tools/site/test_share_links.mjs
```

A change of the format needs a new `v` (readers of `v=1` keep working) and new vectors; never reuse a version number.
