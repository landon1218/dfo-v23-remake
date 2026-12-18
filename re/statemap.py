"""Which skills each state of a class's start function uses: re/statemap.py CLASS (needs re/out/CLASS_start.txt)."""
import re, sys
from skills import load
who = sys.argv[1]
job = {"slayer": "swordman"}.get(who, who)
names = {i: p.split("/")[-1][:-4] for i, (p, t, x) in load(job).items()}
lines = open(f"re/out/{who}_start.txt", encoding="utf-8").read().split("\n")
state, seen, out = None, {}, []
for n, l in enumerate(lines):
    m = re.match(r"\s*case (0x[0-9a-f]+|\d+):", l)
    if m: state = int(m[1], 0); continue
    for s in re.findall(r"(?:skill|level)\((0x[0-9a-f]+|\d+)\)", l):
        s = int(s, 0)
        if state is not None and s in names: seen.setdefault((state, n // 1 * 0), set()).add(s)
by = {}
for (st, _), ss in seen.items(): by.setdefault(st, set()).update(ss)
for st in sorted(by): print(hex(st), ", ".join(f"{s}:{names[s]}" for s in sorted(by[st])))
# casts branch inside state 0xa on locked() == N
cast = set(int(x, 0) for x in re.findall(r"locked\(\) == (0x[0-9a-f]+|\d+)", "\n".join(lines)))
print("locked() tests:", ", ".join(f"{s}:{names[s]}" for s in sorted(cast) if s in names))
