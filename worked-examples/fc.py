import json,subprocess,os,tempfile
CLI=os.environ.get('FC','fieldcraft-cli')
LATER=('model.material.fatigue','model.fatigue.set','model.fatigue.delete','results.fatigue')   # not in the release v0.11.0
_has={}
def has(command):
    """does this version have the command?"""
    if CLI not in _has: _has[CLI]={l.split()[0] for l in subprocess.run([CLI,'commands'],capture_output=True,text=True).stdout.splitlines() if l.strip()}
    return command in _has[CLI]
def run(cmds,save=None,timeout=3000,threads=4):
    cmds=list(cmds)
    if any('plastic_strain' in (p.get('output') or []) for c,p in cmds if c=='model.step.create') and not has('results.fatigue'):   # nor the plastic strain of single increments
        cmds=[(c,{**p,'output':[o for o in p['output'] if o!='plastic_strain']}) if c=='model.step.create' and 'plastic_strain' in (p.get('output') or []) else (c,p) for c,p in cmds]
    gone=[i for i,(c,_) in enumerate(cmds) if c in LATER and not has(c)]
    if gone:                                                                # fatigue left out where the version has none; an empty answer stands in its place
        r=run([x for i,x in enumerate(cmds) if i not in gone],save,timeout,threads)
        for i in gone: r.insert(i,{})
        return r
    f=save or tempfile.mktemp(suffix='.json')
    keep=os.environ.get('SAVE') # also save the model with its results, to open it in the app
    cmds=list(cmds)+([('file.save',{'path':os.path.abspath(keep)})] if keep else [])
    json.dump([{"command":c,"params":p} for c,p in cmds],open(f,'w'))
    x=subprocess.run([CLI,'run',f,'--results'],capture_output=True,text=True,timeout=timeout,env={**os.environ,'FIELDCRAFT_THREADS':str(threads)})
    if x.returncode: raise SystemExit(x.stderr[-3000:]+x.stdout[-500:])
    r=json.loads(x.stdout); return r[:-1] if keep else r
class Mesh:
    """nodes merged by position; writes an Abaqus-format mesh deck of our own"""
    def __init__(s,tol=1e-3): s.tol=tol; s.key={}; s.xyz=[]; s.el={}; s.n=0; s.sets={}
    def node(s,p):
        k=tuple(round(c/s.tol/10) for c in p)
        import itertools
        if k in s.key: return s.key[k]
        for d in itertools.product((-1,0,1),repeat=3):
            q=tuple(a+b for a,b in zip(k,d))
            if q in s.key and max(abs(a-b) for a,b in zip(p,s.xyz[s.key[q]-1]))<s.tol*5: return s.key[q]
        s.xyz.append(tuple(p)); s.key[k]=len(s.xyz); return len(s.xyz)
    def add(s,kind,nodes,part):
        s.n+=1; s.el.setdefault((kind,part),[]).append((s.n,list(nodes))); s.sets.setdefault(part,[]).append(s.n); return s.n
    def quad(s,P,part): 
        n=[]
        for p in P:
            i=s.node(p)
            if i not in n: n.append(i)
        if len(n)<3: return
        return s.add('S4' if len(n)==4 else 'S3',n,part)
    def grid(s,G,part):
        """G[i][j] points; quads between"""
        return [s.quad([G[i][j],G[i+1][j],G[i+1][j+1],G[i][j+1]],part) for i in range(len(G)-1) for j in range(len(G[0])-1)]
    def write(s,f):
        with open(f,'w') as o:
            o.write('*HEADING\nown mesh\n*NODE\n'+''.join('%d, %.9g, %.9g, %.9g\n'%(i+1,*p) for i,p in enumerate(s.xyz)))
            for (k,part),els in s.el.items():
                o.write('*ELEMENT, TYPE=%s, ELSET=%s\n'%(k,part))
                for l,n in els:
                    t=[str(l)]+[str(x) for x in n]
                    o.write(', '.join(t[:16])+(',\n'+', '.join(t[16:]) if len(t)>16 else '')+'\n')
    def hexes(s,P,nu,nv,nw,part,quadratic=True):
        """P(u,v,w) in [0,1]^3 (or arrays of breakpoints instead of counts); right-handed; collapsed faces not allowed"""
        br=lambda n:[i/n for i in range(n+1)] if isinstance(n,int) else list(n)
        U,V,W=br(nu),br(nv),br(nw); out=[]
        mid=lambda A,i:A[i//2] if i%2==0 else (A[i//2]+A[i//2+1])/2
        memo={}
        def nd(i,j,k):
            if (i,j,k) not in memo: memo[i,j,k]=s.node(P(mid(U,i),mid(V,j),mid(W,k)))
            return memo[i,j,k]
        o8=[(0,0,0),(2,0,0),(2,2,0),(0,2,0),(0,0,2),(2,0,2),(2,2,2),(0,2,2)]
        o12=[(1,0,0),(2,1,0),(1,2,0),(0,1,0),(1,0,2),(2,1,2),(1,2,2),(0,1,2),(0,0,1),(2,0,1),(2,2,1),(0,2,1)]
        for k in range(len(W)-1):
            for j in range(len(V)-1):
                for i in range(len(U)-1):
                    n=[nd(2*i+a,2*j+b,2*k+c) for a,b,c in o8+(o12 if quadratic else [])]
                    out.append(((i,j,k),s.add('C3D20' if quadratic else 'C3D8',n,part)))
        return out
def graded(a,b,h0,h1):
    """points from a to b with spacing growing from h0 to h1"""
    L=b-a; n=max(1,round(2*L/(h0+h1))); q=(h1/h0)**(1/max(1,n-1)) if n>1 else 1
    w=[q**i for i in range(n)]; S=sum(w); x=[a]
    for v in w: x.append(x[-1]+v*L/S)
    x[-1]=b; return x
