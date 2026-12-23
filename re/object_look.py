"""Draw animations of map objects side by side, each over a cross at its place: object_look.py OUT.png FILE.ani[:FRAME][+FILE.ani[:FRAME]…] …
Files are paths below re/pvf/passiveobject/mapobject/ (or whole ones below re/pvf/ with a leading /). Those joined by + lie on top of each other."""
import os, sys
from PIL import Image, ImageDraw
import monster_look as look

W, H = 330, 360
args = sys.argv[1:]
out = args.pop(0)
columns = min(5, len(args))
sheet = Image.new("RGB", (W * columns, H * ((len(args) + columns - 1) // columns)), (90, 90, 110))
draw = ImageDraw.Draw(sheet)
for i, spec in enumerate(args):
    x0, y0 = W * (i % columns), H * (i // columns)
    cx, cy = x0 + W // 2, y0 + H - 90
    tile = Image.new("RGBA", (W, H))
    for one in spec.split("+"):
        file, _, n = one.partition(":")
        path = os.path.join(look.PVF, file[1:] if file.startswith("/") else "passiveobject/mapobject/" + file)
        f = look.frame(path, int(n or 0))
        if not f: continue
        name, number, x, y, _ = f
        px, py, image = look.pictures(name).get(number, (0, 0, None))
        if not image: continue
        x, y, image = look.placed(path, int(n or 0), x + px, y + py, image)
        full = Image.new("RGBA", (W, H))
        full.paste(image, (W // 2 + x, H - 90 + y))
        tile = Image.alpha_composite(tile, full)
    sheet.paste(tile, (x0, y0), tile)
    draw.line([(cx - 8, cy), (cx + 8, cy)], fill=(255, 0, 0)); draw.line([(cx, cy - 8), (cx, cy + 8)], fill=(255, 0, 0))
    draw.text((x0 + 4, y0 + 4), spec.split("/")[-1][:44], fill=(255, 255, 255))
sheet.save(out)
