"""All files of a kind in one, for quick searches: re/gather.py FOLDER ENDING OUT (comments left out)."""
import glob, re, sys
folder, ending, out = sys.argv[1:]
with open(out, "w", encoding="utf-8") as o:
    for f in glob.glob(f"re/pvf/{folder}/**/*.{ending}", recursive=True):
        t = re.sub(r"//.*", "", open(f, encoding="utf-8", errors="replace").read())
        o.write(f"@@ {f[7:]}\n" + re.sub(r"\n\s*\n+", "\n", t) + "\n")
