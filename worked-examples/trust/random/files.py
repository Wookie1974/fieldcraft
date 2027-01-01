"""Written out and read back, on the random models of the other scripts: as an Abaqus deck (in any of its unit systems), as our own file, and the results as a VTU file. Solved again, each must give the same movements, stresses and frequencies, or say plainly what was left out.
What the deck reader says it does not take (loads other than forces on nodes, ...) is put in again here by command, so the mesh, sets, materials and sections are always judged."""
import sys,os,random,math,json,tempfile,re,threading; import world as w, kinds, read, flat, ortho; from world import Units,I3
class Got(Exception): pass
TAKE=threading.local(); RUN=w.run
def run(c,*a,**k):
    if getattr(TAKE,'on',False): raise Got(c)
    return RUN(c,*a,**k)
w.run=run
def capture(f,*a,**k):
    """the commands a generator would run"""
    TAKE.on=True
    try: f(*a,**k)
    except Got as g: return list(g.args[0])
    finally: TAKE.on=False
DROP=('solve.','results.','model.mass','model.fatigue','file.'); UN=['mm-t-s-N-MPa','m-kg-s-N-Pa','mm-kg-ms-kN-GPa','mm-g-ms-N-MPa','in-lbf-s-psi']
def model(seed):
    r=random.Random(seed+77); what=['solid','parts','flat','fibres','springs'][seed%5]; I=Units(); s=seed
    if what=='springs':
        try: c=capture(kinds.judge,s)
        except Got: raise
    else: c=capture(read.ask,2*s,I3,I) if what=='solid' else capture(read.ask,2*s+1,I3,I) if what=='parts' else capture(flat.ask,s,I3,I) if what=='flat' else capture(ortho.ask,s,0,I)
    c=[x for x in c if not x[0].startswith(DROP) and x[0] not in('model.material.strength','model.material.fatigue')]
    kept=[x for x in c if x[0]!='model.step.create']; st=[x for x in c if x[0]=='model.step.create']; loads=[x for x in kept if x[0]=='model.load.create']
    if r.random()<.6:                                                           # only what the deck reader takes: forces on nodes
        if what in('solid','parts','fibres') and st:
            kept=[x for x in kept if x[0]!='model.load.create']; U=I; kept.append(("model.load.create",{"name":"push","type":"force","target":{"set":"root" if r.random()<.0 else "all" if what=='parts' else "nodes"},"vector":[r.uniform(-900,900) for _ in range(3)],**({"distribution":"per_node"} if r.random()<.3 else {})})); st=[(st[0][0],{**st[0][1],"loads":["push"]})]
    if r.random()<.8:                                                           # a deck with a temperature is not written at all
        T={x[1]['name'] for x in kept if x[0]=='model.load.create' and x[1]['type'].startswith('temperature')}; kept=[x for x in kept if x[1].get('name') not in T or x[0]!='model.load.create']; st=[(n,{**p,"loads":[l for l in p.get('loads',[]) if l not in T]}) for n,p in st if set(p.get('loads',[]))-T]
    if what=='parts' and r.random()<.7: kept=[x for x in kept if x[0] not in('model.reference_point.create','model.coupling.create','model.mass.create')]   # the reader leaves a coupling out, and says so
    if what in('solid','parts','fibres') and st:                                # further supports and loads, each step with its own
        ns="all" if what=='parts' else "nodes"; rn=[x[1]['nodes'] for x in kept if x[0]=='model.set.create' and x[1]['name']==('end' if what=='parts' else 'nodes')]; free=rn[0][-3:] if rn else []; base=st[0][1]
        if free and r.random()<.7:
            kept+=[("model.set.create",{"name":"tip","nodes":free[-1:] if r.random()<.5 else free}),("model.boundary_condition.create",{"name":"move","type":"displacement","target":{"set":"tip"},"values":[r.choice([None,0,r.uniform(-.1,.1)]) for _ in range(2)]+[r.uniform(-.1,.1)]+[None]*3}) if r.random()<.7 else ("model.boundary_condition.create",{"name":"move","type":"symmetry","target":{"set":"tip"},"plane":r.choice(['x','y','z',{"normal":[r.gauss(0,1) for _ in range(3)]}])}),("model.load.create",{"name":"second","type":"force","target":{"set":ns},"vector":[r.uniform(-900,900) for _ in range(3)]})]; b0,l0=base['boundary_conditions'],base['loads']
            more=[dict(name='B',boundary_conditions=b0+['move'],loads=l0),dict(name='C',boundary_conditions=b0,loads=['second']),dict(name='D',boundary_conditions=b0+['move'],loads=l0+['second']),dict(name='E',boundary_conditions=['move']+b0,loads=[])]; r.shuffle(more); st+=[("model.step.create",{"procedure":{"type":"static"},**x}) for x in more[:r.randint(1,3)]]
    if st and r.random()<.25 and what=='parts': st.append(("model.step.create",{"name":"Bu","procedure":{"type":"buckle","modes":2},"boundary_conditions":st[0][1]["boundary_conditions"],"loads":st[0][1]["loads"]}))
    if r.random()<.6 and st and what!='springs': st.append(("model.step.create",{"name":"Hz","procedure":{"type":"frequency","modes":4},"boundary_conditions":st[0][1]["boundary_conditions"]}))
    return dict(seed=seed,what=what,loads=sorted({x[1]['type'] for x in kept if x[0]=='model.load.create'}),steps=len(st)),kept,st
