"""The usable items: items.py TAG... prints those tags of every item that has one of them; items.py =INDEX the whole file."""
import os, re, sys
ROOT = "re/pvf/stackable/"
text = re.sub(r"//.*", "", open(ROOT + "stackable.usa.lst", encoding="utf-8", errors="replace").read())
names = open("re/pvf/stackable/stackable.usa.str", encoding="utf-8", errors="replace").read() if os.path.exists("re/pvf/stackable/stackable.usa.str") else ""
names = dict(re.findall(r"^(\w+)>(.*)$", names, re.M))
for index, path in re.findall(r"(\d+)\s*`([^`]+)`", text):
    body = open(ROOT + path.lower(), encoding="utf-8", errors="replace").read()
    body = re.sub(r"<\d+::(\w+)>", lambda m: "`" + names.get(m[1], m[0]).strip() + "`", body)
    if "=" + index in sys.argv[1:]:
        print("===", index, path); print(re.sub(r"\n\s*\n+", "\n", body)); continue
    body = re.sub(r"//.*", "", body)
    tags = {m[1]: " ".join(m[2].split()) for m in re.finditer(r"^\s*\[([^\]]+)\]((?:[^\[`]|`[^`]*`)*)", body, re.M)}
    if any(t in tags for t in sys.argv[1:]):
        print(index, path, tags.get("name", "")[:40], "|", tags.get("stackable type", ""), "|", "; ".join(f"{t}: {tags[t]}" for t in sys.argv[1:] if t in tags)[:170])
