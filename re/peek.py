#!/usr/bin/env python3
"""Values in the captured client image: peek.py ADDR COUNT [i|f|d|s|w]  (integers, floats, doubles, text, 16 bit)."""
import struct, sys
from asm import data, BASE
at, n, kind = int(sys.argv[1], 16) - BASE, int(sys.argv[2]), (sys.argv[3:] or ["i"])[0]
if kind == "s":
    print(data[at:at + n * 2].decode("utf-16le", "replace").split("\0")[0])
else:
    size = struct.calcsize(kind if kind != "w" else "h")
    fmt = kind if kind != "w" else "h"
    print(*struct.unpack_from(f"<{n}{fmt}", data, at))
