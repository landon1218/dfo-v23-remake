"""The original's interface texts: text.py unpack | text.py 0xID... | text.py REGEX"""
import os, re, sys
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out", "dnf.str")
sys.stdout.reconfigure(encoding="utf-8")


def table():
    with open(OUT, encoding="utf-8") as f:
        return {int(k): v for k, v in re.findall(r"^(\d+)>(.*)$", f.read(), re.M)}


if __name__ == "__main__":
    if sys.argv[1] == "unpack":
        import asm
        packed = asm.data[0xEAD498:0xEAD498 + 224556]
        with open(OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(bytes(b ^ 0xBD for b in packed).decode("cp949", errors="replace").replace("\r\n", "\n"))
    for want in sys.argv[1:]:
        for k, v in table().items():
            if int(want, 16) == k if want.startswith("0x") else re.search(want, v, re.I):
                print(hex(k), v)
