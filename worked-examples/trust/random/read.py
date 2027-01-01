"""What is read out afterwards, on random parts: principal and von Mises stress, stress along a line, linearized stress, safety factor, fatigue life, sums of reactions, tables. Told turned, in other units, saved and opened again: each must say the same. And each is worked out anew here from the stresses and forces at the nodes."""
import sys,os,random,math,csv,json,tempfile; import world as w, kinds; from world import mul,back,Units,turn,I3
def eig(s):
    a,b,c,d,e,f=s; m=(a+b+c)/3; p2=((a-m)**2+(b-m)**2+(c-m)**2+2*(d*d+e*e+f*f))/6; p=math.sqrt(p2)
    if p<1e-14*max(1e-300,abs(m)): return [m,m,m]
    B=[(a-m)/p,(b-m)/p,(c-m)/p,d/p,e/p,f/p]; dt=B[0]*(B[1]*B[2]-B[5]**2)-B[3]*(B[3]*B[2]-B[5]*B[4])+B[4]*(B[3]*B[5]-B[1]*B[4]); ph=math.acos(max(-1,min(1,dt/2)))/3; x=m+2*p*math.cos(ph); z=m+2*p*math.cos(ph+2*math.pi/3); return [x,3*m-x-z,z]
vm=lambda s:math.sqrt(max(0,((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)/2+3*(s[3]**2+s[4]**2+s[5]**2)))
rel=lambda a,b,s=None:abs(a-b)/max(1e-300,s if s else max(abs(a),abs(b)))
def num(x): return float('inf') if x in('infinite','infinity') else x
def ask(seed,R,U,again=False):
    r=random.Random(seed+17); V=lambda v,*d:[U(x,*d) for x in mul(R,v)]; solids=seed%2==0; S=U(1,-1,1,-2)
    if solids:
        B=kinds.block(seed,R,U,r.choice([1,2]),kind=r.choice(['tet4','tet10','wedge6','hex8','hex20','pyramid5','pyramid13','hex8+im']),curved=False,warped=False); c=list(B['c']); n=B['n']; lab=B['lab']; X=B['X']; c.append(("model.set.create",{"name":"root","nodes":[l for u,l in lab.items() if u[0]==0]})); info=dict(B['info']); mn='M'; sh=(0,0,0); top='top'
        g=lambda k:[sum(X[lab[u]-1][i] for u in ((0,0,k),(2*n[0],0,k),(2*n[0],2*n[1],k),(0,2*n[1],k)))/4 for i in range(3)]; al,be=r.uniform(.2,.8),r.uniform(.2,.8); bil=lambda k:[sum(f*X[lab[u]-1][i] for f,u in (((1-al)*(1-be),(0,0,k)),(al*(1-be),(2*n[0],0,k)),(al*be,(2*n[0],2*n[1],k)),((1-al)*be,(0,2*n[1],k)))) for i in range(3)]; lo,hi=bil(0),bil(2*n[2]); eps=1e-7; line=[[a+(b-a)*t for a,b in zip(lo,hi)] for t in (eps,1-eps)]; nodes=list(range(1,len(X)+1))
    else: m,c,info,has,_,U,R,f=w.make(seed,R,U,parts=dict(hinge=False,plate=True)); top='topf'; X=None; nodes=None; line=None
    sy,su,Sf,b_,Se=r.uniform(50,400),0,r.uniform(600,1500),-r.uniform(.05,.14),r.uniform(20,150); su=sy*r.uniform(1.1,1.8); k=r.uniform(5,60)
    c+=[("model.material.strength",{"name":"M","yield":U(sy,-1,1,-2),"ultimate":U(su,-1,1,-2)}),("model.material.fatigue",{"name":"M","fatigue":{"curve":{"type":"basquin","coefficient":U(Sf,-1,1,-2),"exponent":b_},"endurance_limit":U(Se,-1,1,-2)}}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}),("model.load.create",{"name":"p","type":"pressure","set":top,"magnitude":U(k,-1,1,-2)}),("model.load.create",{"name":"t","type":"traction","set":top,"vector":V([.4*k,-.3*k,.2*k],-1,1,-2)}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["p","t"]})]
    lo_=r.choice([dict(type="constant_amplitude",max=1,min=-1),dict(type="constant_amplitude",max=round(r.uniform(.5,1.5),3),min=round(r.uniform(-1,.4),3)),dict(type="stress_ratio",ratio=round(r.uniform(-1,.8),3)),dict(type="history",factors=[0,1,-.5,.8,-.2,1.2,0.1,.9])]); me=r.choice(['signed_von_mises','max_abs_principal']); mean=r.choice(['none','goodman','gerber','soderberg','swt']); kf=r.choice([1,1,round(r.uniform(1,3),2)]); c.append(("model.fatigue.set",{"step":"S","loading":lo_,"measure":me,"mean_stress":mean,"stress_factor":kf})); info.update(fatigue=(lo_['type'],me,mean,kf))
    about=[r.uniform(-80,80) for _ in range(3)]; tmp=tempfile.mktemp(); A=[("solve.probe",{"step":"S","set":"all"} if not solids else {"step":"S","set":"nodes"}),("results.reactions",{"step":"S","sets":["root"],"about":V(about,1)}),("results.fatigue",{"step":"S"}),("results.contour",{"step":"S","field":"safety_factor"}),("results.contour",{"step":"S","field":"max_principal"}),("results.export.csv",{"what":"probe","path":tmp+'.csv',"step":"S","set":"nodes" if solids else "all"})]
    if line: A+=[("results.linearize",{"step":"S","from":[U(v,1) for v in mul(R,line[0])],"to":[U(v,1) for v in mul(R,line[1])],"points":21}),("results.path",{"step":"S","field":"von_mises","points":[[U(v,1) for v in mul(R,x)] for x in line],"samples":9})]
    c.append(("solve.static",{"step":"S"}))
    if again: c+=[("file.save",{"path":tmp+'.fc'}),("file.new",{}),("file.open",{"path":tmp+'.fc'})]
    q=w.run(c+A)
    if isinstance(q,str): return info,q,None
    P=q[len(c):]; N=sorted(P[0]['nodes'],key=lambda z:z['node']); o=dict(part=not solids,nodes=N,P=P,S=S,U=U,R=R,mat=(sy,su,Sf,b_,Se),fat=(lo_,me,mean,kf),about=about,csv=list(csv.DictReader(open(tmp+'.csv'))),solve=q[len(c)-1 if not again else len(c)-4]); 
    for e_ in ('.csv','.fc'): os.path.exists(tmp+e_) and os.remove(tmp+e_)
    return info,None,o
