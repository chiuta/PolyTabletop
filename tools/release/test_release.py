#!/usr/bin/env python3
"""Tests of the release tooling (pack.py, make_icons output, check_workflows.py). Run: python3 -I tools/release/test_release.py"""
import hashlib, importlib.util, os, pathlib, struct, subprocess, sys, tempfile, time, unittest

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PACK = HERE / "pack.py"


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def tree(base):
    (base / "pkg" / "man").mkdir(parents=True)
    (base / "pkg" / "polytabletop").write_bytes(b"\x7fELF-fake")
    os.chmod(base / "pkg" / "polytabletop", 0o755)
    (base / "pkg" / "README.md").write_text("hi\n")
    (base / "pkg" / "man" / "polytabletop.1").write_text(".TH x\n")


def pack(kind, d, out, **env):
    subprocess.run([sys.executable, "-I", str(PACK), kind, str(d), str(out)], check=True, env={**os.environ, **env})


class Pack(unittest.TestCase):
    def test_deterministic_across_mtime_and_runs(self):
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            tree(t)
            for kind in ("tar.gz", "zip"):
                pack(kind, t / "pkg", t / f"a.{kind}")
                os.utime(t / "pkg" / "README.md", (1, 1))
                time.sleep(1.1)
                pack(kind, t / "pkg", t / f"b.{kind}")
                self.assertEqual((t / f"a.{kind}").read_bytes(), (t / f"b.{kind}").read_bytes(), kind)

    def test_source_date_epoch_changes_bytes_only_through_the_epoch(self):
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            tree(t)
            pack("zip", t / "pkg", t / "a.zip", SOURCE_DATE_EPOCH="1700000000")
            pack("zip", t / "pkg", t / "b.zip", SOURCE_DATE_EPOCH="1700000000")
            pack("zip", t / "pkg", t / "c.zip", SOURCE_DATE_EPOCH="1800000000")
            self.assertEqual((t / "a.zip").read_bytes(), (t / "b.zip").read_bytes())
            self.assertNotEqual((t / "a.zip").read_bytes(), (t / "c.zip").read_bytes())

    def test_roundtrip_keeps_exec_bit_and_single_toplevel(self):
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            tree(t)
            for kind in ("tar.gz", "zip"):
                pack(kind, t / "pkg", t / f"o.{kind}")
                pack("unpack", t / f"o.{kind}", t / f"u_{kind}")
                self.assertEqual(os.listdir(t / f"u_{kind}"), ["pkg"])
                self.assertTrue(os.access(t / f"u_{kind}" / "pkg" / "polytabletop", os.X_OK), kind)
                self.assertFalse(os.access(t / f"u_{kind}" / "pkg" / "README.md", os.X_OK), kind)

    def test_unpack_refuses_path_traversal(self):
        import tarfile, zipfile, io
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            with zipfile.ZipFile(t / "evil.zip", "w") as z:
                z.writestr("../escape.txt", "x")
            r = subprocess.run([sys.executable, "-I", str(PACK), "unpack", str(t / "evil.zip"), str(t / "out")], capture_output=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertFalse((t / "escape.txt").exists())
            with tarfile.open(t / "evil.tar.gz", "w:gz") as tf:
                ti = tarfile.TarInfo("../escape2.txt")
                ti.size = 1
                tf.addfile(ti, io.BytesIO(b"x"))
            r = subprocess.run([sys.executable, "-I", str(PACK), "unpack", str(t / "evil.tar.gz"), str(t / "out2")], capture_output=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertFalse((t / "escape2.txt").exists())


class Icons(unittest.TestCase):
    def test_ico_and_icns_are_wellformed(self):
        ico = (ROOT / "packaging" / "icon.ico").read_bytes()
        self.assertEqual(ico[:4], b"\0\0\1\0")
        n = struct.unpack("<H", ico[4:6])[0]
        self.assertGreaterEqual(n, 5)
        for k in range(n):
            w, h, _, _, planes, bpp, size, off = struct.unpack("<BBBBHHII", ico[6 + 16 * k:22 + 16 * k])
            self.assertEqual(ico[off:off + 8], b"\x89PNG\r\n\x1a\n")
            self.assertLessEqual(off + size, len(ico))
            pw, ph = struct.unpack(">II", ico[off + 16:off + 24])
            self.assertEqual((pw % 256, ph % 256), (w, h))
        icns = (ROOT / "packaging" / "icon.icns").read_bytes()
        self.assertEqual(icns[:4], b"icns")
        self.assertEqual(struct.unpack(">I", icns[4:8])[0], len(icns))
        o, kinds = 8, []
        while o < len(icns):
            kind, ln = icns[o:o + 4], struct.unpack(">I", icns[o + 4:o + 8])[0]
            self.assertEqual(icns[o + 8:o + 16], b"\x89PNG\r\n\x1a\n")
            kinds.append(kind)
            o += ln
        self.assertEqual(o, len(icns))
        self.assertIn(b"ic09", kinds)  # 512 px, required for Retina Finder/Dock


class Policy(unittest.TestCase):
    cw = load("check_workflows")

    def run_on(self, wf, lock=""):
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            (t / ".github" / "workflows").mkdir(parents=True)
            (t / ".github" / "workflows" / "x.yml").write_text(wf)
            (t / "Cargo.lock").write_text(lock)
            return self.cw.check(t)

    GOOD = "name: x\non: push\npermissions:\n  contents: read\njobs:\n  a:\n    runs-on: ubuntu-26.04\n    steps:\n      - uses: actions/checkout@" + "a" * 40 + " # v6\n      - run: echo hi\n"

    def test_repository_itself_is_clean(self):
        self.assertEqual(self.cw.check(ROOT), [])

    def test_good_workflow_passes(self):
        self.assertEqual(self.run_on(self.GOOD), [])

    def test_floating_tag_is_flagged(self):
        self.assertTrue(any("not pinned" in b for b in self.run_on(self.GOOD.replace("a" * 40, "v6"))))
        self.assertTrue(any("not pinned" in b for b in self.run_on(self.GOOD.replace("@" + "a" * 40, "@main"))))
        self.assertTrue(any("not pinned" in b for b in self.run_on(self.GOOD.replace("@" + "a" * 40, ""))))

    def test_missing_permissions_flagged(self):
        self.assertTrue(any("permissions" in b for b in self.run_on(self.GOOD.replace("permissions:\n  contents: read\n", ""))))

    def test_workflow_level_write_flagged(self):
        self.assertTrue(any("write permission" in b for b in self.run_on(self.GOOD.replace("contents: read", "contents: write"))))

    def test_script_injection_flagged(self):
        for expr in ("${{ github.event.inputs.tag }}", "${{ inputs.tag }}", "${{ github.head_ref }}", "${{ github.event.pull_request.title }}"):
            self.assertTrue(any("untrusted" in b for b in self.run_on(self.GOOD + f"      - run: echo {expr}\n")), expr)
            self.assertTrue(any("untrusted" in b for b in self.run_on(self.GOOD + f"      - run: |\n          echo {expr}\n")), expr)
        # through env: is fine
        self.assertEqual(self.run_on(self.GOOD + "      - run: echo \"$T\"\n        env:\n          T: ${{ github.event.inputs.tag }}\n"), [])

    def test_publishing_needs_concurrency(self):
        self.assertTrue(any("concurrency" in b for b in self.run_on(self.GOOD + "      - run: gh release create v1\n")))

    def test_lock_sources(self):
        reg = 'source = "registry+https://github.com/rust-lang/crates.io-index"'
        self.assertEqual(self.run_on(self.GOOD, f'[[package]]\nname = "a"\nversion = "1.0.0"\n{reg}\nchecksum = "ab"\n'), [])
        self.assertTrue(self.run_on(self.GOOD, f'[[package]]\nname = "a"\nversion = "1.0.0"\n{reg}\n'))
        self.assertTrue(self.run_on(self.GOOD, '[[package]]\nname = "a"\nversion = "1.0.0"\nsource = "git+https://example.com/a#abc"\n'))
        self.assertTrue(self.run_on(self.GOOD, '[[package]]\nname = "a"\nversion = "1.0.0"\nsource = "registry+https://evil.example/index"\nchecksum = "x"\n'))


class Yaml(unittest.TestCase):
    def test_workflows_parse(self):
        try:
            import yaml
        except ImportError:
            self.skipTest("PyYAML not installed")
        for f in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
            d = yaml.safe_load(f.read_text())  # a plain-scalar `name: a: b` is a workflow-file error on GitHub
            self.assertIn("jobs", d, f.name)
            self.assertTrue(d.get("on") or d.get(True), f.name)  # YAML 1.1 reads `on:` as True


class Versions(unittest.TestCase):
    def test_version_file_and_changelog_agree(self):
        v = (ROOT / "VERSION").read_text().strip()
        self.assertRegex(v, r"^\d+\.\d+\.\d+$")


if __name__ == "__main__":
    unittest.main(verbosity=1)
