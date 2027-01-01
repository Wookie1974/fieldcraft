"""Pressure in an elbow: the stress round it beside the membrane solution for a ring-shaped tube (Lorenz 1910), and how much pressure stiffens the bend against a moment (Rodabaugh and George, table 1 of ORNL-TM-3658; strain gauges of ORNL/TM-8845)."""
from elbow import *
def alone(size,kind,**k):
    """linear: round stress at the middle of the bend, in multiples of p x inner radius / t"""
    net=Net(SIZES[size],kind,**k); r,t,R=net.r,net.t,net.R; p=t/(r-t/2); c=net.model({'P':dict(P=p)}); q=run(c+[("solve.static",{"step":"P"}),out(net,'P')])[len(c):]; mid=net.nA*net.q+net.ne*net.q//2; conn={a['label']:a['nodes'] for n,a in net.c if n=='mesh.element.add'}; back={l:k for k,l in net.id.items()}; g={}
    for x in q[1]['elements']:
        for f in (('top','bottom') if kind=='shell' else ('stress',)):
            for n,v in zip(conn[x['element']],x[f]):
                i,j,kk=back[n]
                if j!=mid: continue
                th=2*math.pi*i/net.na/net.q; c_,nn,al=net.frame(j); h=(-math.sin(th)*nn[0],-math.sin(th)*nn[1],math.cos(th)); s=v[0]*h[0]**2+v[1]*h[1]**2+v[2]*h[2]**2+2*(v[3]*h[0]*h[1]+v[4]*h[0]*h[2]+v[5]*h[1]*h[2]); a=g.setdefault(round(math.degrees(th)),[0,0.]); a[0]+=1; a[1]+=s
    y=R/r; th_=lambda d:(2*y-math.cos(math.radians(d)))/2/(y-math.cos(math.radians(d))); return {d:(g[d][1]/g[d][0],th_(d)) for d in (0,90,180)}
