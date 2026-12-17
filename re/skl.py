"""The numbers of skills with the original's remarks, as briefly as possible: re/skl.py JOB INDEX..."""
import re, sys
from skills import load

job, want = sys.argv[1], sys.argv[2:]
skills = load(job)
for index in map(int, want):
    path, tags, text = skills[index]
    dungeon = re.search(r"\[dungeon\](.*?)\[/dungeon\]", text, re.S)
    body = dungeon[1] if dungeon else text
    one = lambda s: " ".join(s.split())
    known = ["type", "maximum level", "consume MP", "cool time", "casting time", "consume item", "auto cooltime apply",
             "pre required skill", "executable states", "weapon effect type"]
    facts = " ".join(f"[{k}]{one(tags[k])}" for k in known if tags.get(k))
    print(f"=== {index} {path.split('/')[-1]} {tags.get('name', '')} {facts}")
    print("  ", one(tags.get("basic explain", tags.get("explain", "")))[:300])
    for tag in ("static data", "level info"):
        m = re.search(rf"\[{tag}\](.*?)\[/{tag}\]", body, re.S)
        if not m: continue
        lines = [l.strip() for l in m[1].split("\n") if l.strip()]
        if tag == "static data":
            print("   static:", "; ".join(one(l.replace("//", "= ")) for l in lines)[:900])
        else:
            rows = [one(l) for l in lines if re.match(r"-?\d", l)]
            notes = " ".join(l.lstrip("/ ") for l in lines if l.startswith("//"))
            print("   levels:", one(notes)[:700], "|", " ... ".join([rows[0], rows[1]] + rows[-1:]) if len(rows) > 2 else rows)
