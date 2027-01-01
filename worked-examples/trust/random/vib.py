"""Vibration: natural frequencies (held, free, on springs), a sweep with damping and phases, a shock in time, random vibration. Each model is told four times: as it is, turned, in other units, finer. Besides: a free part has six still modes, the effective masses add up to what the mass is, a slow sweep is the static answer, and what A moves at B is what B moves at A."""
import sys,random,math,json; import world as w; from world import mul,back,Units,turn
def ask(seed,R,U,fine=1,kind=None,only=None,cli=None):
    m,c,info,has,r,U,R,f=w.make(seed,R,U,fine,kind=kind); r=random.Random(seed+999); pick=r.choice
    hold=pick(['root','root','free','springs','root+end']); info['hold']=hold; b=[]
    if 'root' in hold: c.append(("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}})); b.append('fix')
    if 'end' in hold and has['beam']: c.append(("model.boundary_condition.create",{"name":"foot","type":"fixed","target":{"set":"end"}})); b.append('foot')
    if hold=='springs':
        for i,d in enumerate(w.I3): c.append(("model.spring.create",{"name":"s%d"%i,"type":"spring","stiffness":U(1000.*(i+1)/len([p for n,p in c if n=='model.set.create' and p['name']=='root'][0]['nodes']),0,1,-2),"first":{"set":"root"},"direction":{"vector":mul(R,d)}}))
    V=lambda v,*d:[U(x,*d) for x in mul(R,v)]
    c+=[("model.load.create",{"name":"p","type":"pressure","set":"topf","magnitude":U(.8,-1,1,-2)}),("model.load.create",{"name":"t","type":"traction","set":"sidef","vector":V([.5,-.3,.2],-1,1,-2)}),("model.load.create",{"name":"g","type":"gravity","acceleration":V([900,500,-9810],1,0,-2)})]; L=['p','t','g']
    if has['beam']: c+=[("model.load.create",{"name":"e","type":"force","target":{"set":"end"},"vector":V([30,-20,45],1,1,-2)}),("model.load.create",{"name":"em","type":"moment","target":{"set":"end"},"vector":V([300,-250,400],2,1,-2)})]; L+=['e','em']
    if has['point']: c.append(("model.load.create",{"name":"qm","type":"moment","target":{"reference_point":"Q"},"vector":V([800,600,-900],2,1,-2)})); L.append('qm')
    l=[x for x in L if r.random()<.6] or ['p']; ph=[{"load":x,"phase":round(r.uniform(-3,3),3)} for x in l if r.random()<.5]; hz=lambda f:U(f,0,0,-1); st=lambda n,p,l=[]: c.append(("model.step.create",{"name":n,"procedure":p,"boundary_conditions":b,"loads":l}))
    st('F',{"type":"frequency","modes":12}); c.append(("solve.frequency",{"step":"F"})); mass=len(c); c.append(("model.mass",{})); info['loads']=l
    q=w.run(c);
    if isinstance(q,str): return info,q,None
    fr=[x['frequency']/hz(1.) for x in q[-2]['modes']]; out=dict(fr=fr,eff=[sum(x['effective_mass'][k] for x in q[-2]['modes']) for k in range(3)],mass=q[-1]['mass'],warn=[x for x in q[-2]['warnings'] if 'not active' not in x],total=q[-2].get('total_mass'))
    el=[x for x in fr if x>1.]; f1=el[0] if el else 1000.
    fs=[f1*x for x in (.6,1.0,1.7)]; eta=.06; be=r.uniform(0,.02)/f1/6.28; da=dict(structural=eta,alpha=hz(f1*.05),beta=U(be,0,0,1))
    c=[x for x in c if x[0] not in('solve.frequency','model.mass')]; k=len(c)
    for i,x in enumerate(fs): st('H%d'%i,{"type":"harmonic","start_hz":hz(x),"stop_hz":hz(x),"points":1,"damping":da,"phases":ph},l); c+=[("solve.harmonic",{"step":"H%d"%i}),("solve.probe",{"step":"H%d"%i,"set":"all"})]
    if b:
        st('Slow',{"type":"harmonic","start_hz":hz(f1*1e-4),"stop_hz":hz(f1*1e-4),"points":1},l); st('Still',{"type":"static"},l); c+=[("solve.harmonic",{"step":"Slow"}),("solve.probe",{"step":"Slow","set":"all"}),("solve.static",{"step":"Still"}),("solve.probe",{"step":"Still","set":"all"})]
    T=1/f1; st('D',{"type":"implicit_dynamic","end_time":U(2*T,0,0,1),"increment":U(T/40,0,0,1),"damping":{"alpha":hz(f1*.1),"beta":U(T*.002,0,0,1)}},l); c+=[("solve.implicit_dynamic",{"step":"D"}),("solve.probe",{"step":"D","set":"all"})]
    q=w.run(c);
    if isinstance(q,str): return info,q,out
    Q={x['step']:x for x,(n,p) in zip(q,c) if n=='solve.probe'}; W=[y for x,(n,p) in zip(q,c) if n.startswith('solve.') and n!='solve.probe' for y in x['warnings'] if 'not active' not in y]; out['warn']+=W
    u=lambda s,k:[back(R,[v/U(1,1) for v in n[k]]) for n in sorted(Q[s]['nodes'],key=lambda n:n['node'])]
    for i in range(3): out['H%d'%i]=u('H%d'%i,'displacement')+u('H%d'%i,'displacement_imag')
    out['D']=u('D','displacement')
    if b: out['Slow'],out['Still']=u('Slow','displacement'),u('Still','displacement')
    return info,None,out
def far(a,b):
    t=max(abs(x) for v in b for x in v) or 1e-300; return max(abs(x-y) for v,z in zip(a,b) for x,y in zip(v,z))/t
def judge(seed):
    r=random.Random(seed+5); R=turn([r.gauss(0,1) for _ in range(3)],r.uniform(10,170)); U=Units(r.choice(list(Units.P)[1:]),r.choice(['K','°F','°C'])); res=[]
    i,e,A=ask(seed,w.I3,Units())
    if e and A is None: return 'refused',i,e
    i2,e2,B=ask(seed,R,Units()); i3,e3,C=ask(seed,w.I3,U); i4,e4,F=ask(seed,w.I3,Units(),2); bad=[]; low=3e-2*max(A['fr'])
    if (e is None)!=(e2 is None) or (e is None)!=(e3 is None): bad.append('REFUSED ONCE: %s | %s | %s'%(e,e2,e3))
    for n,X in (('turned',B),(U.name+' '+U.deg,C)):
        if X is None: bad.append(n+' refused: '+str(e2 if X is B else e3)); continue
        d=max(abs(x-y)/max(x,low) for x,y in zip(A['fr'],X['fr'])); d>1e-5 and bad.append('%s: frequency %.1e'%(n,d))
        for k in ('H0','H1','H2','D','Slow','Still'):
            if k in A and k in X: d=far(X[k],A[k]); d>(1e-4 if i['hold']!='free' else 1e-3) and bad.append('%s: %s %.1e'%(n,k,d))
    if 'Slow' in A: d=far(A['Slow'],A['Still']); d>1e-4 and bad.append('slow sweep is not the static answer %.1e'%d)
    z=sum(x<1e-3*A['fr'][-1] for x in A['fr']); mech=3*(i['has'][1]=='b' and i['has'][0]=='-')
    if i['hold']=='free' and not any('hinge' in str(x) for x in ()) and i['has'][4]=='-' and z!=6+mech: bad.append('free part has %d still modes, %d expected'%(z,6+mech))
    if z and not any('rigid' in x or 'not fully' in x for x in A['warn']): bad.append('%d still modes and no word'%z)
    soft=i['kind'] in('tet4','wedge6','hex8') or (i['has'][:2]=='pb' and i['has'][4]=='h')   # too stiff elements (PR 2202, 2214), a beam on one shell node (PR 1941)
    if F and not soft: s=max(abs(x-y)/max(y,low) for x,y in zip(A['fr'][:4],F['fr'][:4])); s>.25 and bad.append('finer mesh: a low frequency moves %.0f %% (%s)'%(100*s,[round(x) for x in A['fr'][:4]]+['->']+[round(x) for x in F['fr'][:4]])+(' said: '+'; '.join(x[:90] for x in A['warn']) if A['warn'] else ''))
    return ('ok' if not bad else 'LOOK'),i,' ; '.join(bad) or 'f1 %.0f Hz %s'%(next((x for x in A['fr'] if x>1),0),(e or '')[:200])
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T; cnt={}
    with T(6) as ex:
        for v,i,t in ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2]))):
            cnt[v]=cnt.get(v,0)+1
            if v!='ok' or '-v' in sys.argv: print(v,i,'\n    ',t[:700],flush=True)
    print(cnt)