NL=lambda after=None:{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":1.,"max_increment":1.,"max_iterations":30,**({"continues_from":after} if after else {})}
less=lambda X,Y:[dict(element=x['element'],stress=[[u-v for u,v in zip(a,b)] for a,b in zip(x['stress'],y['stress'])]) for x,y in zip(sorted(X,key=lambda x:x['element']),sorted(Y,key=lambda x:x['element']))]
def say(net,size,what,p,ks,d,M,endless):
    psi=p*net.R**2/E_/net.r/net.t; lam=h_of(size)/math.sqrt(1-NU**2); kf=1.66/lam/(1+1.75*lam**(-4/3)*math.exp(-1.15*psi**-.25)) if p else 1.66/lam
    b=stress(net,d,None if endless else net.nA*net.q+net.ne*net.q//2); f=net.Zm/abs(M); print('%s %s %s p %.2f MPa, psi %.5f, lambda %.4f: k %.3f, formula (endless) %.3f; round stress inside %.2f, largest principal %.2f M/Z'%(size,what,'endless' if endless else 'with pipes',p,psi,lam,ks,kf,abs(b['hoop','in'][0])*f,max(abs(b['principal','in'][0]),abs(b['principal','out'][0]))*f),flush=True)
def endless(size,ps,**k):
    """solids, large movements: pressure, then the second end is turned by a small angle, and in a run of its own moved a little along; both put together so that no force is left, only a moment. That is pure bending of a bend without ends."""
    net=Net(SIZES[size],'solid',endless=True,**k); r,t,R=net.r,net.t,net.R; an=1e-4; mv=1e-4*R
    for p in ps:
        c=[x for x in net.model({'P':dict(P=p or 1e-9)}) if x[0] not in('model.step.create','model.coupling.create','model.reference_point.create') and x[1].get('name') not in('B','PC')]; plane={}
        for l in net.ring(net.last): plane.setdefault(round(net.xyz[l][0],4),[]).append(l)
        S={'P':lambda x:0.,'T':lambda x:an*(x-R),'U':lambda x:mv}
        for q,(x,l) in enumerate(plane.items()): c+=[("model.set.create",{"name":"x%d"%q,"nodes":l})]+[("model.boundary_condition.create",{"name":"%s%d"%(n,q),"type":"displacement","target":{"set":"x%d"%q},"values":[None,f(x),None,None,None,None]}) for n,f in S.items()]
        c+=[("model.step.create",{"name":n,"procedure":NL('P' if n!='P' else None),"boundary_conditions":['A','z','y']+['%s%d'%(n,q) for q in range(len(plane))],"loads":['PP'],"output":["displacement","stress"]}) for n in S]
        q=run(c+[x for n in S for x in (("solve.nonlinear",{"step":n}),out(net,n),("solve.probe",{"step":n,"nodes":net.ring(net.last)}))])[len(c):]; F=[]
        for i in range(3): z=q[3*i+2]['nodes']; F.append((sum(x['reaction'][1] for x in z),sum(x['reaction'][1]*(net.xyz[x['node']][0]-R) for x in z)))
        nT,mT,nU,mU=F[1][0]-F[0][0],F[1][1]-F[0][1],F[2][0]-F[0][0],F[2][1]-F[0][1]; f=-nT/nU; M=mT+f*mU; A,B,C=[q[3*i+1]['elements'] for i in range(3)]; x,y=less(B,A),less(C,A)
        d=[dict(element=a['element'],stress=[[u+f*v for u,v in zip(g,h)] for g,h in zip(a['stress'],b['stress'])]) for a,b in zip(x,y)]; say(net,size,'In',p,soft(net,an,abs(M),'in'),d,M,True)
def piped(size,ps,M,what,**k):
    """the same with straight pipes and closed ends. The force on the lid turns with the lid: a force that keeps its direction would hold the pipe back like a rope and give half the movement. So each case is solved with the lid's force straight and tilted by 0.001, and the tilt is found at which it follows"""
    net=Net(SIZES[size],'solid',**k); i=5 if what=='In' else 3; e=1e-3; m=(0,0,M) if what=='In' else (M,0,0); ri=net.r-net.t/2
    for p in ps:
        c=net.model({'S0':dict(P=p or 1e-9),'S1':dict(P=p or 1e-9),'T0':dict(P=p or 1e-9,M=m),'T1':dict(P=p or 1e-9,M=m)}); F=(p or 1e-9)*math.pi*ri*ri; q=[]
        for a,b in c:
            if a=='model.step.create': b['procedure']=NL(); b['output']=["displacement","stress"]
            if b.get('name') in('S1C','T1C'): b['vector']=[-F*e,F,0] if what=='In' else [0,F,F*e]                                    # the lid looks along y; turned about z or about x
        n=len(c); q=run(c+[x for s in('S0','S1','T0','T1') for x in (("solve.nonlinear",{"step":s}),out(net,s))])[n:]; res=[]
        for j in (0,1):
            r0,r1=[rp(q[4*j+2*u],'B')['displacement'][i] for u in (0,1)]; f=r0/(1-(r1-r0)/e); w=f/e; A,B=q[4*j+1]['elements'],q[4*j+3]['elements']; B={x['element']:x for x in B}; res.append((f,[dict(element=x['element'],stress=[[g+w*(h-g) for g,h in zip(y,z)] for y,z in zip(x['stress'],B[x['element']]['stress'])]) for x in A]))
        say(net,size,what,p,soft(net,res[1][0]-res[0][0],M,'in' if what=='In' else 'out'),less(res[1][1],res[0][1]),M,False)
if __name__=='__main__':
    w=sys.argv[1]
    if w=='alone':
        for s in sys.argv[2:]:
            for kind,k in (('shell',dict(na=32,ne=24)),('solid',dict(na=24,ne=16,nt=1)),('solid',dict(na=24,ne=16,nt=2))): print(s,kind,k.get('nt',''),'; '.join('%d deg %.3f (%.3f)'%(d,*v) for d,v in alone(s,kind,**k).items()),flush=True)
    if w=='endless':
        for s in sys.argv[2:]:
            r,t,R=SIZES[s]; endless(s,[0]+[x*E_*r*t/R/R for x in (.002,.008,.032)],na=32,ne=12,nt=1)
    if w=='ME1':
        for what in ('In','Out'): piped('ME1',[0,1305*.00689476],SIZES['ME1'][0]**2*math.pi*9.906,what,na=24,ne=16,nt=1)
