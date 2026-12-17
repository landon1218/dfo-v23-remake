"""Tally what [BEHAVIOR] blocks in shipped .act files contain: python act_tags.py [words per command]"""
import re,glob,collections,os,sys
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'pvf'))
W=int(sys.argv[1]) if len(sys.argv)>1 else 1
c=collections.Counter(); ex={}
BLOCK={'create passiveobject','summon monster','summon apc','teleport','set speed','dim','appendage','set pos force','color change effect','set speed control','set outline','flash screen','magic circle','set map bgm','summon ai character'}
for f in glob.glob('**/*.act',recursive=True):
    t=re.sub(r'//[^\n]*','',re.sub(r'/\*.*?\*/','',open(f,encoding='utf-8',errors='replace').read(),flags=re.S))
    for b in re.findall(r'\n\s*\[BEHAVIOR\](.*?)\[/BEHAVIOR\]',t,re.S|re.I):
        tags=[x.lower() for x in re.findall(r'\[([^\]]+)\]',b)]
        closes={x[1:] for x in tags if x[0]=='/'}
        depth=None
        for x in tags:
            if depth:
                if x=='/'+depth: depth=None
                continue
            if x[0]=='/': c['STRAY '+x]+=1; ex.setdefault('STRAY '+x,f); continue
            if x in closes: depth=x; c[x+' {}']+=1; ex.setdefault(x+' {}',f)
            else: c[x]+=1; ex.setdefault(x,f)
for k,v in c.most_common(): print(v,k,'|',ex[k].replace('\\','/')[-60:])
