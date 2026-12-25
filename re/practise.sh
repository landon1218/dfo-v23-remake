#!/usr/bin/env bash
# Pictures of skills at work: practise.sh OUT_DIR JOB SKILLS WEAPON_KIND
# WEAPON_KIND is the folder of the weapon, such as katana, hsword, knuckle, revolver, staff, cross.
# SKILLS as the client's --practise takes them. Four skills go to a page, OUT_DIR/page_NN.png.
# PICTURES is how many to take of each, 0.12 s apart; 16 of them are shown.
set -u
cd "$(dirname "$0")/.."
out=$1; job=$2; list=$3; kind=$4
seed=$(python - "$job" "$kind" "${GROW:-0}" <<'PY'
import json, re, sys
paths = open("re/pvf/equipment/equipment.lst", encoding="utf-8", errors="replace").read()
best = (0, 0)
for index, path in re.findall(r"(\d+)\s+`([^`]+)`", paths):
    if f"/weapon/{sys.argv[2]}/" in path.lower():
        try: text = open("re/pvf/equipment/" + path.lower(), encoding="utf-8", errors="replace").read()
        except OSError: continue
        level = re.search(r"\[minimum level\]\s+(\d+)", text)
        if level and int(level[1]) <= 40: best = max(best, (int(level[1]), int(index)))
skills = {str(n): 10 for n in range(1, 168)} | {str(n): 1 for n in range(169, 191)}
print(json.dumps({"job": int(sys.argv[1]), "grow_type": int(sys.argv[3] or 0), "exp": 30000000, "gold": 900000, "bag": [[3037, 500]], "grown": {"mp max": 90000}, "skills": skills, "worn": {"weapon": best[1]}}))
PY
)
SEED=$seed LINES_SHOWN=${LINES_SHOWN:-12} bash re/play.sh "$out" Practice --job "$job" --practise "$list" --pictures "${PICTURES:-16}"
python - "$out" <<'PY'
import glob, os, sys
from PIL import Image, ImageDraw
out = sys.argv[1]
# Four skills to a page, each with two rows of eight pictures of the middle of the screen.
firsts = sorted(glob.glob(f"{out}/skill*_00.png"))
for at in range(0, len(firsts), 4):
    page = Image.new("RGB", (1600, 1240))
    for k, first in enumerate(firsts[at:at + 4]):
        files = sorted(glob.glob(first.replace("_00", "_*")))
        files = files[::max(1, len(files) // 16)][:16]
        for i, f in enumerate(files):
            small = Image.open(f).convert("RGB").resize((200, 147))
            page.paste(small, (i % 8 * 200, k * 310 + i // 8 * 149 + 12))
        ImageDraw.Draw(page).text((4, k * 310), os.path.basename(first)[5:8], fill="yellow")
    page.save(f"{out}/page_{at // 4:02d}.png")
print(len(firsts), "skills")
PY
