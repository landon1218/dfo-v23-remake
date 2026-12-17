"""What the code of an object made by a skill does: re/objcode.py INDEX... (decimal).
Shows its constructor and every virtual function that differs from the plain object's, in short."""
import collections, contextlib, io, os, re, struct, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import asm, fn

CODE = range(0x401000, 0xC90000)
word = lambda va: struct.unpack_from("<I", asm.data, va - asm.BASE)[0]
factory = open(os.path.join(HERE, "out", "code_005e.c"), encoding="utf-8").read()
factory = factory[factory.index("FUN_005e8500("):]


def source(addr):
    b = io.StringIO()
    with contextlib.redirect_stdout(b): fn.show(addr, 999999)
    return b.getvalue()


def makers():
    """Index to constructor."""
    found, now = {}, []
    for line in factory.split("\n"):
        if m := re.search(r"case (0x[0-9a-f]+):", line): now.append(int(m[1], 16))
        elif m := re.search(r"if \(param_1 == (0x[0-9a-f]+)\)", line): now = [int(m[1], 16)]
        elif m := re.search(r"\((0x[0-9a-f]+) < param_1\) && \(param_1 < (0x[0-9a-f]+)\)", line): now = list(range(int(m[1], 16) + 1, int(m[2], 16)))
        elif m := re.search(r"= FUN_([0-9a-f]{8})\((param_1|0x[0-9a-f]+),param_2", line):
            for i in now: found.setdefault(i, m[1])
            now = []
    return found


def table(ctor):
    found = re.findall(r"in_ECX = &PTR_\w*_([0-9a-f]{8})", source(ctor))
    return int(found[-1], 16) if found else None


def slots(va):
    out = []
    while word(va + 4 * len(out)) in CODE and len(out) < 400: out.append(word(va + 4 * len(out)))
    return out


def short(addr):
    run = subprocess.run([sys.executable, os.path.join(HERE, "skillcode.py"), addr], capture_output=True, text=True, encoding="utf-8")
    kept = [l.strip() for l in run.stdout.split("\n") if not re.match(r"^\s*(\}|\{|break;|LAB_\w+:)?\s*$", l)]
    return re.sub(r"\s+", " ", " ".join(kept))


if __name__ == "__main__":
    known = makers()
    tables = {i: table(c) for i, c in known.items() if 20000 <= i < 25000}
    counts = collections.defaultdict(collections.Counter)
    for va in set(filter(None, tables.values())):
        for n, f in enumerate(slots(va)): counts[n][f] += 1
    for index in map(int, sys.argv[1:]):
        va = tables.get(index)
        print(f"=== {index} constructor {known.get(index)} table {va and hex(va)}")
        if index in known: print("ctor:", short(known[index])[:900])
        if not va: continue
        for n, f in enumerate(slots(va)):
            if counts[n][f] <= 3 and counts[n].most_common(1)[0][1] > 3 or counts[n][f] == 1 and n < 60:
                text = short(f"{f:08x}")
                # Protected numbers are written through a table; only what goes in matters.
                text = re.sub(r"puVar\d+ = \(\*\(DAT_012101d8 \+ 0x4[48]\) \+ me\[(0x\w+)\] \* 4\); \*puVar\d+ = puVar\d+ \^ DAT_012101dc \^ ", r"@\1 = ", text)
                text = re.sub(r"(@\w+ = [^;]+;) \1", r"\1", text)
                if len(text) > 60: print(f"s{n * 4:x} {f:08x}: {text[:3500]}")
