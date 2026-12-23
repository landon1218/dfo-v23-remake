"""What passive objects are, in short: things.py NUMBER|FOLDER ..."""
import os, re, sys
sys.stdout.reconfigure(encoding="utf-8")
PVF = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pvf")
def text(p):
    with open(p, encoding="utf-8", errors="replace") as f: return f.read()
names = {}
for n, f in re.findall(r"^(\d+)\s*`([^`]+)`", text(PVF + "/passiveobject/passiveobject.lst"), re.M): names[int(n)] = f.lower()
squeeze = lambda s: " | ".join(re.sub(r"\s+", " ", l.strip()) for l in s.split("\n") if l.strip())
def ani(p):
    if not os.path.isfile(p): return "missing"
    parts = re.split(r"\[FRAME\d+\]", text(p))
    loop = "loop " if re.search(r"\[LOOP\]\s*1", parts[0]) else ""
    one = lambda x: (re.search(r"\[DELAY\]\s*(\d+)", x) or [0, "?"])[1] + ("*" if "ATTACK BOX" in x else "")
    return loop + " ".join(one(x) for x in parts[1:])[:120]
def atk(p):
    if not os.path.isfile(p): return "missing"
    t = re.sub(r"//.*", "", text(p))
    return re.sub(r"\[(attack direction|hit info|hit wav|attack enemy|weapon damage apply)\][^\[]*(`\[[^`]*`)?[^\[]*(`\[[^`]*`)?[^\[]*", "", re.sub(r"\s+", " ", t))[:330]
wanted = [int(a) if a.isdigit() else a for a in sys.argv[1:]]
for n, f in sorted(names.items()):
    if n not in wanted and not any(isinstance(w, str) and f.startswith(w) for w in wanted): continue
    p = f"{PVF}/passiveobject/{f}"
    if not os.path.isfile(p): print("==", n, f, "missing"); continue
    t = text(p); d = os.path.dirname(p)
    print("==", n, f, " ".join(f"{k}:{squeeze(re.sub(r'//.*', '', m[1]))}" for k in ("floating height", "piercing power", "under gravity", "layer") if (m := re.search(rf"\[{k}\]([^\[\n]*(`\[[^`]*`)?)", t))), "PROGRAM" if os.path.isfile(f"{PVF}/../../content/remake/passiveobject/{f[:-4]}.rhai") else "", "ACTION" if "action]" in t else "")
    m = re.search(r"\[basic motion\]\s*`([^`]*)`", t)
    if m: print("   basic", m[1], ani(os.path.normpath(d + "/" + m[1].lower())))
    b = re.search(r"\[etc motion\](.*?)\[/etc motion\]", t, re.S)
    for i, x in enumerate(re.findall("`([^`]*)`", re.sub(r"//.*", "", b[1])) if b else []): print("   etc", i, x, ani(os.path.normpath(d + "/" + x.lower())) if x else "")
    m = re.search(r"\[attack info\]\s*`([^`]*)`", t)
    if m: print("   attack", m[1], atk(os.path.normpath(d + "/" + m[1].lower())))
    b = re.search(r"\[etc attack info\](.*?)\[/etc attack info\]", t, re.S)
    for i, x in enumerate(re.findall("`([^`]*)`", re.sub(r"//.*", "", b[1])) if b else []): print("   etc attack", i, x, atk(os.path.normpath(d + "/" + x.lower())))
    for k in ("int data", "float data", "string data"):
        b = re.search(rf"\[{k}\](.*?)\[/{k}\]", t, re.S)
        if b: print("  ", k, squeeze(b[1])[:600])
    m = re.search(r"\[destroy particle\]\s*`([^`]*)`", t)
    if m: print("   pieces", m[1])
