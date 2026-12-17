"""Find which protected variable each damage-formula constant is stored in, and who reads it."""
import re
import asm

SETTER = "0x404560"  # stores an obfuscated value into the variable in ecx
starts = asm.function_starts()
last, writes = None, []
for ins in asm.dis(0x449952, 0x9000):
    m = re.match(r"ecx, (0x[0-9a-f]+)$", ins.op_str) if ins.mnemonic == "mov" else None
    if m:
        last = m.group(1)
    if ins.mnemonic == "call" and ins.op_str == SETTER:
        writes.append((ins.address, last))
        last = None
for at, var in writes:
    users = sorted({f"{fn:08x}" for _, fn in asm.find(int(var, 16), starts)} - {"00449952"}) if var else []
    print(f"{at:08x} {var} {' '.join(users[:14])}")