def cycles(F):
    """rainflow of a block that repeats: start at the largest, three points"""
    k=max(range(len(F)),key=lambda i:F[i]); F=F[k:]+F[:k]; F=F+[F[0]]; T=[F[0]]
    for x in F[1:]:
        if x==T[-1]: continue
        if len(T)>1 and (T[-1]-T[-2])*(x-T[-1])>0: T[-1]=x
        else: T.append(x)
    st=[]; out=[]
    for x in T:
        st.append(x)
        while len(st)>=3 and abs(st[-1]-st[-2])>=abs(st[-2]-st[-3]): out.append((st[-2],st[-3])); del st[-3:-1]
    for a,b in zip(st,st[1:]): out.append((a,b))
    return [(max(a,b),min(a,b)) for a,b in out]
def life(s,o):
    sy,su,Sf,b,Se=o['mat']; L,me,mean,kf=o['fat']; e=eig(s); big=max(e,key=abs); x=(vm(s)*(1 if big>=0 else -1) if me[0]=='s' else big)*kf
    C=[(L['max'],L['min'])] if L['type'][0]=='c' else [(1,L['ratio'])] if L['type'][0]=='s' else cycles(L['factors']); D=0; worst=None; n_=float('inf')
    for hi,lo in C:
        hi,lo=x*hi,x*lo; a=abs(hi-lo)/2; m=(hi+lo)/2; mx=max(hi,lo); mp=max(m,0); a0=a
        if mean=='goodman': a=a/(1-mp/su) if mp<su else float('inf')
        elif mean=='gerber': a=a/(1-(mp/su)**2) if mp<su else float('inf')
        elif mean=='soderberg': a=a/(1-mp/sy) if mp<sy else float('inf')
        elif mean=='swt': a=math.sqrt(mx*a) if mx>0 else 0
        if mean in('goodman','soderberg') and mp>0: k=1/(a0/Se+mp/(su if mean[0]=='g' else sy))
        elif mean=='gerber' and mp>0 and a0>0: k=.5*(su/mp)**2*(a0/Se)*(-1+math.sqrt(1+(2*mp*Se/(su*a0))**2))
        else: k=Se/a if a else float('inf')
        n_=min(n_,k)
        if a>Se: D+=(1/(.5*(a/Sf)**(1/b)) if a<float('inf') else float('inf'))
        worst=max(worst or 0,a)
    return D,worst,n_
