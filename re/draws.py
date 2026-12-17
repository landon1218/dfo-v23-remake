"""Print a drawing function with its sprite calls folded into one line each.
Usage: draws.py ADDR [ADDR...]   `draw(x, y, frame, scale x, scale y, turn, colour)`"""
import re, struct, subprocess, sys

def floats(text):
    def one(m):
        n = int(m.group(0), 16)
        f = struct.unpack("<f", struct.pack("<I", n))[0]
        return f"{f:g}f" if 0.001 < abs(f) < 1e7 else m.group(0)
    return re.sub(r"0x[34b-c][0-9a-f]{7}\b", one, text)

for addr in sys.argv[1:]:
    body = subprocess.run([sys.executable, "re/fn.py", "show", addr, "1000000"], capture_output=True, text=True, encoding="utf-8").stdout
    known, out = {}, []
    for line in body.replace(",\n", ",").splitlines():
        line = floats(re.sub(r",\s+", ",", line))
        if re.match(r"\s+(undefined|int|uint|float|char|bool)\S* \S+;$", line) or not line.strip():
            continue
        m = re.match(r"\s*([ui]Var\d+|uStack_\w+|local_\w+) = ([^;]*);$", line)
        if m:
            value = m.group(2)
            for name, old in known.items():
                value = re.sub(rf"\b{name}\b", lambda _: old, value) if len(value) < 160 and len(old) < 80 else value
            known[m.group(1)] = value
            if re.search(r"00af23d0|^\(?-?(0x)?[0-9a-f.]+f?$|4f800000|^4\.29497e\+09f$", m.group(2)):
                continue
        if "00b0dfc0" in line:
            for name, old in known.items():
                line = re.sub(rf"\b{name}\b", lambda _: old, line) if len(line) < 400 else line
            line = line.replace("FUN_00b0dfc0", "draw").replace("FUN_00af23d0", "frame")
        out.append(line)
    text = "\n".join(out)
    text = re.sub(r"FUN_00b06f00\(\)", "now()", text)
    text = re.sub(r"FUN_00b099b0", "lerp", text).replace("FUN_00c01544()", "int()").replace(",0x4f800000,0x4f800000", "").replace(" << 0x18 | 0xffffff", " alpha")
    print(text)
