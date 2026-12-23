#!/usr/bin/env bash
# look.sh OUT ROOM...: pictures of rooms (a dungeon's number for its boss room, or dungeon:map), as sheets OUT/sheet_NN.png with
# a room a row. PORT, LIMIT, SEED as for play.sh; SECONDS_EACH: how long in each room; DIFF: difficulty; EXTRA: a folder of game
# files on top, such as one from stage.py.
cd "$(dirname "$0")/.."
out=$1; shift
rm -rf "$out/files"; mkdir -p "$out/files"
full() { (cd "$1" && (pwd -W 2>/dev/null || pwd)); }
files=$(full "$out/files")
python re/look.py "$files" "$@" > "$out/rooms.txt" || exit 1
cat "$out/rooms.txt"
[ -n "${EXTRA:-}" ] && cp -r "$EXTRA"/* "$out/files/"
cp -rn content/* "$out/files/"
SEED=${SEED:-'{"job":0,"exp":90000000,"town":1,"area":1,"grown":{"hp max":60000},"worn":{"weapon":{"index":27105,"count":1,"wear":0,"upgrade":0}}}'} \
MORE="$files" LINES_SHOWN=${LINES_SHOWN:-12} bash re/play.sh "$out" Hero --content "$files" --look "$(grep -c '^9' "$out/rooms.txt")" \
    --seconds "${SECONDS_EACH:-6}" --difficulty "${DIFF:-0}" | cut -c1-300
python - "$(full "$out")" <<'PY'
import glob, sys
from PIL import Image, ImageDraw
out = sys.argv[1]
rooms = [l.strip() for l in open(out + '/rooms.txt', encoding='utf-8') if l.startswith('9')]
have = [i for i in range(len(rooms)) if glob.glob(f'{out}/look{i:02d}_*.png')]
for at in range(0, len(have), 4):
    page = Image.new('RGB', (1600, 4 * 312))
    for k, i in enumerate(have[at:at + 4]):
        files = sorted(glob.glob(f'{out}/look{i:02d}_*.png'))
        for j, f in enumerate(files[1::2][:4]): page.paste(Image.open(f).convert('RGB').resize((400, 300)), (j * 400, k * 312 + 12))
        ImageDraw.Draw(page).text((4, k * 312), rooms[i], fill='yellow')
    page.save(f'{out}/sheet_{at // 4:02d}.png')
print(len(have), 'rooms of', len(rooms))
PY
