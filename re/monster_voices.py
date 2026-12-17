#!/usr/bin/env python3
"""Which sounds each monster's class in the original's code sets, by field offset.

  monster_voices.py            one line per monster number: offset=sound ...
  monster_voices.py --write    also write content/remake/monster/voices.etc
"""
import os, re, struct, sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.argv, args = sys.argv[:1] + ["0", "0"], sys.argv[1:]
import io, contextlib
with contextlib.redirect_stdout(io.StringIO()):
    import asm

FACTORY, ASSIGN = 0x0075FB70, 0x00402E80
# talk, hurt, die, attack, find
FIELDS = (0x1688, 0x16C8, 0x1740, 0x1830, 0x1DF8)


def function(addr):
    with open(os.path.join(HERE, f"out/code_{addr >> 16:04x}.c"), encoding="utf-8") as f:
        for part in f.read().split("// ===== ")[1:]:
            if part.startswith(f"{addr:08x}"):
                return part, int(re.search(r"size=(\d+)", part).group(1))
    return "", 0


def text(addr):
    raw = asm.data[addr - asm.BASE : addr - asm.BASE + 200]
    out = raw.decode("utf-16-le", "replace").split("\0")[0]
    return out if out.isascii() else None


def sounds(addr, depth=2, seen=None):
    """Strings stored into fields of `this`, in the order the code stores them."""
    seen = set() if seen is None else seen
    if addr in seen or not (0x735000 <= addr < 0x8A0000):
        return {}
    seen.add(addr)
    found, pushed, field = {}, None, None
    for i in asm.dis(addr, function(addr)[1]):
        if i.mnemonic == "push" and i.op_str.startswith("0x"):
            pushed = int(i.op_str, 16)
        elif m := re.fullmatch(r"ecx, \[e\w\w \+ 0x(\w+)\]", i.op_str) if i.mnemonic == "lea" else None:
            field = int(m.group(1), 16)
        elif i.mnemonic == "call" and i.op_str.startswith("0x"):
            to = int(i.op_str, 16)
            if to == ASSIGN and pushed and field:
                name = text(pushed)
                if name and re.fullmatch(r"[A-Z0-9_]+", name):
                    found[field] = name
                field = None
            elif depth:
                found.update(sounds(to, depth - 1, seen))
    return found


body, _ = function(FACTORY)
cases, waiting = {}, []
for line in body.splitlines():
    if m := re.search(r"case (0x\w+|\d+):|param_1 == (0x\w+|\d+)\)", line):
        waiting.append(int(m.group(1) or m.group(2), 0))
    elif (m := re.search(r"uVar2 = FUN_(\w{8})\(", line)) and waiting:
        cases.update((number, int(m.group(1), 16)) for number in waiting)
        waiting = []
table = {number: sounds(make) for number, make in sorted(cases.items())}
if not args:
    fields = Counter(f for s in table.values() for f in s)
    print({hex(f): n for f, n in fields.most_common()})
    for number, s in table.items():
        print(number, f"{cases[number]:08x}", " ".join(f"{f:x}={name}" for f, name in sorted(s.items())))
else:
    rows = [(n, s) for n, s in table.items() if any(f in s for f in FIELDS)]
    path = os.path.join(HERE, "../content/remake/monster/voices.etc")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("// Monster number, then what it says 5 seconds after it appears, when hurt, when it dies,\n")
        f.write("// when it attacks and when it first sees an enemy. The original keeps these in its code;\n")
        f.write("// re/monster_voices.py reads them out of it. Add a line for a monster of your own.\n[voices]\n")
        for number, s in rows:
            f.write(f"{number}\t" + "\t".join(f"`{s.get(field, '')}`" for field in FIELDS) + "\n")
        f.write("[/voices]\n")
    print(len(rows), "monsters")
