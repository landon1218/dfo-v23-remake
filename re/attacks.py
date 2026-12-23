"""A monster's attacks and other motions in short: attacks.py NUMBER ... (frame times, * with a hit box)"""
import os, re, sys
sys.stdout.reconfigure(encoding="utf-8")
PVF = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pvf")
def text(p):
    with open(p, encoding="utf-8", errors="replace") as f: return f.read()
clean = lambda s: re.sub(r"\s+", " ", re.sub(r"//.*", "", s)).strip()
names = {int(n): f.lower() for n, f in re.findall(r"^(\d+)\s*`([^`]+)`", text(PVF + "/monster/monster.lst"), re.M)}
def ani(p):
    if not os.path.isfile(p): return "missing"
    parts = re.split(r"\[FRAME\d+\]", text(p))
    one = lambda x: (re.search(r"\[DELAY\]\s*(\d+)", x) or [0, "?"])[1] + ("*" if "ATTACK BOX" in x else "")
    return ("loop " if re.search(r"\[LOOP\]\s*1", parts[0]) else "") + " ".join(one(x) for x in parts[1:])
for n in map(int, sys.argv[1:]):
    f = names[n]; p = f"{PVF}/monster/{f}"; t = text(p); d = os.path.dirname(p)
    print("=====", n, f, re.search(r"\[name\]\s*(.*)", t)[1][:50])
    for tag, what in (("attack motion", "attack"), ("etc motion", "etc")):
        b = re.search(rf"\[{tag}\](.*?)\[/{tag}\]", t, re.S)
        for i, x in enumerate(re.findall("`([^`]*)`", re.sub(r"//.*", "", b[1])) if b else []):
            print("  ", what, i, x.split("/")[-1], ani(os.path.normpath(d + "/" + x.lower())) if x else "")
    for tag in ("attack info", "etc attack info"):
        b = re.search(rf"\[{tag}\](.*?)\[/{tag}\]", t, re.S)
        if b: print("  ", tag, [x.split("/")[-1] for x in re.findall("`([^`]*)`", re.sub(r"//.*", "", b[1]))])
    for tag in ("attack kind", "int data", "etc attack kind"):
        b = re.search(rf"\[{tag}\](.*?)\[/{tag}\]", t, re.S)
        if b: print("  ", tag, clean(b[1])[:700])
    m = re.search(r"\[AI pattern\](.*?)\[/AI pattern\]", t, re.S | re.I)
    if m: print("   ai", clean(m[1])[:300])
