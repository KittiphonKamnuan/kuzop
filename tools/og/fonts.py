"""Decompress the site's IBM Plex Sans Thai woff2 subsets (Latin + Thai) and merge each weight
into one TTF for the OG renderer (resvg/usvg cannot read woff2).

Run in the official python image with pinned packages, see tools/og/README.md:
  python fonts.py <static/fonts dir> <out dir>
Writes <out>/plex-thai-400.ttf and <out>/plex-thai-600.ttf. Output is deterministic for the same inputs.
"""
import io
import sys
from pathlib import Path

from fontTools.merge import Merger
from fontTools.ttLib import TTFont
from fontTools.ttLib.woff2 import decompress

src, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
for weight in ("400", "600"):
    parts = []
    for script in ("latin", "thai"):
        woff2 = src / f"ibm-plex-sans-thai-{script}-{weight}-normal.woff2"
        ttf = out / f".{script}-{weight}.ttf"
        with open(woff2, "rb") as fi, open(ttf, "wb") as fo:
            decompress(fi, fo)
        parts.append(str(ttf))
    merged = Merger().merge(parts)
    # one family, two weights: typographic family/subfamily names (IDs 16/17) so font
    # matchers (fontdb) find "IBM Plex Sans Thai" at weight 600, not a separate "SemiBold" family
    sub = {"400": "Regular", "600": "SemiBold"}[weight]
    names = merged["name"]
    for rec in list(names.names):
        if rec.nameID in (16, 17):
            names.removeNames(nameID=rec.nameID)
    names.setName("IBM Plex Sans Thai", 16, 3, 1, 0x409)
    names.setName(sub, 17, 3, 1, 0x409)
    # fixed timestamps -> byte-identical output on every run
    merged["head"].created = merged["head"].modified = 0
    merged.recalcTimestamp = False  # save() would otherwise stamp "modified" with the current time
    buf = io.BytesIO()
    merged.save(buf, reorderTables=True)
    (out / f"plex-thai-{weight}.ttf").write_bytes(buf.getvalue())
    for p in parts:
        Path(p).unlink()
    f = TTFont(out / f"plex-thai-{weight}.ttf")
    name = f["name"].getDebugName(16)
    print(f"plex-thai-{weight}.ttf: family={name!r} weight={f['OS/2'].usWeightClass} glyphs={len(f.getGlyphOrder())}"
          f" thai_ko_kai={'yes' if 0x0E01 in f.getBestCmap() else 'no'} latin_A={'yes' if 0x41 in f.getBestCmap() else 'no'}")
