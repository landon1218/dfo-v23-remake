#!/usr/bin/env python3
"""Disassembly without the anti-cheat noise. clean.py START END   (both hex)"""
import sys
import asm

NAMES = {0x402060: "get()", 0xB06F00: "now()", 0x404560: "set()", 0x8AE0F0: "rand()", 0x4045B0: "copy()", 0x49C090: "is_mine()"}
a, b = (int(x, 16) for x in sys.argv[1:3])
for i in asm.dis(a, b - a):
    s = f"{i.mnemonic} {i.op_str}"
    if i.mnemonic == "nop" or "0x12101d" in s or (i.mnemonic == "xor" and "ptr" in s):
        continue
    if s in ("mov ecx, esi", "mov eax, dword ptr [esi]", "mov edx, dword ptr [esi]"):
        continue
    for k, v in NAMES.items():
        if s == f"call {hex(k)}":
            s = "call " + v
    print(f"{i.address:06x} {s}")
