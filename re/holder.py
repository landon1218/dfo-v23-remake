"""How a class that holds someone moves them: holder.py TABLE [TABLE ...] (addresses of virtual tables; slots 10, 1c, 20)."""
import contextlib, io, re, struct, sys
import asm, fn
word = lambda va: struct.unpack_from("<I", asm.data, va - asm.BASE)[0]
for t in sys.argv[1:]:
    for slot in (0x10, 0x1c, 0x20):
        f = word(int(t, 16) + slot)
        if f in (0x750CD0, 0x5702E0): continue
        b = io.StringIO()
        with contextlib.redirect_stdout(b): fn.show(f"{f:08x}", 99999)
        s = re.sub(r"\s+", " ", b.getvalue())
        s = re.sub(r"undefined\d? \*?\w+; |int \*?\w+; |\(\*\*\(code \*\*\)", lambda m: "(**" if m[0].startswith("(") else "", s)
        s = s.replace("*(int **)(in_ECX + 0x7c)", "ME").replace("*(int **)(in_ECX + 4)", "FOE").replace("in_ECX", "h")
        s = re.sub(r"\(\*\*\(\*(\w+) \+ (0x\w+)\)\)", r"\1->s\2", s).replace("(**(*ME + ", "ME->(").replace("(**(*FOE + ", "FOE->(")
        s = re.sub(r"\*\(u?int \*\)\(h \+ (0x\w+)\)|\*\(\*\)\(h \+ (0x\w+)\)", lambda m: "h" + (m[1] or m[2]), s)
        for a, n in {"s0x94": "x", "s0x98": "y", "s0x9c": "z", "s0xc0": "left", "s0xe4": "height", "s0x140": "ROTATE", "s0x88": "PLACE", "s0x48": "TURN", "s0x230": "state", "s0xf0": "PLAY", "s0x100": "PLAY2"}.items():
            s = re.sub(rf"\b{a}\b", n, s)
            s = s.replace(f"->({a[1:]})", f"->{n}")
        print(f"--- {t} slot {slot:x} {f:08x}\n{s}")
