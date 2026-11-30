#!/usr/bin/env python3
"""Deterministic release archives (same input tree -> same bytes, on Linux, macOS and Windows runners).

  pack.py tar.gz DIR OUT   |   pack.py zip DIR OUT   |   pack.py unpack ARCHIVE DESTDIR
Entries are sorted, owner 0:0, mtime = SOURCE_DATE_EPOCH (default 1980-01-01), modes 755 for executables / 644 else,
gzip header without name or timestamp. DIR itself becomes the single top-level folder of the archive.
"""
import gzip, io, os, stat, sys, tarfile, zipfile

EPOCH = int(os.environ.get("SOURCE_DATE_EPOCH", "315532800"))  # 1980-01-01 is the earliest ZIP can store


def is_exec(path):
    name = os.path.basename(path)
    if name.endswith(".exe"):
        return True
    if os.access(path, os.X_OK) and not os.name == "nt":
        return True
    return name in ("polytabletop", "polytabletop-rpg", "polytabletop-gui")


def walk(root):
    top = os.path.basename(os.path.normpath(root))
    out = [(top, root, True)]
    for d, dirs, files in os.walk(root):
        dirs.sort()
        for n in sorted(files):
            full = os.path.join(d, n)
            out.append((top + "/" + os.path.relpath(full, root).replace(os.sep, "/"), full, False))
        for n in dirs:
            full = os.path.join(d, n)
            out.append((top + "/" + os.path.relpath(full, root).replace(os.sep, "/"), full, True))
    return sorted(out)


def make_tar(root, out):
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.PAX_FORMAT) as t:
        for arc, full, isdir in walk(root):
            ti = tarfile.TarInfo(arc)
            ti.mtime, ti.uid, ti.gid, ti.uname, ti.gname = EPOCH, 0, 0, "", ""
            if isdir:
                ti.type, ti.mode = tarfile.DIRTYPE, 0o755
                t.addfile(ti)
            else:
                ti.size = os.path.getsize(full)
                ti.mode = 0o755 if is_exec(full) else 0o644
                with open(full, "rb") as f:
                    t.addfile(ti, f)
    with open(out, "wb") as o:
        with gzip.GzipFile(filename="", mode="wb", fileobj=o, mtime=0, compresslevel=9) as g:
            g.write(raw.getvalue())


def make_zip(root, out):
    t = max(EPOCH, 315532800)
    import time
    dt = time.gmtime(t)[:6]
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for arc, full, isdir in walk(root):
            zi = zipfile.ZipInfo(arc + ("/" if isdir else ""), dt)
            zi.create_system = 3
            zi.external_attr = ((stat.S_IFDIR | 0o755) if isdir else (stat.S_IFREG | (0o755 if is_exec(full) else 0o644))) << 16
            if isdir:
                z.writestr(zi, b"")
            else:
                zi.compress_type = zipfile.ZIP_DEFLATED
                with open(full, "rb") as f:
                    z.writestr(zi, f.read())


def unpack(archive, dest):
    os.makedirs(dest, exist_ok=True)
    if archive.endswith((".tar.gz", ".tgz")):
        with tarfile.open(archive) as t:
            t.extractall(dest, filter="data")  # refuses absolute paths, .. and special files
    else:
        with zipfile.ZipFile(archive) as z:
            for m in z.namelist():
                p = os.path.normpath(m)
                if os.path.isabs(p) or p.startswith(".."):
                    sys.exit(f"unsafe path in archive: {m}")
            z.extractall(dest)
            for m in z.infolist():  # zipfile drops the executable bit
                mode = (m.external_attr >> 16) & 0o777
                if mode and not m.is_dir():
                    os.chmod(os.path.join(dest, m.filename), mode)


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) != 3 or a[0] not in ("tar.gz", "zip", "unpack"):
        sys.exit(__doc__)
    {"tar.gz": make_tar, "zip": make_zip, "unpack": unpack}[a[0]](a[1], a[2])
