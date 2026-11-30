#!/usr/bin/env python3
"""Regenerates packaging/icon.ico (Windows) and packaging/icon.icns (macOS) from docs/icon-512.png.

Only needs Pillow for resizing. Both containers embed PNG data directly (ICO since Vista, ICNS since 10.7), so no
platform tools are required and the output is byte-for-byte reproducible. Usage: python3 -I tools/release/make_icons.py
"""
import io, struct, sys, pathlib
from PIL import Image

root = pathlib.Path(__file__).resolve().parents[2]
src = Image.open(root / "docs" / "icon-512.png").convert("RGBA")
assert src.size == (512, 512)

def png(size):
    im = src if size == 512 else src.resize((size, size), Image.LANCZOS)
    b = io.BytesIO()
    im.save(b, "PNG", optimize=True)
    return b.getvalue()

# ICO: PNG-compressed images, sizes shown by Explorer (16..256). Width/height byte 0 means 256.
sizes = [16, 24, 32, 48, 64, 128, 256]
images = [png(s) for s in sizes]
out = struct.pack("<HHH", 0, 1, len(sizes))
off = 6 + 16 * len(sizes)
for s, d in zip(sizes, images):
    out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(d), off)
    off += len(d)
(root / "packaging" / "icon.ico").write_bytes(out + b"".join(images))

# ICNS: big-endian type + length chunks; PNG payloads for 16..512 (+ @2x retina variants).
chunks = [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512),
          (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512)]
body = b"".join(t + struct.pack(">I", 8 + len(png(s))) + png(s) for t, s in chunks)
(root / "packaging" / "icon.icns").write_bytes(b"icns" + struct.pack(">I", 8 + len(body)) + body)
(root / "packaging" / "icon-256.png").write_bytes(png(256))
print("ok")
