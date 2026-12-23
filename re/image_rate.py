"""How `[IMAGE RATE]` places a picture: a monster's feet must be on the ground whatever its size.

Prints how far below the ground the lowest edge of scaled monsters' standing pictures comes under three rules.
"""
import glob, os, re, statistics, struct, subprocess, sys
from functools import lru_cache

EXE = os.path.abspath('target/release/examples/frames.exe')
FRAME = re.compile(r'\[IMAGE\]\s*`([^`]+)`\s*(\d+)\s*\[IMAGE POS\]\s*(-?[\d.]+)\s+(-?[\d.]+)\s*\[IMAGE RATE\]\s*([-\d.]+)\s+([-\d.]+)')


@lru_cache(None)
def frames(name):
    raw = subprocess.run([EXE, name.lower()], capture_output=True).stdout
    found, at = {}, 0
    while at < len(raw):
        i, x, y, w, h = struct.unpack_from('<Iiiii', raw, at)
        pixels = raw[at + 20:at + 20 + w * h * 4]
        # The lowest row that shows anything.
        rows = [r for r in range(h) if any(pixels[r * w * 4 + 3:(r + 1) * w * 4:4])]
        if rows:
            found[i] = (x, y, w, h, rows[-1] + 1)
        at += 20 + w * h * 4
    return found


def main():
    sys.stdout.reconfigure(encoding='utf-8')
    rules = {'corner': [], 'origin': [], 'middle': []}
    plain = []
    for file in glob.glob('re/pvf/monster/**/*.ani', recursive=True):
        if not re.search(r'(stay|stand|waiting)\w*\.ani$', file, re.I):
            continue
        m = FRAME.search(open(file, encoding='utf-8', errors='replace').read())
        if not m or '%' in m[1]:
            continue
        rate = float(m[6])
        if rate == 1 and len(plain) >= 60 or rate <= 0:
            continue
        got = frames(m[1]).get(int(m[2]))
        if not got:
            continue
        x, y, w, h, low = got
        pos = float(m[4])
        if rate == 1:
            plain.append(pos + y + low)
            continue
        row = (pos + (y + low) * rate, (pos + y + low) * rate, pos + y + h / 2 + (low - h / 2) * rate)
        for rule, value in zip(rules.values(), row):
            rule.append(value)
        print(f'{rate:5.2f} ' + ' '.join(f'{v:7.1f}' for v in row), file[len('re/pvf/monster/'):])
    print('unscaled: median', statistics.median(plain))
    for name, values in rules.items():
        print(f'{name}: {len(values)}, median {statistics.median(values):.1f}, off by more than 15 px: {sum(abs(v - statistics.median(plain)) > 15 for v in values)}')


main()
