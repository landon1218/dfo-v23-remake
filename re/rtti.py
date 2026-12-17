"""Virtual functions of a class by its name: re/rtti.py CNArmorMastery"""
import struct, sys
import asm
name = f".?AV{sys.argv[1]}@@".encode() + b"\0"
def find(b, at=0):
    while (at := asm.data.find(b, at)) != -1:
        yield at + asm.BASE
        at += 1
word = lambda va: struct.unpack_from("<I", asm.data, va - asm.BASE)[0]
for text in find(name):
    for col in find(struct.pack("<I", text - 8)):
        for at in find(struct.pack("<I", col - 12)):
            table, n, out = at + 4, 0, []
            while 0x401000 <= word(table + n * 4) < 0xC90000 and n < 200:
                out.append(f"{word(table + n * 4):08x}"); n += 1
            if out: print(f"{table:08x}: {' '.join(out)}")
