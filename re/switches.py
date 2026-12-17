"""List decompiled functions with many switch cases: switches.py MIN_CASES [LOW HIGH]"""
import glob, os, re, sys

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
least, low, high = int(sys.argv[1]), *(int(a, 16) for a in (sys.argv[2:] or ["0", "ffffffff"]))
for path in sorted(glob.glob(os.path.join(out, "code_*.c"))):
    for part in open(path, encoding="utf-8").read().split("// ===== ")[1:]:
        cases = len(re.findall(r"\n\s+case ", part))
        if cases >= least and low <= int(part[:8], 16) <= high:
            print(part[:8], cases, len(part))
