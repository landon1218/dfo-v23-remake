"""Objects of a class in short: re/objs.py CLASS [NAME...]: how they move, their animations with
lengths (ms, frames with attack boxes) and their attacks."""
import glob, os, re, sys

ROOT = "re/pvf/passiveobject/"


def read(path):
    try: return open(path, encoding="utf-8", errors="replace").read()
    except OSError: return None


def bare(text): return re.sub(r"//.*", "", text)


def ani(path):
    text = read(path.lower())
    if text is None: return "MISSING"
    text = bare(text)
    frames = re.split(r"\[FRAME\d+\]", text)[1:]
    times = [int(m[1]) if (m := re.search(r"\[DELAY\]\s*(-?\d+)", f)) else 0 for f in frames]
    hits = [i for i, f in enumerate(frames) if "[ATTACK BOX]" in f]
    loop = "loop " if re.search(r"\[LOOP\]\s*1", text) else ""
    span = f"{hits[0]}-{hits[-1]}" if hits else "none"
    return f"{loop}{sum(times)}ms/{len(frames)}f hit {span}"


def attack(path):
    text = read(path.lower())
    return "MISSING" if text is None else " ".join(re.sub(r"\[hit wav\]|`", "", bare(text)).split())[:230]


def show(folder, text):
    out = []
    for tag, body in re.findall(r"^\s*\[([^\]/]+)\]((?:[^\[`]|`[^`]*`)*)", bare(text), re.M):
        files = re.findall(r"`([^`]+)`", body)
        if any(f.lower().endswith(".ani") for f in files):
            out.append(f"  [{tag}] " + "; ".join(f"{i}:{os.path.basename(f)[:-4]} {ani(folder + f)}" for i, f in enumerate(files)))
        elif any(f.lower().endswith(".atk") for f in files):
            out += [f"  [{tag}] {i}:{os.path.basename(f)} {attack(folder + f)}" for i, f in enumerate(files)]
        elif tag not in ("name", "layer", "pass type", "width", "etc motion", "attack info", "etc attack info"):
            out.append(f"  [{tag}] " + " ".join(body.split()))
    return out


if __name__ == "__main__":
    who, names = sys.argv[1], [n.lower() for n in sys.argv[2:]]
    for path in sorted(glob.glob(f"{ROOT}character/{who}/*.obj")):
        name = os.path.basename(path)[:-4]
        if names and name not in names: continue
        lines = show(f"{ROOT}character/{who}/", read(path))
        short = [l for l in lines if not re.match(r"\s*\[(basic motion|floating height|piercing power)\]\s*(0|1000)?\s*$", l)]
        print(f"== {name}\n" + "\n".join(short))
