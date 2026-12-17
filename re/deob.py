"""Print a decompiled function with the anti-tamper noise folded away.
Usage: deob.py ADDR [MAXCHARS]. Protected variables read as P(x); known constants get names."""
import re, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import asm

NAMES = {0x10bfed8: "PHYS_RATIO_250", 0x10bfee0: "PHYS_ADD_3", 0x10bfeb0: "PHYS_DEF_200", 0x10bfea8: "PHYS_VIT_5",
         0x10bfea0: "PHYS_RAND_3", 0x10bfe98: "PHYS_RAND_GRADE_0_28", 0x10bfe78: "MAG_RATIO_250", 0x10bfe80: "MAG_ADD_3",
         0x10bfed0: "MAG_DEF_200", 0x10bfeb8: "MAG_SPI_5", 0x10bfec0: "MAG_RAND_3", 0x10bfee8: "MAG_RAND_GRADE_0_28",
         0x10bfef0: "ELEM_BASE_105", 0x10bfe60: "ELEM_MUL_0_7", 0x10bfec8: "ELEM_MUL_PVP", 0x10bfe88: "ELEM_MUL_TOURN",
         0x1004770: "WEIGHT_MUL", 0x1004778: "WEIGHT_STEP"}

def listing(start, size):
    """Instructions that matter: float math, calls with their ecx, constants, branches."""
    for i in asm.dis(start, size):
        ops = i.op_str
        for m in re.finditer(r"0x([0-9a-f]{6,8})\b", ops):
            v = int(m.group(1), 16)
            if v in NAMES: ops += "   ; " + NAMES[v]
            elif 0xC90000 <= v < 0xFA0000 and i.mnemonic.startswith(("f", "movs", "mulss", "adds", "divs", "subs", "cvt", "com", "ucom", "mulsd")):
                import struct
                raw = asm.data[v - asm.BASE : v - asm.BASE + 8]
                ops += "   ; f32=%g f64=%g" % (struct.unpack("<f", raw[:4])[0], struct.unpack("<d", raw)[0])
        yield f"{i.address:08x}  {i.mnemonic:8s} {ops}"

if __name__ == "__main__":
    start = int(sys.argv[1], 16)
    size = dict(asm.function_starts())[start]
    print(f"{start:08x} size {size}")
    skip = re.compile(r"\b(push|pop|nop|int3|leave)\b")
    print("\n".join(l for l in listing(start, size) if not skip.search(l))[: int(sys.argv[2]) if len(sys.argv) > 2 else 100000])
