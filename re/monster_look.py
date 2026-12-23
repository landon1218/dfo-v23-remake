"""Draw monsters with their gear: monster_look.py OUT.png [--body ORDER] MOB[+EQU,EQU…][@MOTION:FRAME] …
MOB is a path below monster/, EQU below equipment/monster/, with `=0:3` for the numbers in its pictures. Without +EQU the file's own [equipment] is worn."""
import functools, math, os, re, struct, subprocess, sys
from PIL import Image, ImageDraw
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PVF = os.path.join(ROOT, "re", "pvf")


@functools.lru_cache(None)
def pictures(name):
    raw = subprocess.run([ROOT + "/target/release/examples/frames.exe", name], capture_output=True, cwd=ROOT).stdout
    out, at = {}, 0
    while at < len(raw):
        i, x, y, w, h = struct.unpack_from("<Iiiii", raw, at)
        at += 20
        if w > 0 and h > 0:
            out[i] = (x, y, Image.frombytes("RGBA", (w, h), raw[at : at + w * h * 4]))
        at += w * h * 4
    return out


def text(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return re.sub(r"//.*", "", f.read())


def motion(path, script, which):
    """The .ani of `waiting`, `move`, `attack 0` or `etc 0`."""
    kind, _, n = which.partition(" ")
    if n and kind in ("attack", "etc"):
        block = re.search(rf"\[{kind} motion\](.*?)\[/{kind} motion\]", script, re.S | re.I)
        files = re.findall("`([^`]*)`", block[1]) if block else []
        file = files[int(n)] if int(n) < len(files) else ""
    else:
        found = re.search(rf"\[{which} motion\]\s*`([^`]*)`", script, re.I)
        file = found[1] if found else ""
    file = os.path.normpath(os.path.join(os.path.dirname(path), file.lower()))
    return file if file.endswith(".ani") and os.path.isfile(file) else None


def frame(ani, n):
    parts = re.split(r"\[FRAME\d+\]", text(ani))[1:]
    part = parts[min(n, len(parts) - 1)]
    image = re.search(r"\[IMAGE\]\s*`([^`]*)`\s*(\d+)", part)
    pos = re.search(r"\[IMAGE POS\]\s*(-?\d+)\s+(-?\d+)", part)
    glow = "DODGE" in part.upper()
    return (image[1], int(image[2]), int(pos[1]), int(pos[2]), glow) if image and image[1] else None


def placed(ani, n, x, y, picture):
    """A picture whose corner is at x, y as its frame sizes and turns it: its new corner and itself."""
    parts = re.split(r"\[FRAME\d+\]", text(ani))[1:]
    part = parts[min(n, len(parts) - 1)]
    turn = float((re.search(r"\[IMAGE ROTATE\]\s*(-?[\d.]+)", part) or [0, 0])[1])
    rate = re.search(r"\[IMAGE RATE\]\s*(-?[\d.]+)\s+(-?[\d.]+)", part)
    sx, sy = (float(rate[1]), float(rate[2])) if rate else (1, 1)
    if turn == 0 and (sx, sy) == (1, 1): return x, y, picture
    w, h = picture.size
    c, s = math.cos(turn), math.sin(turn)
    ends = [(sx * (X * c + Y * s), sy * (Y * c - X * s)) for X in (x, x + w) for Y in (y, y + h)]
    left, top = (math.floor(min(e[i] for e in ends)) for i in (0, 1))
    right, bottom = (math.ceil(max(e[i] for e in ends)) for i in (0, 1))
    # From each place on the new picture back to the one it shows.
    a, b, d, e = c / sx, -s / sy, s / sx, c / sy
    size = (max(1, right - left), max(1, bottom - top))
    turned = picture.transform(size, Image.AFFINE, (a, b, a * left + b * top - x, d, e, d * left + e * top - y), Image.BILINEAR)
    return left, top, turned


def layers(spec, body):
    spec, _, which = spec.partition("@")
    which, _, n = (which or "waiting:0").partition(":")
    mob, plus, gear = spec.partition("+")
    path = os.path.join(PVF, "monster", mob)
    script = text(path)
    out = [(body, path, script, [])]
    if plus:
        gear = [g.partition("=") for g in gear.split(",") if g]
        files = [(os.path.join(PVF, "equipment", "monster", g), [int(n) for n in v.split(":") if n]) for g, _, v in gear]
    else:
        block = re.search(r"\[equipment\](.*?)\[/equipment\]", script, re.S | re.I)
        files = [(os.path.join(PVF, "equipment", f.lower()), []) for f in re.findall("`([^`]+)`", block[1])] if block else []
    for f, numbers in files:
        t = text(f)
        own = re.search(r"\[variation\]\s*([\d \t]+)", t, re.I)
        numbers = numbers or ([int(v) for v in own[1].split()] if own else [])
        out.append((int(re.search(r"\[LAYER\]\s*(-?\d+)", t, re.I)[1]), f, t, numbers))
    out.sort(key=lambda l: l[0])
    return [(frame(a, int(n or 0)), v) for _, p, t, v in out if (a := motion(p, t, which))]


def main():
    args, body = sys.argv[1:], 0
    out = args.pop(0)
    if args[0] == "--body":
        body, args = int(args[1]), args[2:]
    W, H = 330, 330
    columns = min(4, len(args))
    sheet = Image.new("RGB", (W * columns, H * ((len(args) + columns - 1) // columns)), (90, 90, 110))
    draw = ImageDraw.Draw(sheet)
    for i, spec in enumerate(args):
        cell = Image.new("RGBA", (W, H), (90, 90, 110, 255))
        for part, numbers in layers(spec, body):
            if not part: continue
            name, n, x, y, glow = part
            left = list(numbers)
            fill = lambda m: str(left.pop(0) if left else 0).zfill(int(m[1]))
            found = pictures(re.sub(r"%0?(\d)d", fill, name.lower().replace("\\", "/"))).get(n)
            if not found: continue
            ox, oy, picture = found
            layer = Image.new("RGBA", (W, H))
            layer.paste(picture, (W // 2 + x + ox, H - 50 + y + oy))
            if glow:
                layer.putalpha(layer.convert("L"))
            cell = Image.alpha_composite(cell, layer)
        at = (i % columns * W, i // columns * H)
        sheet.paste(cell.convert("RGB"), at)
        draw.text((at[0] + 3, at[1] + 3), re.sub(r"\+(.*?)(@|$)", lambda m: " " + re.sub(r"\w+/|\.equ", "", m[1])[:40] + m[2], spec), fill=(255, 255, 160))
    sheet.save(out)


if __name__ == "__main__":
    main()
