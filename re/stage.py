"""stage.py OUT MONSTER[+MONSTER...] ...: a folder of game files in which rooms of dungeon 26 are one bare room with these
monsters. Prints the rooms, for look.sh: ROOMS=$(python re/stage.py FILES 262+260 422); EXTRA=FILES bash re/look.sh OUT $ROOMS"""
import re, sys, os
out = sys.argv[1]
pvf = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'pvf').replace('\\', '/') + '/'
rd=lambda p: open(p,encoding='utf-8',errors='replace').read().replace('\r','')
maps=[(int(a),b) for a,b in re.findall(r'(?m)^\s*(\d+)\s+`([^`]+)`',rd(pvf + 'map/map.usa.lst')) if b.lower().startswith('2ndbackbone/') and os.path.exists(pvf + 'map/' + b.lower())]
t=rd(pvf + 'map/2ndbackbone/s4001.map')
t=re.sub(r'(?s)\[(passive object|special passive object|animation)\]\s*\n.*?\[/\1\]','',t)
rooms=[]
for (n,p),who in zip(maps,sys.argv[2:]):
    ids=[int(i) for i in who.split('+')]
    rows=[f"{i} 0 36 {760+k*90} {230+(k%2)*50} 0 1 1 `[fixed]` `[normal]`" for k,i in enumerate(ids)]
    u,c=re.subn(r'(?s)\[monster\]\s*\n.*?\[/monster\]',lambda m:'[monster]\n'+'\n'.join(rows)+'\n[/monster]',t); assert c==1
    f=f'{out}/map/{p.lower()}'; os.makedirs(os.path.dirname(f),exist_ok=True); open(f,'w',encoding='utf-8').write(u); rooms.append(f'26:{n}')
print(*rooms)
