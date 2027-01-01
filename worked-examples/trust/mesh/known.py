"""Does the warning about a coarse mesh come when it should? Parts with a known largest stress, in coarse and fine meshes, and five pipe elbows.
   FC=tool built from our branch claude/mesh-error; python3 known.py [list]"""
import sys,os,json,math; import bank as b; from fc import run; from concurrent.futures import ProcessPoolExecutor as T
sys.path.insert(0,b.WE+'elbow'); import elbow as e
SECOND={'quad8','hex20','tet10','tri6','solid'}
def reply(c,fam,args,true=None):
    o=dict(fam=fam,args=[x if not isinstance(x,dict) else 'im' for x in args],true=true)
    try: s=[x for x in run(c) if isinstance(x,dict) and 'mesh_at_peak' in x][-1]; o.update(s['mesh_at_peak'],dofs=s['dofs'],warn=[x for x in s['warnings'] if 'largest stress' in x])
    except SystemExit as x: o['error']=' '.join(str(x).split())[:150]
    return o
def part(k): fam,f,a,kw=k; c,_,t=getattr(b,f)(*a,**kw); return reply(c,fam,a,t)
def bend(k):
    s,kind,na,ne,w=k; n=e.Net(e.SIZES[s],kind,na=na,ne=ne,nt=1,L=4.); M=math.pi*n.r**2*n.t
    return reply(n.model({'S':dict(M=(0,0,M) if w=='In' else (M,0,0))})+[("solve.static",{"step":"S","max_factor_entries":1200000000})],'elbow %s %s'%(s,w),[kind,na,ne])
def second(r): return any(a in SECOND for a in r['args'] if isinstance(a,str))
def table(R,name):
    print('== %s, %d solves'%(name,len(R)))
    for lo,hi in ((0,.05),(.05,.1),(.1,.2),(.2,9)):
        X=[r for r in R if lo<=abs(r['off'])<hi]; print('   off %2.0f to %3.0f %%: %3d, warned %3d'%(100*lo,min(100,100*hi),len(X),sum(bool(r['warn']) for r in X)))
if __name__=='__main__':
    b.HOLE[:]=['F2:side#[F1:-y]','F2:side#[F1:-x]']
    E=[(s,k,*m,w) for s in ('ME1','thin24','short12','heavy4') for k,ms in (('shell',((12,9),(16,12),(24,18),(32,24),(48,36),(64,48))),('solid',((12,8),(16,10),(24,16),(32,24),(48,36)))) for m in ms for w in ('In','Out')]
    with T(5) as ex: R=list(ex.map(part,b.cases()))+list(ex.map(bend,E))
    print(len(R),'solves;',sum('error' in r for r in R),'refused (hex8im with wedges in the mesh)'); R=[r for r in R if 'error' not in r]; F={}
    for r in R: F.setdefault(r['fam'],[]).append(r)
    for f,L in F.items():           # without a formula: the finest mesh, of second order where there is one
        t=next((r['true'] for r in L if r['true']),None) or max(L,key=lambda r:(second(r) and not f.startswith('elbow'),r['dofs']))['largest']
        for r in L: r['off']=r['largest']/t-1
        if 'list' in sys.argv: print('==',f,'' if 'sharp' in f else '%.1f MPa'%t); [print('   %-26s %s  may be %2.0f %% higher %s'%(' '.join(map(str,r['args'])),'' if 'sharp' in f else '%+6.1f %%'%(100*r['off']),100*r['may_rise'],('warned' if r['settles'] else 'warned: '+r['warn'][0][24:60]) if r['warn'] else '')) for r in L]
    G=[r for r in R if 'sharp' not in r['fam'] and not r['fam'].startswith('pull')]; flat=lambda r:any(x in r['fam'] for x in ('shell','elbow','tank','clamped'))
    table([r for r in G if not second(r) and not flat(r)],'linear solids and sheets'); table([r for r in G if not second(r) and flat(r)],'shells'); table([r for r in G if second(r)],'second order'); table(G,'all')
    X=[r for r in R if r['fam'].startswith('pull')]; print('even tension:',len(X),'solves, warned',sum(bool(r['warn']) for r in X)); X=[r for r in R if 'sharp' in r['fam']]; print('sharp corner:',len(X),'solves, told that it is one',sum(not r['settles'] for r in X),', told that the mesh is coarse',sum(r['settles'] and bool(r['warn']) for r in X)); print('told of a corner where there is none:',sum(not r['settles'] for r in G))
