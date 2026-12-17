#!/usr/bin/env python3
"""Quests of the original as text: quest.py NUMBER…"""
import functools, pathlib, re, sys

ROOT = pathlib.Path(__file__).parent / "pvf/quest"


@functools.cache
def texts():
    found = {}
    raw = (ROOT / "quest.usa.str").read_bytes().decode("utf-8", errors="ignore")
    for line in raw.splitlines():
        key, gt, text = line.partition(">")
        if gt:
            found[key.strip().lower()] = text.strip()
    return found


@functools.cache
def files():
    lst = (ROOT / "quest.usa.lst").read_text(encoding="utf-8", errors="ignore")
    return {int(n): f for n, f in re.findall(r"^\s*(\d+)\s+`([^`]+)`", lst, re.M)}


def script(number):
    raw = (ROOT / files()[number].lower()).read_text(encoding="utf-8", errors="ignore")
    raw = re.sub(r"//.*", "", raw)
    return re.sub(r"<11::([^>`]+)>", lambda m: '"' + texts().get(m[1].strip().lower(), "?" + m[1]) + '"', raw)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    for n in map(int, sys.argv[1:]):
        print(f"=== {n} {files()[n]}")
        print(re.sub(r"\n\s*\n+", "\n", script(n)))
