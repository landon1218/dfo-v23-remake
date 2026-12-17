#!/usr/bin/env python3
"""Look things up in the decompiled client.

  fn.py show ADDR [MAXCHARS]     print one function
  fn.py callers ADDR             functions whose code mentions FUN_ADDR
  fn.py grep REGEX [LIMIT]       matching lines, with their function
  fn.py str REGEX                strings and the functions that use them
"""
import functools, glob, os, re, sys

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
sys.stdout.reconfigure(encoding="utf-8")


def functions():
    for path in sorted(glob.glob(os.path.join(OUT, "code_*.c"))):
        with open(path, encoding="utf-8") as f:
            for part in f.read().split("// ===== ")[1:]:
                yield part[:8], part


def show(addr, limit=20000):
    addr = addr.lower().removeprefix("0x").zfill(8)
    with open(os.path.join(OUT, f"code_{addr[:4]}.c"), encoding="utf-8") as f:
        for part in f.read().split("// ===== ")[1:]:
            if part.startswith(addr):
                return print(part[: int(limit)])
    print("not found")


def grep(pattern, limit=60):
    rx, left = re.compile(pattern), int(limit)
    for addr, body in functions():
        for line in body.splitlines()[1:]:
            if rx.search(line):
                print(addr, line.strip()[:220])
                left -= 1
                if not left:
                    return


def callers(addr):
    rx = re.compile(r"FUN_" + addr.lower().removeprefix("0x").zfill(8) + r"\b")
    for a, body in functions():
        n = len(rx.findall(body.split("\n", 2)[-1]))
        if n and a != addr:
            print(a, n, body.split("\n", 1)[0])


def strings(pattern):
    rx = re.compile(pattern, re.I)
    with open(os.path.join(OUT, "strings.tsv"), encoding="utf-8") as f:
        for line in f:
            if rx.search(line.split("\t")[1]):
                print(line.rstrip()[:240])


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    {"show": show, "grep": grep, "callers": callers, "str": strings}[sys.argv[1]](*sys.argv[2:])