def own(o):
    """each read-out against our own sums"""
    bad=[]; S=o['S']; safe=lambda a,b_: o['part'] and a<b_                        # where parts meet, the worst side counts since PR 1956
    T=max(max(abs(v) for v in n['stress'] or [0]) for n in o['nodes'] if n.get('stress')); sy,su,Sf,b,Se=o['mat']; lv=[]
    for n in o['nodes']:
        if not n.get('stress'): continue
        s=n['stress']
        if rel(n['von_mises'],vm(s),T)>1e-9: bad.append('von Mises at node %d'%n['node'])
        if max(abs(a-b_) for a,b_ in zip(n['principal'],eig(s)))>1e-7*T: bad.append('principal at node %d: %s, %s'%(n['node'],n['principal'],eig(s)))
        fa=n.get('fatigue')
        if fa:
            D,a,sf_=life([v/S for v in s],o); L=num(fa['life']) ; w_=1/D if D else float('inf'); lv.append((w_,n['node'],a))
            if fa.get('static_failure') : continue
            if L is not None and (L==float('inf'))!=(w_==float('inf')) and abs(a/Se-1)>1e-6 and not safe(L,w_) or L not in(None,float('inf')) and w_<float('inf') and rel(L,w_)>1e-6 and not safe(L,w_): bad.append('life at node %d: %s, ours %.6g (amplitude %s, ours %.6g)'%(n['node'],L,w_,fa['equivalent_amplitude'],a*S))
            if fa.get('safety_factor') is not None and num(fa['safety_factor'])<1e12 and sf_<1e12 and rel(num(fa['safety_factor']),sf_)>1e-6 and not safe(num(fa['safety_factor']),sf_): bad.append('fatigue safety at node %d: %s, ours %.6g'%(n['node'],fa['safety_factor'],sf_))
    F=o['P'][2]; ml=F.get('min_life'); best=min([x for x in lv] or [(float('inf'),0,0)])
    if ml and best[0]<float('inf') and not F['nodes']['static_failures'] and rel(num(ml['life']),best[0])>1e-6 and not safe(num(ml['life']),best[0]): bad.append('least life %s, ours %.6g'%(ml['life'],best[0]))
    sf=o['P'][3]; v=max(n['von_mises'] for n in o['nodes'] if n.get('stress')); g=min(sf.get('range') or [sf.get('min')]) if isinstance(sf.get('range'),list) else sf.get('min',(sf.get('range') or {}).get('min') if isinstance(sf.get('range'),dict) else None); o['sf']=g
    if g is not None and rel(g,sy*S/v)>1e-6 and not safe(g,sy*S/v): bad.append('least safety factor %s, yield over the largest stress %.6g'%(g,sy*S/v))
    return bad
def reac(o):
    Re=o['P'][1]; U=o['U']; f=U(1,1,1,-2); return [back(o['R'],[v/f for v in Re['total']['force']]),back(o['R'],[v/U(1,2,1,-2) for v in Re['total']['moment']])]
