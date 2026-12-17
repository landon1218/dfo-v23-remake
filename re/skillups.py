"""How items change skills: every kind of `[skill data up]` and `[skill levelup]` there is."""
import collections, glob, re
kinds, levelups, where = collections.Counter(), collections.Counter(), {}
for f in glob.glob("re/pvf/equipment/**/*.equ", recursive=True) + glob.glob("re/pvf/stackable/**/*.stk", recursive=True):
    t = re.sub(r"//.*", "", open(f, encoding="utf-8", errors="replace").read())
    for block in re.findall(r"\[skill data up\](.*?)\[/skill data up\]", t, re.S):
        for m in re.findall(r"`\[([^\]]+)\]`\s*(-?\d+)\s*`\[([^\]]+)\]`\s*`\[([^\]]+)\]`\s*(-?\d+)\s*`([^`]+)`\s*(-?[\d.]+)", block):
            kinds[(m[2], m[3], m[5])] += 1; where.setdefault((m[2], m[3], m[5]), (f, m))
    for block in re.findall(r"\[skill levelup\](.*?)\[/skill levelup\]", t, re.S):
        m = re.findall(r"`\[([^\]]+)\]`\s*(-?\d+)\s+(-?\d+)", block)
        levelups[len(m)] += 1
        if not m: where["?"] = (f, block[:80])
for k, n in kinds.most_common(): print(n, k, where[k][1], where[k][0][-50:])
print(levelups.most_common(8), where.get("?"))
