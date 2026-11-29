#!/usr/bin/env bash
# Builds the browser engine into docs/play/pkg (used by .github/workflows/pages.yml). Run from the repo root.
set -euo pipefail
V=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | grep '^version' | cut -d'"' -f2)
cargo install wasm-bindgen-cli --version "$V" --locked
# profile [profile.wasm] (Cargo.toml): fat LTO, 1 codegen unit, panic=abort; the games' 27-language
# titles/rules are NOT compiled in (polytabletop-games without `embed-i18n`): one small file per language
cargo build -p polytabletop-web --target wasm32-unknown-unknown --profile wasm
RAW=target/wasm32-unknown-unknown/wasm/polytabletop_web.wasm
# PT_KEEP_NAMES=1: analysis builds keep the name section (twiggy); the published engine never does
NAMES="--remove-name-section"; [ -n "${PT_KEEP_NAMES:-}" ] && NAMES=""
wasm-bindgen --target web --no-typescript $NAMES --remove-producers-section --out-dir docs/play/pkg "$RAW"
W=docs/play/pkg/polytabletop_web_bg.wasm
RAW_BG=$W
python3 -I tools/wasm/sections.py "$RAW_BG" || true
echo "after cargo+wasm-bindgen: $(stat -c %s $W) bytes decoded, $(gzip -9 -c $W | wc -c) gzip"
# wasm-opt (binaryen) is OFF by default: on top of opt-level z it shrinks the decoded size (9.10 -> 7.55 MB) but grows the
# gzip transfer (2.69 -> 2.75 MB); PT_WASM_OPT="-Oz" turns it on. apt first, then the GitHub release as a fallback; a failure only costs size
if [ "${PT_WASM_OPT:-none}" != none ]; then
  (sudo apt-get update -qq; sudo apt-get install -y binaryen >/dev/null 2>&1 || true)
  if ! command -v wasm-opt >/dev/null; then
    curl -fsSL https://github.com/WebAssembly/binaryen/releases/download/version_123/binaryen-version_123-x86_64-linux.tar.gz | tar xz -C /tmp && sudo cp /tmp/binaryen-version_123/bin/wasm-opt /usr/local/bin/ && sudo cp -r /tmp/binaryen-version_123/lib/* /usr/local/lib/ 2>/dev/null || true
  fi
fi
if [ "${PT_WASM_OPT:-none}" != none ] && command -v wasm-opt >/dev/null; then
  wasm-opt --version
  wasm-opt ${PT_WASM_OPT:-none} --all-features --strip-debug --strip-producers --converge "$W" -o "$W.opt" && mv "$W.opt" "$W" || echo "wasm-opt failed: keeping the unoptimised engine"
fi
if [ -n "${PT_TWIGGY:-}" ]; then cargo install twiggy --locked >/dev/null 2>&1 && twiggy top -n 15 "$RAW"; fi
python3 -I tools/wasm/sections.py "$W" || true
echo "final: $(stat -c %s $W) bytes decoded, $(gzip -9 -c $W | wc -c) gzip"
python3 -I tools/wasm/split_i18n.py docs/play/pkg/lang
# content-hashed wasm name: the service worker can serve it cache-first, and the page preloads it
H=$(sha256sum "$W" | cut -c1-10)
mv "$W" "docs/play/pkg/polytabletop_web_bg.$H.wasm"
sed -i "s/polytabletop_web_bg\.wasm/polytabletop_web_bg.$H.wasm/g" docs/play/pkg/polytabletop_web.js docs/play/index.html
grep -c "polytabletop_web_bg.$H.wasm" docs/play/pkg/polytabletop_web.js docs/play/index.html
ls -la docs/play/pkg; du -sh docs/play/pkg/lang
node tools/wasm/smoke.mjs docs/play/pkg || { echo "smoke test failed: the engine is NOT published"; rm -rf docs/play/pkg; exit 1; }
