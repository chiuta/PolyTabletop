#!/usr/bin/env bash
# Smoke test of the binaries that will actually be shipped (run on the extracted archive, never on target/).
# Usage: smoke.sh DIR VERSION [static]    DIR holds polytabletop[.exe] polytabletop-rpg[.exe] [polytabletop-gui[.exe]]
set -euo pipefail
dir="$1"; want="${2#v}"; mode="${3:-}"
ext=""; case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) ext=".exe";; esac
cli="$dir/polytabletop$ext"; rpg="$dir/polytabletop-rpg$ext"; gui="$dir/polytabletop-gui$ext"
fail() { echo "::error::smoke: $*"; exit 1; }

# 1. every binary reports the release version (VERSION file -> build.rs -> binary)
for b in "$cli" "$rpg" "$gui"; do
  [ -e "$b" ] || { [ "$b" = "$gui" ] && [ "$mode" = static ] && continue; fail "missing $b"; }
  got="$("$b" --version | tr -d '\r')"
  # the Windows GUI is a windows-subsystem exe: it may print nothing when not attached to a console (the version
  # resource is checked separately in the workflow)
  [ -z "$got" ] && [ "$b" = "$gui" ] && [ -n "$ext" ] && continue
  [ "$got" = "$(basename "$b" "$ext") $want" ] || fail "$b --version said '$got', expected '... $want'"
done
# 2. the CLI works end to end: catalogue, languages, and a real AI-vs-AI game (no network, no files)
# (outputs go through variables: `grep -q` closing the pipe early would kill the writer and trip pipefail)
langs="$("$cli" langs)"; case "$langs" in *" eo "*) ;; *) fail "langs: $langs";; esac
all="$("$cli" list)"; [ "$(printf '%s\n' "$all" | wc -l)" -gt 100 ] || fail "list is too short"
ro="$("$cli" --lang ro list)"; case "$ro" in *"Șah"*) ;; *) fail "Romanian catalogue (embedded i18n)";; esac
out="$("$cli" arena chess --games 2 --ms 5:5 --threads 1 --max-plies 20 2>&1)" || fail "arena: $out"
echo "$out" | head -3
# 3. the RPG toolkit
"$rpg" help >/dev/null || fail "rpg help"
# 4. the GUI engine self-test (headless; skipped for the static CLI-only build)
if [ -e "$gui" ]; then "$gui" --selftest >/dev/null || fail "gui --selftest"; fi
# 5. static build really is static
if [ "$mode" = static ] && command -v ldd >/dev/null; then
  ldd "$cli" 2>&1 | grep -qE "not a dynamic|statically linked" || fail "musl build is not static: $(ldd "$cli")"
fi
# 6. documentation shipped next to the binaries
for f in README.md CHANGELOG.md man/polytabletop.1 completions/polytabletop.bash; do
  [ -s "$dir/$f" ] || fail "missing $f in the package"
done
echo "smoke ok: $dir ($want)"
