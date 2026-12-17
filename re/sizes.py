#!/usr/bin/env python3
"""Offset and size of pictures: sizes.py NAME FRAME..."""
import os, struct, subprocess, sys
raw = subprocess.run([os.path.abspath("target/release/examples/frames"), sys.argv[1]], capture_output=True).stdout
at, want = 0, set(map(int, sys.argv[2:]))
while at < len(raw):
    i, ox, oy, w, h = struct.unpack_from("<Iiiii", raw, at); at += 20 + w * h * 4
    if not want or i in want: print(i, "offset", (ox, oy), "size", (w, h))