def solve(st,nodes):
    a=[]
    for _,p in st:
        if p['procedure']['type']=='frequency': a.append(("solve.frequency",{"step":p['name']}))
        elif p['procedure']['type']=='buckle': a.append(("solve.buckle",{"step":p['name']}))
        else: a+=[("solve.static",{"step":p['name']}),("solve.probe",{"step":p['name'],"nodes":nodes}),("results.reactions",{"step":p['name']})]
    return a
def take(c,q):
    o={}; 
    for (n,p),x in zip(c,q):
        if n=='solve.frequency': o[p['step']+' frequencies']=[m['frequency'] for m in x['modes']]
        if n=='solve.buckle': o[p['step']+' factors']=[v if isinstance(v,(int,float)) else v.get('load_factor',v.get('factor')) for v in (x.get('load_factors') or x.get('modes'))]
        if n=='solve.probe':
            N=sorted(x['nodes'],key=lambda z:z['node']); o[p['step']+' movement']=[v for z in N for v in z['displacement'][:3]]; o[p['step']+' stress']=[v for z in N for v in (z['stress'] or [0]*6)]
        if n=='results.reactions': o[p['step']+' reactions']=x['total']['force']+[sum(map(abs,x['applied']))]
    return o
def diff(a,b,tol):
    bad=[]
    for k in a:
        s=max(map(abs,a[k])) if a[k] else 0; 
        if k.endswith('frequencies'): d=max(abs(x-y)/max(1.,abs(x)) for x,y in zip(a[k],b[k])) if len(a[k])==len(b[k]) else 9
        else: d=max((abs(x-y) for x,y in zip(a[k],b[k])),default=0)/s if s>(1e-6 if k.endswith("reactions") else 1e-9) else 0
        if d>tol: bad.append('%s %.1e'%(k,d))
    return bad
def vtu(path):
    import xml.etree.ElementTree as E
    g=E.parse(path).getroot(); return {a.get('Name'):[float(v) for v in (a.text or '').split()] for a in g.iter('DataArray')}
