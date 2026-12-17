"""A class's numbered motions and attacks in short: re/moves.py CLASS.
Motions: ms/frames, frames with attack boxes. Attacks: what differs from a plain weapon blow."""
import re, sys
from objs import ani, attack, bare, read

who = sys.argv[1]
root = f"re/pvf/character/{who}/"
text = bare(read(f"{root}{who}.chr"))


def files(tag):
    m = re.search(rf"\[{tag}\]((?:[^\[`]|`[^`]*`)*)", text)
    return re.findall(r"`([^`]*)`", m[1]) if m else []


short = [("[attack type] ", ""), ("[weapon damage apply] 1", "W"), ("[attack enemy] 1 ", ""), ("[elemental property] ", ""),
         ("[no element] ", ""), ("[damage reaction] ", ""), ("[push aside]", "push"), ("[lift up]", "lift"),
         ("[attack direction]", ""), ("[hit info]", ""), (" element]", "]")]
for tag in ("etc motion", "etc attack info"):
    print(f"[{tag}]")
    for i, f in enumerate(files(tag)):
        if not f: continue
        line = ani(root + f) if tag == "etc motion" else attack(root + f)
        for a, b in short: line = line.replace(a, b)
        print(f"{i} {f.split('/')[-1][:-4]} {' '.join(line.split())[:130]}")
