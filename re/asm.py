#!/usr/bin/env python3
"""Disassemble the captured client image. asm.py START [LENGTH]; `imm` finds code using a 32-bit value."""
import bisect, os, struct, sys
import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
# The running client's unpacked code, saved as a .pe file.
IMAGE = os.environ.get("IMAGE") or os.path.join(HERE, "out/client.pe")
BASE = 0x400000
data = open(IMAGE, "rb").read()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def dis(start, length):
    return md.disasm(data[start - BASE : start - BASE + length], start)


def function_starts():
    with open(os.path.join(HERE, "out/functions.tsv"), encoding="utf-8") as f:
        rows = [line.split("\t") for line in f]
    return sorted((int(r[0], 16), int(r[2])) for r in rows if len(r) > 2)


def find(value, starts, limit=0xC90000):
    needle, at, hits = struct.pack("<I", value), 0x1000, []
    while (at := data.find(needle, at, limit - BASE)) != -1:
        i = bisect.bisect_right(starts, (at + BASE, 1 << 40)) - 1
        hits.append((at + BASE, starts[i][0] if i >= 0 else 0))
        at += 1
    return hits


if __name__ == "__main__":
    if sys.argv[1] == "imm":
        starts = function_starts()
        for v in sys.argv[2:]:
            for at, fn in find(int(v, 16), starts):
                print(f"{v} used at {at:08x} in {fn:08x}")
    else:
        for i in dis(int(sys.argv[1], 16), int(sys.argv[2], 0) if len(sys.argv) > 2 else 0x100):
            print(f"{i.address:08x}  {i.mnemonic} {i.op_str}")
