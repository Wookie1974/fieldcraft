"""Runs all the random jobs once and compares with what was seen before. `python3 all.py` takes about 45 minutes, `python3 all.py quick` about 6 minutes. Set FC to the command line tool. What differs from `seen.json` is printed; `python3 all.py save NAME` stores the run under a name."""
import sys,json,os,io,contextlib,collections,functools; from concurrent.futures import ThreadPoolExecutor as T
import fuzz,path,thin,plane,turn,vib,heat,mixed,fric2,kinds,flat,ortho,bolt,read,line,files
HERE=os.path.dirname(os.path.abspath(__file__)); quick='quick' in sys.argv; n=lambda a:max(4,a//6) if quick else a
def verdict(r):
    v,i,t=r; return v if v!='both refused' else 'refused'
def sweep(f,lo,k):
    with T(6) as ex: V=list(ex.map(f,range(lo,lo+k)))
    bad=[(s,v[0],str(v[-1])[:160]) for s,v in zip(range(lo,lo+k),V) if verdict(v) not in('ok','refused','told','friction')]; return collections.Counter(map(verdict,V)),bad
def planes(k):
    import random; R=random.Random(5); C=[(R.choice(['hex20','hex20','tet10','hex8']),*R.sample(range(1,7),2),R.choice([90,60,45,30,72]),R.choice(['symmetry','frictionless']),R.randint(0,1),R.choice([0.,10.,20.,30.,40.,45.,60.,90.,R.uniform(0,90)])) for _ in range(k)]
    with T(6) as ex: V=list(ex.map(lambda c:plane.go(*c),C))
    return collections.Counter('refused without reason' if isinstance(v,str) else 'ok' if v<1e-6 else 'DIFFERENT' for v in V),[(c,str(v)[:120]) for c,v in zip(C,V) if isinstance(v,str) or v>=1e-6]
def friction(k):
    with T(6) as ex: V=list(ex.map(fric2.one,range(2000,2000+k)))
    return collections.Counter('stops' if isinstance(v[1][0],str) else 'ok' for v in V),[(s,v[0][:100]) for s,v in V if isinstance(v[0],str)]
JOBS={'glued and contact, steps against one step':lambda:sweep(fuzz.judge,0,n(120)),'the same with stiff points and fields':lambda:sweep(functools.partial(fuzz.judge,more=True,joint='tie'),0,n(120)),'yielding, the same way in steps and in one':lambda:sweep(lambda s:path.judge(s,nl=False,joint=('none','tie','contact')[s%3]),0,n(120)),'shells and beams':lambda:sweep(thin.judge,0,n(200)),'glued between inclined planes':lambda:planes(n(150)),'friction, two and three steps':lambda:friction(n(120)),'vibration':lambda:sweep(vib.judge,0,n(200)),'heat':lambda:sweep(heat.judge,0,n(100)),'solids, shells and beams, still loads':lambda:sweep(mixed.judge,0,n(200)),'every kind of solid element':lambda:sweep(kinds.judge,0,n(200)),'flat and round models':lambda:sweep(flat.judge,0,n(200)),'direction-dependent materials':lambda:sweep(ortho.judge,0,n(200)),'tightened bolts':lambda:sweep(bolt.judge,0,n(60)),'numbers read out':lambda:sweep(read.judge,0,n(200)),'lines that touch a face':lambda:sweep(line.judge,0,n(200)),'written and read back':lambda:sweep(files.judge,0,n(300))}
if __name__=='__main__':
    f=HERE+'/seen.json'; seen=json.load(open(f)) if os.path.exists(f) else {}; now={}; key='quick' if quick else 'full'
    only=os.environ.get('ONLY','').split(',')                                    # parts of names, with commas: these kinds alone
    for name,job in JOBS.items():
        if not any(o in name for o in only): continue
        c,bad=job(); now[name]=dict(sorted(c.items())); print('%-45s %s'%(name,now[name]),flush=True)
        for who,runs in seen.items():
            if runs.get(key,{}).get(name) and runs[key][name]!=now[name]: print('     %s had %s'%(who,runs[key][name]))
        for b in bad[:3 if 'save' in sys.argv else 8]: print('      ',b)
    if 'save' in sys.argv: who=sys.argv[sys.argv.index('save')+1]; seen.setdefault(who,{}).setdefault(key,{}).update(now); json.dump(seen,open(f,'w'),indent=1)
