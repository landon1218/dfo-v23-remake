#!/usr/bin/env python3
"""Decompiled skill code, short and with names.
  skillcode.py ADDR            a whole function
  skillcode.py ADDR 0x1d ...   only the branches for these states (switch cases and `state == 0x1d`)
Fields of the fighter read as me[0x..]; locked() is a protected number whose place the decompiler lost."""
import contextlib, io, os, re, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fn

SLOTS = {0x38C: "etc_motion", 0xF0: "play", 0x198: "set_attack", 0x64C: "level", 0x67C: "skill", 0x488: "move", 0x494: "speed_source",
         0x10C: "sound", 0x1D0: "power", 0x694: "weapon_sound", 0x2B8: "make", 0x644: "held_way", 0xC0: "facing", 0x620: "weapon",
         0xF8: "add_effect", 0xFC: "drop_effect", 0x94: "x", 0x98: "y", 0x9C: "z", 0x48: "ani", 0x88: "set_pos", 0x8C: "set_pos2",
         0x22C: "set_state", 0x7A8: "is_me", 0x34: "is_player", 0x2C: "is_a", 0x19C: "attack_info", 0x50: "outline", 0x344: "attack_motion",
         0xBC: "set_facing", 0xB8: "turn"}
FUNCS = {"FUN_00402060": "locked", "FUN_00472a60": "Ani", "FUN_004334b0": "path", "FUN_0054ff60": "static", "FUN_00550080": "info",
         "FUN_004caa20": "damage", "FUN_005270f0": "etc_attack", "FUN_00404560": "lock", "FUN_0049c090": "mine", "FUN_00403c50": "alloc",
         "FUN_00a24ce0": "ms_until_frame", "FUN_004ba360": "set_frame", "FUN_004ba0c0": "use_speed", "FUN_00493660": "frames",
         "FUN_00a25c90": "frame_info", "FUN_00a28340": "set_ms", "FUN_00a25900": "scale", "FUN_00b06f00": "now", "FUN_008ae0f0": "rand",
         "FUN_004caa00": "ms", "FUN_00a52aa0": "format", "FUN_00b099b0": "lerp", "FUN_00473f20": "lerpi", "FUN_00c01544": "int",
         "FUN_00550150": "damage2", "FUN_00a28110": "pause", "FUN_00a27f60": "ani_now", "FUN_00a23c90": "ani_refresh"}
CAST = re.compile(r"\((?:undefined\d?|int|float|float10|uint|void|char|byte|bool|short|ushort|code|wchar_t|double|longlong)\s*\**\)(?=[\w(&*\-L])")
LOCAL = r"(?:[a-z]+Var\d+|local_\w+|pvStack_\w+|[a-z]*Stack_\w+)"


def load(addr):
    big = os.path.join(fn.OUT, f"big_{addr.lower().zfill(8)}.c")
    if os.path.exists(big): return open(big, encoding="utf-8").read()
    b = io.StringIO()
    with contextlib.redirect_stdout(b): fn.show(addr, 9999999)
    return b.getvalue()


def number(m):
    v = int(m[0], 16)
    if 0x3A000000 <= v < 0x4B000000 or 0xBA000000 <= v < 0xCB000000:
        f = struct.unpack("<f", struct.pack("<I", v))[0]
        if f == round(f, 3): return f"{f:g}f"
    return str(v - (1 << 32)) if v >= 0xFFFF0000 else str(v) if v < 10 else m[0]


def statements(text):
    body = text[text.index("\n{") + 2:]
    body = re.sub(r"/\*.*?\*/", "", body, flags=re.S)
    out, cur = [], ""
    for line in body.splitlines():
        cur = (cur + " " + line.strip()).strip()
        if not cur: continue
        quotes = cur.count('"') - cur.count('\\"')
        if quotes % 2 == 0 and (cur.endswith((";", "{", "}")) or re.match(r"(case .*|default|LAB_\w+|code_\w+|switchD_\w+):$", cur)):
            out.append(cur); cur = ""
    return out


