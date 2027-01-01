"""Flat and round models: plane stress, plane strain and axisymmetric, in tri3, tri6, quad4 and quad8, of any shape. Told turned in their plane (round ones moved along their axis), mirrored, in other units, finer; against solids: plane strain is a slice of hex8 or hex20 between two planes, node for node; a round one is a thin wedge. Loads: pressure, traction, gravity, spin, heat, water."""
import sys,os,random,math; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]
import world as w; from world import mul,back,Units,turn,I3
from vib import far
def ask(seed,R,U,fine=1,shift=(0,0,0),solid=False,kind=None):
    r=random.Random(seed); th=r.choice(['plane_stress','plane_strain','axisymmetric','axisymmetric']); kd=r.choice(['tri3','tri6','quad4','quad8']); kd=kind or kd; quad=kd in('tri6','quad8'); im=kd=='quad4' and r.random()<.5; a,b=r.uniform(20,60),r.uniform(10,50); n=[r.randint(2,4)*fine,r.randint(1,4)*fine]; x0=r.choice([0.,r.uniform(5,60)]) if th[0]=='a' else r.uniform(-50,50); y0=r.uniform(-30,30); k=[r.uniform(-.2,.2) for _ in range(3)]; t=r.uniform(1,10)
    P=lambda u,v:[x0+a*u*(1+k[0]*v),y0+b*v*(1+k[1]*u)+(k[2]*b*u*(1-u) if quad else 0),0.]; put=lambda p:[x+s for x,s in zip(mul(R,p),shift)]; X=[]; lab={}
    def nd(i,j):
        if (i,j) not in lab: lab[i,j]=len(X)+1; X.append(P(i/2/n[0],j/2/n[1]))
        return lab[i,j]
    EL=[]; EF={'x1':[],'y1':[],'x0':[],'y0':[]}
    for i in range(n[0]):
        for j in range(n[1]):
            C=[(2*i,2*j),(2*i+2,2*j),(2*i+2,2*j+2),(2*i,2*j+2)]; cs=[C] if kd[0]=='q' else [[C[0],C[1],C[2]],[C[0],C[2],C[3]]]
            for c in cs:
                m=len(c); N=[nd(*p) for p in c]+([nd((c[q][0]+c[(q+1)%m][0])//2,(c[q][1]+c[(q+1)%m][1])//2) for q in range(m)] if quad else []); EL.append(N)
                for q in range(m):
                    p,s=c[q],c[(q+1)%m]
                    for nm,ok in (('x1',p[0]==s[0]==2*n[0]),('x0',p[0]==s[0]==0),('y1',p[1]==s[1]==2*n[1]),('y0',p[1]==s[1]==0)): ok and EF[nm].append({"element":len(EL),"edge":q+1})
    young,nu,rho,al=r.choice([210000.,3000.]),r.uniform(0,.4),r.uniform(1e-9,8e-9),r.uniform(1e-5,8e-5); p=r.uniform(.5,5); tr=[r.uniform(-2,2),r.uniform(-2,2) ,0.]; g=r.uniform(3e3,9e4); om=r.uniform(50,800); dT=r.uniform(20,150); info=dict(seed=seed,what=th,kind=kd+('+im' if im else ''),n=n,inner=round(x0,1))
    L=[x for x in ('p','t','g','w','T','f') if r.random()<.5] or ['p']; 
    if th!='axisymmetric' and 'w' in L: L.remove('w'); L=L or ['p']
    ax=th=='axisymmetric'; hold=r.choice(['y0','x1','both']) if ax else r.choice(['y0','x0']); V=lambda v,*d:[U(x,*d) for x in mul(R,v)]; info.update(loads=L,hold=hold); nx=lambda nm:sorted({q for (i,j),q in lab.items() if {'y0':j==0,'x0':i==0,'x1':i==2*n[0],'y1':j==2*n[1]}[nm]})
    c=[U.cmd()]; N0=len(X)
    if not solid:
        c+=[("mesh.node.add",{"label":i+1,"xyz":[U(v,1) for v in put(q)]}) for i,q in enumerate(X)]+[("mesh.element.add",{"label":e+1,"kind":kd,"nodes":N}) for e,N in enumerate(EL)]; sec={"type":th,**({} if ax else {"thickness":U(t,1)})}; edge=lambda nm:{"edges":EF[nm]}
    else:                                                                       # the slice in solids: thickness t, or a wedge of 1 degree
        da=math.radians(1.); at=lambda q,z:[q[0]*math.cos(da*(z-.5)),q[1],q[0]*math.sin(da*(z-.5))] if ax else [q[0],q[1],t*z]; c+=[("mesh.node.add",{"label":i+1+N0*z,"xyz":[U(v,1) for v in at(q,z if z<2 else .5)]}) for z in ((0,1,2) if quad else (0,1)) for i,q in enumerate(X)]; EFs={k:[] for k in EF}
        for e,N in enumerate(EL): c.append(("mesh.element.add",{"label":e+1,"kind":"hex20" if quad else "hex8","nodes":N[:4]+[q+N0 for q in N[:4]]+(N[4:]+[q+N0 for q in N[4:]]+[q+2*N0 for q in N[:4]] if quad else [])}))
        if quad: used=sorted({q+2*N0 for N in EL for q in N[:4]}|set(range(1,2*N0+1))); c=[x for x in c if x[0]!='mesh.node.add' or x[1]['label'] in set(used)]
        sec={"type":"solid"}; edge=lambda nm:{"faces":[{"element":q["element"],"face":q["edge"]+2} for q in EF[nm]]}
    c+=[("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":U(young,-1,1,-2),"poisson":nu},"density":U(rho,-3,1),"thermal":{"expansion":U(al,q=-1),"reference_temperature":U.temp(20.)}}),("model.set.create",{"name":"all","elements":list(range(1,len(EL)+1))}),("model.section.create",{"name":"s","set":"all","material":"M","kind":sec,**({"formulation":{"incompatible_modes":True}} if im else {})})]
    allz=lambda q:[x+N0*z for x in q for z in (0,1)]+([x+2*N0 for x in q if x+2*N0 in set(used)] if quad else []) if solid else q
    for nm in EF: c+=[("model.set.create",{"name":"e"+nm,**edge(nm)}),("model.set.create",{"name":"n"+nm,"nodes":allz(nx(nm))})]
    c.append(("model.set.create",{"name":"nodes","nodes":sorted(allz(list(range(1,N0+1))))})); b=[]
    def held(n,s,v): b.append(n); c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":s},"values":v+[None]*3}))
    if ax:
        held('ax','ny0' if hold!='x1' else 'nx1',[None,0,None]); 
        if x0==0 and not solid: pass
        if x0==0: held('axis','nx0',[0,None,None])
        if hold=='both': held('b2','nx1',[0,0,None])
    else: c.append(("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"n"+hold}})) if not solid else held('fix',"n"+hold,[0,0,None]); b=['fix']
    if solid and not ax: held('z','nodes',[None,None,0])
    if solid and ax:
        for z,s in ((0,-.5),(1,.5)): a_=da*s; c+=[("model.set.create",{"name":"cut%d"%z,"nodes":[q+N0*z for q in range(1,N0+1)]}),("model.boundary_condition.create",{"name":"cut%d"%z,"type":"symmetry","target":{"set":"cut%d"%z},"plane":{"normal":[-math.sin(a_),0,math.cos(a_)]}})]; b.append("cut%d"%z)
    tv=[0,tr[1],0] if ax else tr; gv=[0,-g,0] if ax else [g*.5,-g,0]
    D=[("p","pressure",{"set":"ex1","magnitude":U(p,-1,1,-2)}),("t","traction",{"set":"ey1","vector":V(tv,-1,1,-2)}),("g","gravity",{"acceleration":V(gv,1,0,-2)}),("w","centrifugal",{"angular_velocity":U(om,0,0,-1),"point":[0,0,0],"axis":[0,1,0]}),("T","temperature_field",{"target":{"set":"nodes"},"expression":"%r"%(20+dT)+" + 0.5*(%s)"%('+'.join('%r*(%s-%r)'%(back(R,I3[0])[i] if 0 else R[i][0],'xyz'[i],shift[i]) for i in range(2)) if not ax else 'sqrt(x^2+z^2)'),"length_unit":"mm","temperature_unit":"°C"}),("h","hydrostatic_pressure",{"set":"ex1","density":U(1e-9,-3,1),"level":U(200.,1)+sum(x*U(s,1) for x,s in zip(mul(R,[0,1,0]),shift)),"gravity":U(9.81e6,1,0,-2),"up":mul(R,[0,1,0])})]
    if 'f' in L: D.append(("f","force",{"target":{"set":"ey1"},"vector":V([0 if ax else 300.,500.,0],1,1,-2) if not(solid and ax) else [0,500./360*1.,0]}))
    for nme,ty,d in D: nme in L and c.append(("model.load.create",{"name":nme,"type":ty,**d}))
    c+=[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":b,"loads":L}),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","nodes":list(range(1,N0+1))})]+([("results.reactions",{"step":"S"})] if not solid else []); q=w.run(c)
    if isinstance(q,str): return info,q,None
    pr=[x for x,(n_,_) in zip(q,c) if n_=='solve.probe'][0]; so=[x for x,(n_,_) in zip(q,c) if n_=='solve.static'][0]; N=sorted(pr['nodes'],key=lambda z:z['node']); S=U(1,-1,1,-2); o=dict(u=[back(R,[v/U(1,1) for v in z['displacement'][:3]])[:2] for z in N],vm=[[z['von_mises']/S] for z in N],szz=[[z['stress'][2]/S] for z in N],warn=[x for x in so['warnings'] if 'not active' not in x],max=so['max_displacement']['value']/U(1,1))
    if not solid: re=q[-1]; fz=U(1,1,1,-2); o['re']=[back(R,[v/fz for v in re['total']['force']])]; K=[1] if ax else [0,1,2]; o['off']=sum(abs(re['total']['force'][q]+re['applied'][q]) for q in K)/max(1e-30,sum(map(abs,re['applied']))) if 1e-9<sum(abs(re['applied'][q]) for q in K) else 0
    o['th']=th; return info,None,o
def judge(seed):
    r=random.Random(seed+5); i,e,A=ask(seed,I3,Units()); ax=i['what'][0]=='a'; R=I3 if ax else turn([0,0,1],r.uniform(10,350)); sh=[0,r.uniform(-200,200),0] if ax else [r.uniform(-200,200),r.uniform(-200,200),0]; U=Units(r.choice(list(Units.P)[1:]),r.choice(['K','°F','°C'])); bad=[]
    _,e2,B=ask(seed,R,Units(),1,sh); _,e3,C=ask(seed,I3,U); _,e4,F=ask(seed,I3,Units(),2)
    if e or e2 or e3: return ('refused' if e and e2 and e3 else 'REFUSED ONCE'),i,' | '.join(str(x)[:230] for x in (e,e2,e3))
    for n,X in (('turned and moved' if not ax else 'moved',B),(U.name+' '+U.deg,C)):
        for k in ('u','vm','szz','re'): d=far(X[k],A[k]) if max(abs(v) for z in A[k] for v in z)>1e-9 else 0; d>1e-5 and bad.append('%s: %s %.1e'%(n,k,d))
    if A['off']>1e-6: bad.append('reactions and loads differ %.1e'%A['off'])
    if i['what']!='plane_stress' and i['kind'][0]=='q' and '+' not in i['kind'] and not (ax and i['inner']==0):
        _,e5,S=ask(seed,I3,Units(),1,solid=True)
        if e5: bad.append('solid: '+e5[:200])
        else:
            for k in ('u','vm'): d=far(S[k],A[k]); d>(1e-6 if not ax else .05) and bad.append('against solids: %s %.1e'%(k,d))
    if F and i['kind'] in('tri6','quad8','quad4+im'): d=abs(A['max']-F['max'])/F['max']; d>.15 and bad.append('finer mesh: %.4g -> %.4g'%(A['max'],F['max']))
    return ('ok' if not bad else 'LOOK'),i,' ; '.join(bad+(A['warn'][:2] if bad else [])) or 'ok'
def main(judge):
    from concurrent.futures import ThreadPoolExecutor as T; import re; cnt={}; why={}
    with T(6) as ex:
        for v,i,t in ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2]))):
            cnt[v]=cnt.get(v,0)+1
            if v=='refused': why.setdefault((i['kind'],re.sub(r'[0-9]+','#',t[:170])),[]).append(i['seed'])
            elif v!='ok' or '-v' in sys.argv: print(v,i,'\n    ',t[:700],flush=True)
    print(cnt); [print('refused',len(v),v[:5],k) for k,v in why.items()]
if __name__=='__main__': main(judge)
