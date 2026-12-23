"""look.py OUT ROOM...: a folder of game files in which every ROOM (dungeon:map, by number, or dungeon alone for its
boss) is a dungeon of its own at the first gate, numbered from 9001. Prints them."""
import glob, os, re, sys
rd = lambda p: open(p, encoding='utf-8', errors='replace').read().replace('\r', '')
out, rooms = sys.argv[1], sys.argv[2:]
pvf = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'pvf').replace('\\', '/') + '/'
sys.stdout.reconfigure(encoding='utf-8')
listed = lambda kind, name: dict((int(a), b) for a, b in re.findall(r'(?m)^\s*(\d+)\s+`([^`]*)`', rd(f'{pvf}{kind}/{name}')))
maps, dungeons = listed('map', 'map.usa.lst'), listed('dungeon', 'dungeon.usa.lst')
def boss_map(d):
    t = re.sub(r'//.*', '', rd(f'{pvf}dungeon/{dungeons[d].lower()}'))
    m = re.search(r'\[boss map specification\]\s*\d+\s+\d+\s+(\d+)', t)
    if m: return int(m[1])
    for n, p in sorted(maps.items()):
        p = f'{pvf}map/{p.lower()}'
        if not os.path.isfile(p): continue
        u = re.sub(r'//.*', '', rd(p))
        mine = re.search(r'\[dungeon\]([^\[]*)', u)
        if mine and str(d) in mine[1].split() and re.search(r'\[type\]\s*`\[boss\]`', u): return n
listing, gate = rd(pvf + 'dungeon/dungeon.usa.lst'), ''
os.makedirs(out + '/dungeon/look', exist_ok=True); os.makedirs(out + '/worldmap', exist_ok=True)
for i, room in enumerate(rooms):
    d, _, m = room.partition(':'); d = int(d); m = int(m) if m else boss_map(d)
    if m is None: print('no boss map', d); continue
    t = rd(f'{pvf}dungeon/{dungeons[d].lower()}')
    head = t[:t.index('[maze info]')]
    name = re.search(r'\[name\][^\n]*\n', t); bonus = re.search(r'\[monster difficulty bonus\].*?\[/monster difficulty bonus\]', t, re.S)
    tail = (name[0] if name else '') + '\n' + (bonus[0] if bonus else '')
    head = re.sub(r'(?m)^\[(required item|coin limit)\].*$', '', head)
    boss = f'[boss map specification]\n0 0\n{m}\n[/boss map specification]\n[map specification]\n0 0\n{m}\n[/map specification]\n'
    maze = f'[maze info]\n[size] 1 1\n[greed]\n`CC`\n{boss}[start map]\n0 0\n[/start map]\n[boss map]\n0 0\n[/boss map]\n'
    n = 9001 + i
    open(f'{out}/dungeon/look/{n}.dgn', 'w', encoding='utf-8').write(head + maze + tail)
    listing += f'\n{n}\t`look/{n}.dgn`\n'; gate += f'{n} -1\n'
    print(n, 'dungeon', d, dungeons[d], 'map', m, maps.get(m))
open(out + '/dungeon/dungeon.usa.lst', 'w', encoding='utf-8').write(listing)
w = rd(pvf + 'worldmap/granfloris1.wdm')
open(out + '/worldmap/granfloris1.wdm', 'w', encoding='utf-8').write(re.sub(r'(?s)\[dungeon\].*?\[/dungeon\]', '[dungeon]\n' + gate + '[/dungeon]', w))