def clean(s):
    s = re.sub(r"\(\(char\)\((\w+) >> \w+\)\)", r"\1", s)
    for _ in range(3): s = CAST.sub("", s)
    s = re.sub(r"&DAT_000000([0-9a-f]{2})", r"0x\1", s)
    s = s.replace("in_ECX", "me")
    return s


def slots(s):
    def name(m):
        n = int(m[2], 16)
        who = m[1].strip("()")
        return ("" if who == "me" else who + "->") + SLOTS.get(n, f"s{n:x}") + "("
    s = s.replace("(*me)", "*me")
    mine = lambda m: SLOTS.get(int(m[1], 16), f"s{int(m[1], 16):x}") + "("
    for _ in range(4):
        s = re.sub(r"\(\*\*(?:\(code \*\*\))?\((?:iVar\d+|uVar\d+|piVar\d+) \+ (0x[0-9a-f]+|\d+)\)\)\(", mine, s)
        s = re.sub(r"\(\*\*\(code \*\*\)\(\*((?:\w+|\(?\w+\[\w+\]\)?|\w+\([^()]*\))) \+ (0x[0-9a-f]+|\d+)\)\)\(", name, s)
        s = re.sub(r"\(\*\*\(\*((?:\w+|\(?\w+\[\w+\]\)?|\w+\([^()]*\))) \+ (0x[0-9a-f]+|\d+)\)\)\(", name, s)
    return s


def inline(st):
    changed = True
    while changed:
        changed = False
        i = 0
        while i < len(st):
            m = re.match(rf"({LOCAL}) = (.*);$", st[i])
            if not m or len(m[2]) > 400: i += 1; continue
            var, value = m[1], m[2]
            word = re.compile(rf"(?<![\w.]){re.escape(var)}\b(?!\._)")
            if word.search(value): i += 1; continue
            j, found = i + 1, None
            while j < len(st) and j < i + 14:
                if re.match(r"(\}|case |default|LAB_|goto|break)", st[j]) and not st[j].startswith("} while"): break
                if word.search(st[j]):
                    found = j; break
                if st[j].endswith("{"): break
                # Calls must stay in order unless what moves is simple.
                j += 1
            if found is None: i += 1; continue
            n = len(word.findall(st[found]))
            own = re.match(rf"{re.escape(var)} = ", st[found])
            if own:
                n -= 1
                if n == 0:
                    if "(" not in value: del st[i]; changed = True; continue
                    i += 1; continue
            ok = n == 1 and not re.match(r"(do|while|for)\b", st[found])
            if ok and not own:
                # Is the value needed again before it is replaced?
                for k in range(found + 1, min(len(st), found + 400)):
                    if word.search(st[k]):
                        a = re.match(rf"{re.escape(var)} = (.*)$", st[k])
                        ok = bool(a) and not word.search(a[1])
                        break
                    if re.match(r"case ", st[k]): break
            if ok:
                part = st[found]
                head = part[: part.index("= ") + 2] if own else ""
                rest = part[len(head):]
                v = value if re.fullmatch(r'[\w.\[\]"/]+|L".*"|[\w>\-]+\(.*\)', value) else f"({value})"
                st[found] = head + word.sub(lambda _: v, rest, count=1)
                del st[i]; changed = True
            else: i += 1
    return st


