#!/usr/bin/env python3
"""Four .ai test files for Kasheeda's open-performance and security work.

Written from scratch as PDF-compatible .ai (a PDF body, which is what our reader takes when a file
has no Illustrator editing data), so there is no licence question at all: the content is ours and the
files never leave the test machine.

    flat-logo.ai      a handful of paths and text-like curves
    embedded-raster.ai  a large embedded bitmap (Flate)
    masks-heavy.ai    thousands of nested groups, clipping paths and transparency groups
    large.ai          tens of thousands of paths

Usage: python3 make_ai_tests.py OUTDIR

The files are generated, not downloaded: a .ai is a proprietary container, so no CC0 library carries
one, and a generated file has no licence to check and no one else's artwork in it. They are written
here and kept out of the repository (only this script is committed), so a test can make them on the
fly in CI.
"""
import os
import sys
import zlib


def build(objs, width, height):
    """A PDF from `objs` (index 1..n, each a bytes body already including its dict)."""
    out = bytearray(b"%PDF-1.6\n%\xe2\xe3\xcf\xd3\n")
    offsets = [0]
    for i, body in enumerate(objs, start=1):
        offsets.append(len(out))
        out += b"%d 0 obj\n" % i + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 %d\n" % (len(objs) + 1)
    out += b"0000000000 65535 f \n"
    for off in offsets[1:]:
        out += b"%010d 00000 n \n" % off
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)
    return bytes(out)


def stream(data, extra=b""):
    comp = zlib.compress(data)
    return b"<< /Length %d /Filter /FlateDecode %s>>\nstream\n" % (len(comp), extra) + comp + b"\nendstream"


def flat_logo():
    content = b"""0 0 0 rg
40 40 120 120 re f
1 1 1 rg
60 60 80 80 re f
0.2 0.2 0.2 RG 4 w
40 40 120 120 re S
60 160 m 160 160 l S
"""
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 4 0 R /Resources << >> >>",
        stream(content),
    ]
    return build(objs, 200, 200)


def embedded_raster(side=4000):
    # Noise, not a gradient: a photograph-like raster that Flate cannot shrink, so the file is the
    # tens of megabytes a real .ai with placed images reaches.
    import random
    rnd = random.Random(7)
    raw = bytearray()
    for y in range(side):
        raw += b"\x00"
        raw += bytes(rnd.getrandbits(8) for _ in range(side * 3))
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 600] /Contents 4 0 R /Resources << /XObject << /Im0 5 0 R >> >> >>",
        stream(b"q 600 0 0 600 0 0 cm /Im0 Do Q\n"),
        stream(bytes(raw), b"/Type /XObject /Subtype /Image /Width %d /Height %d /ColorSpace /DeviceRGB /BitsPerComponent 8 " % (side, side)),
    ]
    return build(objs, 600, 600)


def masks_heavy(groups=20000):
    parts = [b"q\n"]
    for i in range(groups):
        x, y = (i % 40) * 15, (i // 40) * 15
        parts.append(b"q 0 0 %d %d re W n\n" % (x + 12, y + 12))
        parts.append(b"0.1 0.4 0.7 rg %d %d 12 12 re f\n" % (x, y))
        parts.append(b"q /GS0 gs %d %d 12 12 re S Q\n" % (x, y))
        parts.append(b"Q\n")
    parts.append(b"Q\n")
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 600] /Contents 4 0 R /Resources << /ExtGState << /GS0 5 0 R >> >> >>",
        stream(b"".join(parts)),
        b"<< /Type /ExtGState /ca 0.6 /CA 0.6 >>",
    ]
    return build(objs, 600, 600)


def large(paths=400000):
    parts = [b"0.05 0.05 0.05 RG 0.5 w\n"]
    for i in range(paths):
        x, y = (i % 200) * 3, (i // 200) * 3
        parts.append(b"%d %d m %d %d l S\n" % (x, y, x + 2, y + 2))
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 600] /Contents 4 0 R /Resources << >> >>",
        stream(b"".join(parts)),
    ]
    return build(objs, 600, 600)


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "/downloads/ai-tests"
    os.makedirs(out, exist_ok=True)
    for name, data in [
        ("flat-logo.ai", flat_logo()),
        ("embedded-raster.ai", embedded_raster()),
        ("masks-heavy.ai", masks_heavy()),
        ("large.ai", large()),
    ]:
        path = os.path.join(out, name)
        with open(path, "wb") as f:
            f.write(data)
        print(f"{name}\t{len(data)} bytes")


if __name__ == "__main__":
    main()