def judge(seed):
    r=random.Random(seed+5); R=turn([r.gauss(0,1) for _ in range(3)],r.uniform(10,170)); U=Units(r.choice(list(Units.P)[1:]),r.choice(['K','°F','°C'])); i,e,A=ask(seed,I3,Units()); V=[('turned',ask(seed,R,Units())),(U.name,ask(seed,I3,U)),('opened again',ask(seed,I3,Units(),True))]; bad=[]
    if e: return 'refused',i,e
    for n,(_,e2,X) in V:
        if e2 and 'remains unresolved' in e2: return 'refused',i,e2                 # a pyramid's tip on the line: said clearly
    bad+=own(A)[:4]; T=max(n['von_mises'] for n in A['nodes'] if n.get('stress'))
    for n,(_,e2,X) in V:
        if e2: bad.append(n+' refused: '+e2[:200]); continue
        for k in ('von_mises','principal'):
            d=max(max(abs(a-b) for a,b in zip([x[k]] if k[0]=='v' else x[k],[y[k]/X['S']] if k[0]=='v' else [v/X['S'] for v in y[k]])) for x,y in zip(A['nodes'],X['nodes']) if x.get('stress'))/T; d>1e-6 and bad.append('%s: %s %.1e'%(n,k,d))
        for a,b,t in zip(reac(A),reac(X),(1,2)): d=max(abs(x-y) for x,y in zip(a,b))/max(1e-9,*map(abs,a)); d>1e-6 and bad.append('%s: reaction %s %.1e'%(n,'sum' if t==1 else 'moment',d))
        la,lx=[[num(x['fatigue']['life']) if x.get('fatigue') else None for x in Z['nodes']] for Z in (A,X)]; d=max([rel(a,b) for a,b in zip(la,lx) if a not in(None,float('inf')) and b not in(None,float('inf'))] or [0]); d>1e-4 and bad.append('%s: life %.1e'%(n,d)); sum((a is None)!=(b is None) for a,b in zip(la,lx)) and bad.append(n+': nodes without a life differ')
        if A.get('sf') is not None: own(X); rel(A['sf'],X['sf'])>1e-6 and bad.append('%s: least safety factor %s, %s'%(n,A['sf'],X['sf']))
        if len(A['P'])>6:
            p,q=A['P'][6],X['P'][6]
            for k in ('membrane','membrane_plus_bending','total'):
                a,b=[[z['equivalent'][k]] if k=='membrane' else list(z['equivalent'][k].values()) for z in (p,q)]; d=max(abs(x-y/X['S']) for x,y in zip(a,b))/T; d>1e-5 and bad.append('%s: linearized %s %.1e'%(n,k,d))
            a,b=[z['P'][7]['values'] for z in (A,X)]; d=max(abs(x-y/X['S']) for x,y in zip(a,b) if x is not None and y is not None)/T; d>1e-5 and bad.append('%s: along the line %.1e'%(n,d)); sum((x is None)!=(y is None) for x,y in zip(a,b)) and bad.append(n+': gaps along the line differ')
    if len(A['P'])>6:                                                               # Simpson over the samples, as the code says
        p=A['P'][6]; f=[p['frame'][z] for z in 'xyz']; loc=lambda t:[sum(f[i][a]*[[t[0],t[3],t[4]],[t[3],t[1],t[5]],[t[4],t[5],t[2]]][a][b]*f[j][b] for a in range(3) for b in range(3)) for i,j in ((0,0),(1,1),(2,2),(0,1),(0,2),(1,2))]; s=[dict(x=x['x'],stress=loc(x['stress'])) for x in p['samples']]; n=len(s)-1; W=[1 if k in(0,n) else 4 if k%2 else 2 for k in range(n+1)]; C=p['components']; mem=[sum(a*x['stress'][k] for a,x in zip(W,s))/3/n for k in range(6)]; d=max(abs(a-b) for a,b in zip(mem,p['membrane']))/T; d>1e-9 and bad.append('linearized membrane is not the mean: %.1e'%d)
        be=[sum(a*x['stress'][k]*(.5-j/n) for j,(a,x) in enumerate(zip(W,s)))*6/3/n for k in range(6)]; d=max(abs(be[k]-p['bending']['from'][k]) for k in (1,2,5))/T; d>1e-9 and bad.append('linearized bending: %.1e'%d)
    for row,n in zip(sorted(A['csv'],key=lambda x:int(x['node'])),A['nodes']):
        k=[x for x in row if 'mises' in x]
        if n.get('stress') and k and rel(float(row[k[0]]),n['von_mises'],T)>1e-12: bad.append('table: von Mises at node %d'%n['node']); break
    return ('ok' if not bad else 'LOOK'),i,' ; '.join(bad) or 'ok'
if __name__=='__main__': from flat import main; main(judge)
