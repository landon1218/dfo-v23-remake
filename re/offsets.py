#!/usr/bin/env python3
"""Offsets and sizes of the frames in some .img files: offsets.py NAME..."""
import os, struct, subprocess, sys
exe = os.path.abspath("target/release/examples/frames" + (".exe" if os.name == "nt" else ""))
for name in sys.argv[1:]:
    raw, at, out = subprocess.run([exe, name], capture_output=True).stdout, 0, []
    while at < len(raw):
        i, x, y, w, h = struct.unpack_from("<Iiiii", raw, at); at += 20 + w * h * 4
        out.append(f"{i}:{x},{y} {w}x{h}")
    print(name, " | ".join(out))
