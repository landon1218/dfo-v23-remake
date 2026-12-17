"""Find the virtual tables that contain a function and name their slots.
Usage: vtable.py FUNC [SLOT_HEX ...]   slots are byte offsets as they appear in calls, e.g. 488"""
import struct, sys
import asm

target = int(sys.argv[1], 16)
slots = [int(s, 16) for s in sys.argv[2:]]
code = range(0x401000, 0xC90000)
word = lambda va: struct.unpack_from("<I", asm.data, va - asm.BASE)[0]
at = 0x890000
while (at := asm.data.find(struct.pack("<I", target), at)) != -1:
    va = at + asm.BASE
    at += 1
    if va % 4:
        continue
    start = va
    while word(start - 4) in code:
        start -= 4
    print(f"table {start:08x}: {target:08x} is slot {va - start:x}", *(f"{s:x}={word(start + s):08x}" for s in slots))
