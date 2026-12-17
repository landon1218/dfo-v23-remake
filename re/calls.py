#!/usr/bin/env python3
"""Every direct call to a function, also from code that did not decompile. calls.py ADDR..."""
import bisect, struct, sys
import asm

starts = asm.function_starts()
for arg in sys.argv[1:]:
    target = int(arg, 16)
    for at in range(0x1000, 0xC90000 - asm.BASE):
        if asm.data[at] in (0xE8, 0xE9) and struct.unpack_from("<i", asm.data, at + 1)[0] + at + 5 + asm.BASE == target:
            here = at + asm.BASE
            i = bisect.bisect_right(starts, (here, 1 << 40)) - 1
            print(f"{arg} from {here:08x} in {starts[i][0]:08x}")
