"""Everything a class's code does in one state, in short: re/state.py CLASS STATE...

CLASS: slayer, fighter, gunner, mage, priest. The long functions are made short by re/skillcode.py
and kept in re/out/CLASS_PART.txt."""
import os, re, subprocess, sys

PARTS = {
    "slayer": "007307b0 00726150 007220b0 007240b0 00721120 00724b80",
    "fighter": "006a72a0 0069d4f0 006988d0 00699940 0069c8f0 0069cb50",
    "gunner": "006c3fb0 006cfc30 006cf8f0 006c0a00 006c1390 006c3540",
    "mage": "006f3e90 006ebc60 006e60a0 006e8580 006e0d50 006eac40",
    "priest": "00712390 0070d7d0 0070a500 0070a210 00708870 0070b410",
}
NAMES = ["start", "frame", "15c", "254", "25c", "29c"]
HERE = os.path.dirname(os.path.abspath(__file__))


def text(who, part):
    path = os.path.join(HERE, "out", f"{who}_{NAMES[part]}.txt")
    if not os.path.exists(path):
        code = [sys.executable, os.path.join(HERE, "skillcode.py"), PARTS[who].split()[part]]
        out = subprocess.run(code, capture_output=True, text=True, encoding="utf-8").stdout
        open(path, "w", encoding="utf-8").write(out)
    return open(path, encoding="utf-8").read().split("\n")


def depth(line):
    return len(line) - len(line.lstrip())


def short(lines):
    kept = [l.strip() for l in lines if not re.match(r"^\s*(\}|\{|break;)?\s*$", l)]
    return re.sub(r"\s+", " ", " ".join(kept))


who, states = sys.argv[1], sys.argv[2:]
for state in states:
    print(f"=== {state}")
    for part in range(6):
        lines = text(who, part)
        for i, line in enumerate(lines):
            if not re.search(rf"\b(case|==) {state}\b", line):
                continue
            if "case" in line:
                end = i + 1
                # A block that closes at the case's own depth only counts if it closes the switch.
                open_ = 0
                while end < len(lines):
                    l = lines[end]
                    if open_ <= 0 and re.match(r"\s*(case|default)\b", l) and depth(l) <= depth(line):
                        break
                    open_ += l.count("{") - l.count("}")
                    if open_ < 0:
                        break
                    end += 1
                # Cases that share their code.
                while end < len(lines) and end == i + 1 and "case" in lines[end]:
                    i, end = end, end + 2
            else:
                end = i + 1
                while end < len(lines) and depth(lines[end]) > depth(line):
                    end += 1
            print(f"{NAMES[part]}:{i + 1} {short(lines[i:end])}")
