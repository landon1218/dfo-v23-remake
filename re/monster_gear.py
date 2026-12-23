"""Pieces of monsters' looks: those that name their `[equipment]`, and equipment/monster files that no monster names."""
import os, re, sys
sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pvf")
read = lambda p: re.sub(r"//.*", "", open(os.path.join(ROOT, p), encoding="utf-8", errors="replace").read())
used = {}
for where, _, files in os.walk(os.path.join(ROOT, "monster")):
    for f in files:
        if f.endswith(".mob"):
            path = os.path.relpath(os.path.join(where, f), ROOT).replace("\\", "/")
            block = re.search(r"\[equipment\](.*?)\[/equipment\]", read(path), re.S | re.I)
            for item in re.findall(r"`([^`]+)`", block[1]) if block else []:
                used.setdefault("equipment/" + item.lower().replace("\\", "/"), []).append(path)
for where, _, files in os.walk(os.path.join(ROOT, "equipment/monster")):
    for f in sorted(files):
        path = os.path.relpath(os.path.join(where, f), ROOT).replace("\\", "/")
        if f.endswith(".equ") and path not in used:
            text = read(path)
            print(path, re.findall(r"\[(?:animation job|equipment type)\]\s*`([^`]*)`", text)[:3])
