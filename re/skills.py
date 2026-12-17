#!/usr/bin/env python3
"""The skills of a class: skills.py JOB [all|INDEX...]. JOB is swordman, fighter, gunner, mage, priest or atgunner.
Without more it lists the active ones: number, file, level, kind, name, and whether the remake has them."""
import os, re, sys
ROOT = "re/pvf/skill/"
def read(path): return open(path, encoding="utf-8", errors="replace").read()
names = dict(re.findall(r"^(\w+)>(.*)$", read(ROOT + "skill.usa.str"), re.M))
def load(job):
    out = {}
    for index, path in re.findall(r"(\d+)\s*`([^`]+)`", re.sub(r"//.*", "", read(ROOT + job + "skill.lst"))):
        file = ROOT + path.lower()
        if not os.path.exists(file): continue
        raw = read(file)
        text = re.sub(r"<\d+::(\w+)`?>", lambda m: "`" + names.get(m[1], m[0]).strip() + "`", raw)
        bare = re.sub(r"//.*", "", text)
        tags = {}
        for m in re.finditer(r"^\s*\[([^\]/][^\]]*)\]((?:[^\[`]|`[^`]*`)*)", bare, re.M): tags.setdefault(m[1], " ".join(m[2].split()))
        out[int(index)] = (path, tags, text)
    return out
if __name__ == "__main__":
    job, want = sys.argv[1], sys.argv[2:]
    for index, (path, tags, text) in sorted(load(job).items()):
        if want and want != ["all"]:
            if str(index) in want: print("===", index, path); print(re.sub(r"\n\s*\n+", "\n", text))
            continue
        kind = tags.get("type", "")
        if "passive" in kind and not want: continue
        done = "done" if os.path.exists("content/remake/skill/" + path.lower().replace(".skl", ".rhai")) else ""
        print(index, path.split("/")[-1], "Lv" + tags.get("required level", "?"), kind.strip("`[]"), tags.get("name", "").strip("`"), done, sep="\t")
