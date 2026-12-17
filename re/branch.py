#!/usr/bin/env python3
"""What a long `else if (tag == ...)` chain does for one tag.

  branch.py ADDR TAG [LINES]    the code that runs when TAG is read
"""
import os, re, sys

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
sys.stdout.reconfigure(encoding="utf-8")


def code(addr):
    with open(os.path.join(OUT, f"code_{addr[:4]}.c"), encoding="utf-8") as f:
        for part in f.read().split("// ===== ")[1:]:
            if part.startswith(addr):
                return part


addr, tag = sys.argv[1], sys.argv[2]
text, most = code(addr), int(sys.argv[3]) if len(sys.argv) > 3 else 20
for hit in re.finditer(re.escape(f'L"{tag}"'), text):
    # The failed case opens a block; what follows its end is the code we want.
    at = text.find("{", hit.end())
    depth = 0
    for i in range(at, len(text)):
        depth += {"{": 1, "}": -1}.get(text[i], 0)
        if depth == 0:
            print(f"--- {tag}")
            print("\n".join(l.strip() for l in text[i + 1 :].split("\n")[: most]))
            break
