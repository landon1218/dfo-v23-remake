#!/usr/bin/env python3
"""Contact sheet of every frame in some .img files: sheet.py OUT.png WIDTH NAME..."""
import os, subprocess, sys, struct
from PIL import Image, ImageDraw
out, width, names = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
x = y = row = 4
im = Image.new("RGB", (width, 6000), (70, 80, 110)); d = ImageDraw.Draw(im); row = 0
for name in names:
    x, y, row = 4, y + row + 4, 12
    d.text((x, y), name, fill=(255, 255, 0)); y += 12; row = 0
    raw = subprocess.run([os.path.abspath("target/release/examples/frames.exe" if os.name == "nt" else "target/release/examples/frames"), name], capture_output=True).stdout
    at = 0
    while at < len(raw):
        i, ox, oy, w, h = struct.unpack_from("<Iiiii", raw, at); at += 20
        pic = Image.frombytes("RGBA", (w, h), raw[at:at + w * h * 4]); at += w * h * 4
        if x + max(w, 18) > width: x, y, row = 4, y + row + 4, 0
        im.paste(pic, (x, y + 10), pic); d.text((x, y), str(i), fill=(160, 255, 160))
        x, row = x + max(w, 18) + 4, max(row, h + 10)
im.crop((0, 0, width, y + row + 6)).save(out)