def tidy(st):
    st = [clean(s) for s in st]
    drop = re.compile(r"(undefined\d?|int|uint|char|byte|float\d*|void|bool|code|short|ushort|longlong|wchar_t|double)\s+\**\w+( ?\[\w+\])?;$|"
                      r"(int|float\d*|\w+) \(?\*+\w+[^=]*;$|local_(8|10|c|4)(\._\w+)? = (0x[0-9a-f]+|\d+|-1|ExceptionList|CONCAT\w+\(.*\));$|"
                      r"puStack_c = .*|puStack\w* = &LAB.*|ExceptionList = .*|\w+ = &stack.*|return;$")
    st = [s for s in st if not drop.match(s)]
    st = inline(st)
    text = "\n".join(slots(s) for s in st)
    text = re.sub(r"(\w+) = alloc\((\w+)\);\nif \(\1 == (?:0x0|0)\) \{\n(\w+) = (?:0x0|0);\n\}\nelse \{\n((?:[^{}]*\n)??)\3 = (.*);\n\}", r"\4\3 = new \5;", text)
    text = re.sub(r"if \(alloc\((\w+)\) == (?:0x0|0)\) \{\n(\w+) = (?:0x0|0);\n\}\nelse \{\n((?:[^{}]*\n)??)\2 = (.*);\n\}", r"\3\2 = new \4;", text)
    text = re.sub(r"(\w+ = )?FUN_00403c50\((\w+)\);\nif \(\w+ == (?:0x0|0)\) \{\n(\w+) = (?:0x0|0);\n\}\nelse \{\n((?:[^{}]*\n)??)\3 = (.*);\n\}", r"\4\3 = new \5;", text)
    text = re.sub(r"if \(FUN_00403c50\((\w+)\) == (?:0x0|0)\) \{\n(\w+) = (?:0x0|0);\n\}\nelse \{\n((?:[^{}]*\n)??)\2 = (.*);\n\}", r"\3\2 = new \4;", text)
    for old, new in FUNCS.items(): text = text.replace(old + "(", new + "(")
    st = inline(text.split("\n"))
    text = "\n".join(slots(s) for s in st)
    text = re.sub(r'Ani\(path\((L"[^"]*"),1\),\1,1\)', r"Ani(\1)", text)
    text = re.sub(r"\b0x[0-9a-f]+\b", number, text)
    text = text.replace('L"', '"').replace(",-1,0,0)", ")").replace("mine() != '\\0'", "mine()").replace("mine() == '\\0'", "!mine()")
    text = re.sub(r"^(iVar|uVar)\d+ = \*me;\n", "", text, flags=re.M)
    return re.sub(r"\(\(([\w]+\([^()]*\))\)\)", r"(\1)", text)


def show(text):
    depth = 0
    for s in text.split("\n"):
        if s.startswith("}"): depth -= 1
        print("  " * max(depth, 0) + s)
        if s.endswith("{"): depth += 1


def cases(st, want):
    """The statements that belong to the wanted states."""
    out, i = [], 0
    while i < len(st):
        s = clean(st[i])
        m = re.match(r"case (\w+):", s)
        if m and int(m[1], 16) in want:
            depth, k = 0, i
            part = []
            while k < len(st):
                t = clean(st[k])
                if depth == 0 and k > i and (t.startswith(("case ", "default")) and part and re.match(r"(break|goto|return)", part[-1]) or t.startswith("}")): break
                part.append(st[k]); depth += t.endswith("{") - t.startswith("}")
                k += 1
            out += [f"// ---- switch"] + part; i = k; continue
        m = re.search(r"if \(.*== (0x[0-9a-f]+|\d+)\b", s)
        if m and s.endswith("{") and int(m[1], 0) in want and not re.search(r"(0x644|0x620|0xc0)\)\)\(.*==", s):
            depth, k, part = 0, i, []
            while k < len(st):
                t = clean(st[k]); part.append(st[k]); k += 1
                depth += t.endswith("{") - t.startswith("}")
                if depth == 0: break
            out += ["// ---- if"] + st[max(0, i - 2):i] + part; i = k; continue
        i += 1
    return out


if __name__ == "__main__":
    st = statements(load(sys.argv[1]))
    if sys.argv[2:]: st = cases(st, {int(a, 16) for a in sys.argv[2:]})
    show(tidy(st))