IDLE={'OUTPUT','NODEOUTPUT','ELEMENTOUTPUT','HEADING','NODEFILE','ELFILE','RESTART','PREPRINT'}
def judge(seed):
    try: i,c,st=model(seed)
    except Exception as e: return 'refused',dict(seed=seed,what='generator'),type(e).__name__+str(e)[:100]
    r=random.Random(seed+5); un=r.choice(UN); i['units']=un; t=tempfile.mktemp(); bad=[]; told=[]; U=[("model.units",{"preset":UN[0]})] if 0 else [Units().cmd()]
    nodes=sorted({x[1]['label'] for x in c if x[0]=='mesh.node.add'}); 
    if not nodes:                                                               # the parts come from a mesh file
        q=w.run(c+[("mesh.node.list",{})]) if 0 else None
        from re import M; f=[x[1]['path'] for x in c if x[0]=='deck.read'][0]; on=False; nodes=[]
        for l in open(f):
            if l[0]=='*': on=l.upper().startswith('*NODE') and 'OUTPUT' not in l.upper(); continue
            if on: nodes.append(int(l.split(',')[0]))
    S=solve(st,nodes); stat=[x for x in st if x[1]['procedure']['type']=='static']; ex=[("results.export.vtu",{"step":stat[0][1]['name'],"path":t+'.vtu',"encoding":"ascii"})] if stat else []
    p=c+st+S+ex; q=w.run(p+U) if c and c[0][0]!='deck.read' else w.run(p)
    if isinstance(q,str): return 'refused',i,q
    A=take(p,q)
    # our own file
    p=c+st+[("file.save",{"path":t+'.fc'}),("file.new",{}),("file.open",{"path":t+'.fc'})]+S; q=w.run(p); bad+=['own file: '+q[:200]] if isinstance(q,str) else ['own file: '+x for x in diff(A,take(p,q),0)]
    if ex:
        V=vtu(t+'.vtu'); n=stat[0][1]['name']; o=[int(v) for v in V['node_label']]; at={l:k for k,l in enumerate(o)}; d=V['displacement']; i['vtu']=sorted(V)[:0]; s1=max(map(abs,A[n+' movement'])); m=[d[3*at[l]+k] for l in nodes if l in at for k in range(3)]; f=max(map(abs,m))/s1 if s1 else 1; e=max(abs(x/f-y) for x,y in zip(m,[v for l,z in zip(nodes,range(len(nodes))) if l in at for v in A[n+' movement'][3*z:3*z+3]]))/max(s1,1e-30); i['vtu']=f
        if e>1e-6 or min(abs(f-1),abs(f*1e3-1))>1e-6: bad.append('VTU movement: factor %.6g, off by %.1e'%(f,e))
        ss=A[n+' stress']; s2=max(map(abs,ss)); d=V.get('stress')
        if d and s2>1e-6:
            pr=[0,1,2,3,5,4]; m=[d[6*at[l]+pr[k]] for l in nodes if l in at for k in range(6)]; z=[v for z,l in enumerate(nodes) if l in at for v in ss[6*z:6*z+6]]; f=max(map(abs,m))/s2; e=max(abs(x/f-y) for x,y in zip(m,z))/s2
            if e>1e-5 or min(abs(f-1),abs(f/1e6-1))>1e-5: bad.append('VTU stress: factor %.6g, off by %.1e'%(f,e))
        q=w.run([("results.import.vtu",{"path":t+'.vtu'})]); isinstance(q,str) and told.append('VTU not taken back: '+q[:200])
    # the deck
    q=w.run(c+st+[("deck.write",{"format":"abaqus","path":t+'.inp',"units":un})]); W=[]
    if isinstance(q,str): told.append('not written: '+q)
    else:
        W=q[-1]['warnings']; q=w.run([("deck.read",{"format":"abaqus","path":t+'.inp',"units":un})])
        if isinstance(q,str): told.append('not read: '+q)
        else:
            R=q[0]; left=[x['keyword'] for x in R['unknown'] if x['keyword'] not in IDLE]; say=left+W+R['warnings']; i['left']=sorted(set(left)); hist=('model.boundary_condition.create','model.load.create')
            i['read']='%d of %d steps'%(R['steps'],len(st)); again=[] if R['steps']==len(st) else [x for x in c if x[0] in hist]+st; 
            if again and R['steps']: again=[("model.step.delete",{"name":x[1]['name']}) for x in st[:R['steps']]]+again; told.append('some steps only'); again=None
            if again is not None:
                p=[("deck.read",{"format":"abaqus","path":t+'.inp',"units":un}),Units().cmd()]+again+S; q=w.run(p)
                if isinstance(q,str): (told if say else bad).append('read back, then: '+q)
                else:
                    d=diff(A,take(p,q),2e-5)
                    if d: (told if say else bad).append(('told: ' if say else 'SILENT: ')+', '.join(d)+' | '+' ; '.join(str(x)[:160] for x in say[:6]))
    for e_ in ('.fc','.inp','.vtu','.fc.bak'): os.path.exists(t+e_) and os.remove(t+e_)
    return ('ok' if not bad and not told else 'told' if not bad else 'LOOK'),i,' ; '.join(bad+told) or 'ok'
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor as T; cnt={}; why={}
    with T(6) as ex:
        for v,i,t in ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2]))):
            cnt[v]=cnt.get(v,0)+1; k=i.get('read'); k and cnt.__setitem__('steps read' if k.split()[0]!='0' else 'steps put in again',cnt.get('steps read' if k.split()[0]!='0' else 'steps put in again',0)+1)
            if v in('refused','told') and '-v' not in sys.argv: why.setdefault((v,i['what'],re.sub(r'[0-9][-0-9.e]*','#',t[:230])),[]).append(i['seed'])
            elif v!='ok' or '-v' in sys.argv: print(v,i,'\n    ',t[:900],flush=True)
    print(cnt); [print(k[0],len(v),v[:5],k[1:]) for k,v in why.items()]
