"""How the motions of gear fit those of monsters, by their numbers of frames: gear_match.py FAMILY"""
import os, re, sys
sys.stdout.reconfigure(encoding="utf-8")
PVF = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pvf")
def text(p):
    with open(p, encoding="utf-8", errors="replace") as f: return re.sub(r"//.*", "", f.read())
def motions(path):
    t, out = text(path), {}
    def add(key, file):
        q = os.path.normpath(os.path.join(os.path.dirname(path), file.lower()))
        if os.path.isfile(q):
            m = re.search(r"\[FRAME MAX\]\s*(\d+)", text(q))
            out[key] = int(m[1]) if m else 0
    for k, f in re.findall(r"\[(\w+ motion(?: \d)?)\]\s*`([^`]+)`", t):
        if k not in ("attack motion", "etc motion"): add(k.replace(" motion", ""), f)
    for kind in ("attack", "etc"):
        b = re.search(rf"\[{kind} motion\](.*?)\[/{kind} motion\]", t, re.S)
        for i, f in enumerate(re.findall("`([^`]*)`", b[1]) if b else []): add(f"{kind[0]}{i}", f)
    return out
family = sys.argv[1]
def files(kind, end):
    for w, _, fs in os.walk(os.path.join(PVF, kind, family)):
        for f in sorted(fs):
            if f.endswith(end): yield os.path.relpath(os.path.join(w, f), os.path.join(PVF, kind)).replace("\\", "/"), motions(os.path.join(w, f))
mobs = list(files("monster", ".mob"))
for n, m in mobs: print("MOB", n, m)
for n, g in files("equipment/monster", ".equ"):
    print("GEAR", n, g)
    for mob, m in mobs:
        bad = [f"{k}:{g[k]}/{m.get(k,'-')}" for k in g if g[k] != m.get(k)]
        if len(bad) <= max(2, len(g) // 3): print("     ", mob, "missing" if len(bad) else "fits", *bad, "| not drawn:", *[k for k in m if k not in g])
