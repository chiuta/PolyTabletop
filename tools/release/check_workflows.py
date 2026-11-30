#!/usr/bin/env python3
"""Static policy checks for .github/workflows and Cargo.lock (no network, no dependencies). Run: python3 -I tools/release/check_workflows.py

  * every `uses:` of a third-party/GitHub action is pinned to a full 40-hex commit SHA (with a `# vX.Y.Z` comment)
  * every workflow declares a top-level `permissions:` block, and `write` scopes appear only at job level
  * no untrusted expression (`inputs.*`, `github.head_ref`, `github.event.*` text fields) is spliced into a `run:` script
  * every workflow that deploys or releases has a `concurrency:` group
  * Cargo.lock: only crates.io registry sources, every registry package has a checksum, no git dependencies
Exit code 1 and one line per violation otherwise.
"""
import pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]

UNTRUSTED = re.compile(r"\$\{\{\s*(github\.event\.inputs\.|inputs\.|github\.head_ref|github\.event\.(pull_request|issue|comment|head_commit|commits)\b[^}]*)", re.I)

def check(root):
  bad = []
  for f in sorted((root / ".github" / "workflows").glob("*.yml")):
    text = f.read_text()
    lines = text.splitlines()
    name = f.name
    if not re.search(r"^permissions:", text, re.M):
        bad.append(f"{name}: no top-level `permissions:` (default token is too broad)")
    for i, l in enumerate(lines, 1):
        m = re.match(r"\s*-?\s*uses:\s*([^\s#]+)", l)
        if m and not m.group(1).startswith("./"):
            ref = m.group(1).split("@")[-1]
            if "@" not in m.group(1) or not re.fullmatch(r"[0-9a-f]{40}", ref):
                bad.append(f"{name}:{i}: action not pinned to a commit SHA: {m.group(1)}")
            elif "#" not in l:
                bad.append(f"{name}:{i}: pinned action needs a `# vX.Y.Z` comment")
    # duplicate keys inside one `permissions:` block (GitHub rejects the whole workflow: "'contents' is already defined"; PyYAML does not notice)
    for m in re.finditer(r"^( *)permissions:\n((?:\1  .*\n)+)", text, re.M):
        keys = re.findall(r"^\s+([a-z-]+):", m.group(2), re.M)
        for k in sorted({k for k in keys if keys.count(k) > 1}):
            bad.append(f"{name}: `{k}` is defined twice in one permissions block")
    # untrusted expressions inside run: blocks (single-line `run: cmd` and block scalars)
    in_run, indent = False, 0
    for i, l in enumerate(lines, 1):
        s = l.lstrip()
        ind = len(l) - len(s)
        if in_run and s and ind <= indent:
            in_run = False
        m = re.match(r"(-\s*)?run:\s*(.*)$", s)
        if m and not in_run:
            indent = ind + (2 if m.group(1) else 0)
            rest = m.group(2).strip()
            if rest in ("|", ">", "|-", ">-", "|+", ">+"):
                in_run = True
                continue
            if UNTRUSTED.search(rest):
                bad.append(f"{name}:{i}: untrusted expression in run: (use env: instead)")
        elif in_run and UNTRUSTED.search(l):
            bad.append(f"{name}:{i}: untrusted expression in run: (use env: instead)")
    # write permissions at workflow level
    top = re.search(r"^permissions:\n((?:[ ]{2}.*\n)+)", text, re.M)
    if top and re.search(r":\s*write", top.group(1)):
        bad.append(f"{name}: write permission at workflow level; grant it per job")
    if re.search(r"gh release create|deploy-pages|git push", text) and not re.search(r"^concurrency:", text, re.M):
        bad.append(f"{name}: publishes but has no `concurrency:` group")

  lock = (root / "Cargo.lock").read_text()
  for blk in lock.split("[[package]]")[1:]:
      n = re.search(r'name = "([^"]+)"', blk).group(1)
      src = re.search(r'source = "([^"]+)"', blk)
      if src:
          if src.group(1) != "registry+https://github.com/rust-lang/crates.io-index":
              bad.append(f"Cargo.lock: {n} comes from {src.group(1)}")
          elif "checksum = " not in blk:
              bad.append(f"Cargo.lock: {n} has no checksum")
  return bad


if __name__ == "__main__":
    problems = check(ROOT)
    for b in problems:
        print(b)
    sys.exit(1 if problems else 0)
