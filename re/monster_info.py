"""What monsters are made of, in short: monster_info.py NUMBER ...
For each motion the time of every frame, `*` where it has a box that hits and `=` where nothing can hit it."""
import os, re, sys
sys.stdout.reconfigure(encoding="utf-8")
PVF = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pvf")


def text(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read()


def table(path):
    return {int(n): f.lower() for n, f in re.findall(r"^(\d+)\s*`([^`]+)`", text(PVF + path), re.M)}


def bare(s):
    return re.sub(r"//.*", "", s)


def squeeze(s):
    return " | ".join(re.sub(r"\s+", " ", line.strip()) for line in s.split("\n") if line.strip())


def ani(path):
    if not os.path.isfile(path):
        return "missing"
    head, *frames = re.split(r"\[FRAME\d+\]", text(path))
    time = lambda f: (re.search(r"\[DELAY\]\s*(\d+)", f) or [0, "?"])[1]
    mark = lambda f: ("*" if "[ATTACK BOX]" in f else "") + ("" if "[DAMAGE BOX]" in f else "=")
    box = next((re.search(r"\[ATTACK BOX\]\s*([-\d ]+)", f)[1].strip() for f in frames if "[ATTACK BOX]" in f), "")
    loop = "loop " if re.search(r"\[LOOP\]\s*1", head) else ""
    return loop + " ".join(time(f) + mark(f) for f in frames)[:260] + (f"  box {box}" if box else "")


def atk(path):
    if not os.path.isfile(path):
        return "missing"
    t = re.sub(r"\s+", " ", bare(text(path)))
    return re.sub(r"\[(hit info|hit wav|attack enemy|attack type)\][^\[]*(`\[[^`]*`)?[^\[]*(`\[[^`]*`)?[^\[]*", "", t)[:260]


def block(t, tag):
    m = re.search(rf"\[{tag}\](.*?)\[/{tag}\]", t, re.S)
    return m[1] if m else ""


def main():
    monsters, things = table("/monster/monster.usa.lst"), table("/passiveobject/passiveobject.usa.lst")
    for n in map(int, sys.argv[1:]):
        path = f"{PVF}/monster/{monsters[n]}"
        t, folder = text(path), os.path.dirname(path)
        at = lambda f: os.path.normpath(f"{folder}/{f.lower()}")
        ours = f"{PVF}/../../content/remake/monster/{monsters[n][:-4]}.rhai"
        print("=====", n, monsters[n], "PROGRAM" if os.path.isfile(ours) else "", squeeze(bare(block(t, "category"))))
        for tag in ("width", "sight", "warlike", "attack delay", "move speed", "attack speed", "floating height"):
            m = re.search(rf"\[{tag}\]([^\[\n]*)", t)
            print(f"  {tag}: {bare(m[1]).strip()}" if m else "", end="")
        print()
        for tag in ("waiting", "move"):
            m = re.search(rf"\[{tag} motion\]\s*`([^`]*)`", t)
            if m and m[1]:
                print("  ", tag, m[1], ani(at(m[1])))
        kinds = [squeeze(line) for line in block(t, "attack kind").split("\n") if re.match(r"\s*-?\d", line)]
        for i, f in enumerate(re.findall("`([^`]*)`", bare(block(t, "attack motion")))):
            print("   attack", i, f, ani(at(f)) if f else "", "| kind", re.sub(r"\.0+\b", "", kinds[i]) if i < len(kinds) else "-")
        for tag in ("attack info", "etc attack info"):
            for i, f in enumerate(re.findall("`([^`]*)`", bare(block(t, tag)))):
                if f:
                    print("  ", tag, i, f, atk(at(f)))
        for i, f in enumerate(re.findall("`([^`]*)`", bare(block(t, "etc motion")))):
            print("   etc", i, f, ani(at(f)) if f else "")
        for tag in ("int data", "float data", "string data", "attack kind note"):
            if block(t, tag).strip():
                print("  ", tag, squeeze(block(t, tag)))
        numbers = [int(x) for x in re.findall(r"\b\d{2,5}\b", bare(block(t, "int data")))]
        for x in dict.fromkeys(numbers):
            if x in things and things[x].startswith(("monster/", "common/", "throwitem/")):
                print("     ?", x, "thing", things[x])
        near = os.path.basename(folder)
        for x, f in things.items():
            if f.startswith(f"monster/{near}/"):
                print("     near:", x, f)


main()
