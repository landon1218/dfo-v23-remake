"""Print the functions of virtual tables that differ from the first table's: vdump.py TABLE [TABLE ...]"""
import struct, sys
import asm
word = lambda va: struct.unpack_from("<I", asm.data, va - asm.BASE)[0]
tables = []
for t in sys.argv[1:]:
    t = int(t, 16); out = []
    while word(t + 4 * len(out)) in range(0x401000, 0xC90000) and len(out) < 130: out.append(word(t + 4 * len(out)))
    tables.append(out)
for i in range(max(map(len, tables))):
    row = [t[i] if i < len(t) else 0 for t in tables]
    if len(set(row)) > 1: print(f"{i * 4:3x}", *(f"{f:08x}" for f in row))
