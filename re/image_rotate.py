"""How `[IMAGE ROTATE]` turns a picture: for every turned frame that has a box, how well the picture, turned in each way, covers
that box (1 is wholly). Prints the mean for either direction, about the animation's origin or about the picture's own middle."""
import collections, math, os, re
import monster_look as look

NUMBERS = r"\s+".join([r"(-?[\d.]+)"] * 6)
WAYS = [(sign, about) for sign in (1, -1) for about in ("origin", "middle")]


def pair(tag, part, default):
    found = re.search(rf"\[{tag}\]\s*(-?[\d.]+)\s+(-?[\d.]+)", part)
    return (float(found[1]), float(found[2])) if found else default


def turned_frames():
    for folder in ("monster", "passiveobject", "character"):
        for at, _, files in os.walk(os.path.join(look.PVF, folder)):
            for file in files:
                if not file.endswith(".ani"): continue
                script = look.text(os.path.join(at, file))
                if "IMAGE ROTATE" not in script or "BOX" not in script: continue
                for part in re.split(r"\[FRAME\d+\]", script)[1:]:
                    turn = re.search(r"IMAGE ROTATE\]\s*(-?[\d.]+)", part)
                    image = re.search(r"\[IMAGE\]\s*`([^`%]+)`\s*(\d+)", part)
                    box = re.search(r"\[(?:DAMAGE|ATTACK) BOX\]\s*" + NUMBERS, part)
                    if turn and image and box and abs(math.sin(float(turn[1]))) > 0.35:
                        yield float(turn[1]), image[1].lower(), int(image[2]), pair("IMAGE POS", part, (0, 0)), pair("IMAGE RATE", part, (1, 1)), [float(n) for n in box.groups()]
                        break


def covers(turn, sign, about, picture, pos, rate, box):
    x, y, image = picture
    w, h = image.size
    left, top = pos[0] + x, pos[1] + y
    ox, oy = (left + w / 2, top + h / 2) if about == "middle" else (0, 0)
    c, s = math.cos(sign * turn), math.sin(sign * turn)
    corners = [(left + u - ox, top + v - oy) for u in (0, w) for v in (0, h)]
    xs, ys = zip(*[((X * c - Y * s + ox) * rate[0], (X * s + Y * c + oy) * rate[1]) for X, Y in corners])
    a, b = (min(xs), min(ys), max(xs), max(ys)), (box[0], -box[2] - box[5], box[0] + box[3], -box[2])
    area = lambda q: max(1, (q[2] - q[0]) * (q[3] - q[1]))
    both = max(0, min(a[2], b[2]) - max(a[0], b[0])) * max(0, min(a[3], b[3]) - max(a[1], b[1]))
    return both / (area(a) + area(b) - both)


def main():
    seen, sums, n = collections.Counter(), collections.Counter(), 0
    for turn, image, frame, pos, rate, box in turned_frames():
        seen[image] += 1
        if seen[image] > 2: continue
        picture = look.pictures(image).get(frame)
        if not picture: continue
        n += 1
        for sign, about in WAYS:
            sums[sign, about] += covers(turn, sign, about, picture, pos, rate, box)
    print(n, "frames")
    for sign, about in WAYS:
        print("with" if sign > 0 else "against", "the clock about the", about, round(sums[sign, about] / max(1, n), 3))


if __name__ == "__main__":
    main()
