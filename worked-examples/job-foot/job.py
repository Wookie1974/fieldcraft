"""The foot of a column under a pipe bridge: a base plate on a concrete block, four anchors, tilted until it opens on one side. Half of it, symmetric about y = 0; x the way the wind pushes, z up, z = 0 the top of the concrete. mm, N, MPa.
Needs a tool with our contact pull requests (branch claude/all-ready-check). FC=path/to/fieldcraft-cli python3 job.py"""
import sys,os,math,json; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
E,NU,EC,NUC=210000.,.3,31000.,.2
B,T,W,TW,HP=500.,35.,200.,10.,500.         # plate; post: square tube, its wall, the height drawn
XB,D0,DW,AS=190.,26.,44.,353.              # anchors: place, hole, washer, stress area of M24
LB=8*24+T+4+10.                            # length of an anchor that stretches: 8 diameters in the concrete, plate, washer, half a nut
N0,H0,ARM=150e3,20e3,5500.                 # pushed down, sideways, and the height of the sideways force
def sub(a,n): return [x+(y-x)*i/k for x,y,k in zip(a,a[1:],n) for i in range(k)]+[a[-1]]
class Foot:
    def __init__(s,q=1,mu=.2,N=N0,H=H0,M=None,tp=T,ep=E,anchors='pulled',glued=False,conc=True,quad=True,sole=None):
        """q: how fine; anchors: 'pulled' the two that are pulled, 'all' all four, None; sole=(height,E): a thin soft layer instead of the block, no sideways stretch"""
        s.q=q; M_=s.m=Mesh(1e-3); k=2*q; h=36.; c=XB-h; X=sub([-B/2,-XB-h,-c,-W/2,-W/2+TW,0,W/2-TW,W/2,c,XB+h,B/2],[q,k,2*q,1,2*q,2*q,1,2*q,k,q]); Y=sub([0,W/2-TW,W/2,c,XB+h,B/2],[2*q,1,2*q,k,q]); nz=q if quad else 2*q; e=1e-6
        tile=lambda x,y:abs(abs(x)-XB)<h and abs(y-XB)<h
        for i in range(len(X)-1):
            for j in range(len(Y)-1):
                x0,x1,y0,y1=X[i],X[i+1],Y[j],Y[j+1]; mx,my=(x0+x1)/2,(y0+y1)/2
                if not tile(mx,my): M_.hexes(lambda u,v,w:(x0+(x1-x0)*u,y0+(y1-y0)*v,tp*w),1,1,nz,'plate',quad)
                if abs(mx)<W/2 and my<W/2 and (abs(mx)>W/2-TW or my>W/2-TW): V=sub([0,TW,40,HP],[q,q,4*q]); M_.hexes(lambda u,v,w:(x0+(x1-x0)*u,y0+(y1-y0)*v,tp+w),1,1,V,'post',quad)
        for sx in (-1,1):                                            # round each hole: to the washer's rim, then out to the square
            per=[(-h,-h),(h,-h),(h,h),(-h,h)]; pt=[(a[0]+(b[0]-a[0])*i/k,a[1]+(b[1]-a[1])*i/k) for a,b in zip(per,per[1:]+per[:1]) for i in range(k)]; n=len(pt)
            def P(u,v,w):
                t=u*n; i=int(t+1e-9)%n; f=t-int(t+1e-9); f=0 if f<1e-9 else f; a,b=pt[i],pt[(i+1)%n]; o=(a[0]+(b[0]-a[0])*f,a[1]+(b[1]-a[1])*f); g=math.atan2(o[1],o[0]); ci=lambda r:(r*math.cos(g),r*math.sin(g))
                if v<=1: r=D0/2+(DW/2-D0/2)*v; x,y=ci(r)
                else: a_=ci(DW/2); x,y=[p*(2-v)+z*(v-1) for p,z in zip(a_,o)]
                return (sx*XB+x,XB+y,tp*w)
            vr=[i/q for i in range(q+1)]+[1+(i+1)/(2*q) for i in range(2*q)]; s.ring=M_.hexes(lambda u,v,w:P(1-u,v,w),n,vr,nz,'plate',quad)
        if anchors in('nuts','nuts held'):                           # a nut of its own on each hole, which only touches the plate: a rod that only pulls
            M_.key={}
            for sx,nm in ((-1,'left'),(1,'right')): M_.hexes(lambda u,v,w:(sx*XB+(D0/2+(DW/2-D0/2)*v)*math.cos(2*math.pi*(1-u)),XB+(D0/2+(DW/2-D0/2)*v)*math.sin(2*math.pi*(1-u)),tp+20*w),4*k,q,1,'nut'+nm,quad)
        M_.key={}                                                    # the block gets nodes of its own where it touches the plate
        if sole: hs,es=sole; M_.hexes(lambda u,v,w:(-B/2+B*u,B/2*v,-hs*(1-w)),20*q,8*q,1,'block',quad)
        else:
            Cx=sub([-450,-B/2,B/2,450],[2*q,14*q,2*q]); Cy=sub([0,B/2,450],[7*q,2*q]); Cz=[-500,-300,-170,-90,-40,0.] if q==1 else sub([-500,-300,-170,-90,-40,0.],[q]*5)
            M_.hexes(lambda u,v,w:(u,v,w),Cx,Cy,Cz,'block',quad)
        s.f='/tmp/foot_%d.inp'%os.getpid(); M_.write(s.f); xyz=M_.xyz; low=set(n for (kd,pa),els in M_.el.items() if pa=='block' for l,ns in els for n in ns)
        NS=lambda f,own=None:[i+1 for i,p in enumerate(xyz) if f(p) and (own is None or ((i+1) in low)==own)]; ns=lambda n,l:("model.set.create",{"name":n,"nodes":l}); near=lambda a,b:abs(a-b)<1e-3
        F8={1:(0,1,2,3),2:(4,5,6,7),3:(0,1,5,4),4:(1,2,6,5),5:(2,3,7,6),6:(3,0,4,7)}
        def faces(part,f): return [{"element":l,"face":g} for (kd,pa),els in M_.el.items() if pa==part for l,n in els for g,c_ in F8.items() if all(f(xyz[n[i]-1]) for i in c_)]
        c_=s.c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":s.f})]; mat=lambda n,e_,nu:("model.material.create",{"name":n,"elastic":{"type":"isotropic","young":e_,"poisson":nu}}); sec=lambda p,m_:("model.section.create",{"name":p,"set":p,"material":m_,"kind":{"type":"solid"}})
        c_+=[mat('Steel',E,NU),mat('Plate',ep,NU),mat('Concrete',sole[1] if sole else EC,0. if sole else NUC),sec('plate','Plate'),sec('post','Steel'),sec('block','Concrete')]
        bot=min(p[2] for p in xyz); c_+=[ns('side',NS(lambda p:near(p[1],0))),("model.boundary_condition.create",{"name":"side","type":"symmetry","target":{"set":"side"},"plane":"y"}),ns('ground',NS(lambda p:near(p[2],bot),True)),("model.boundary_condition.create",{"name":"ground","type":"fixed","target":{"set":"ground"}})]; s.bc=['side','ground']
        c_+=[("model.set.create",{"name":"under","faces":faces('plate',lambda p:near(p[2],0))}),("model.set.create",{"name":"top","faces":faces('block',lambda p:near(p[2],0))})]
        if glued: c_.append(("interaction.tie",{"name":"c","main":"top","secondary":"under"}))
        else: c_.append(("interaction.contact.pair",{"name":"c","main":"top","secondary":"under",**({"friction":{"static":mu}} if mu else {})}))
        s.k=E*AS/LB; s.anch=[]
        if anchors in('nuts','nuts held'):
            c_.append(("model.set.create",{"name":"ptop","faces":faces('plate',lambda p:near(p[2],tp))}))
            for nme,sx in (('left',-1),('right',1)):
                P='nut'+nme; c_+=[sec(P,'Steel'),("model.set.create",{"name":"low"+nme,"faces":faces(P,lambda p:near(p[2],tp))}),("model.reference_point.create",{"name":"nut-"+nme,"xyz":[sx*XB,XB,tp+20]}),("model.coupling.create",{"name":"nut-"+nme,"reference_point":"nut-"+nme,"set":P,"kind":"kinematic"}),
                    ("model.boundary_condition.create",{"name":"nut-"+nme,"type":"displacement","target":{"reference_point":"nut-"+nme},"values":[0,0,None]+([0,0,0] if anchors=='nuts held' else [None,None,0])}),("model.spring.create",{"name":"anchor-"+nme,"type":"spring","stiffness":s.k,"first":{"reference_point":"nut-"+nme},"direction":{"dof":3}}),("interaction.contact.pair",{"name":"c"+nme,"main":"ptop","secondary":"low"+nme})]
                if anchors=='nuts': c_+=[("model.spring.create",{"name":"tilt%d"%d+nme,"type":"spring","stiffness":1e4,"first":{"reference_point":"nut-"+nme},"direction":{"dof":d}}) for d in (4,5)]
                s.bc.append("nut-"+nme); s.anch.append("nut-"+nme)
            anchors=None
        for nme,sx in (('left',-1),('right',1)):
            if anchors is None or (anchors=='pulled' and sx>0): continue
            c_+=[ns('w'+nme,NS(lambda p:near(p[2],tp) and math.hypot(p[0]-sx*XB,p[1]-XB)<DW/2+1e-3,False)),("model.reference_point.create",{"name":"nut-"+nme,"xyz":[sx*XB,XB,tp]}),("model.coupling.create",{"name":"nut-"+nme,"reference_point":"nut-"+nme,"set":'w'+nme,"kind":"distributing","dofs":[3]}),
                ("model.spring.create",{"name":"anchor-"+nme,"type":"spring","stiffness":s.k,"first":{"reference_point":"nut-"+nme},"direction":{"dof":3}})]; s.anch.append("nut-"+nme)
        Mt=H*ARM if M is None else M; zt=tp+HP; c_+=[ns('head',NS(lambda p:near(p[2],zt))),("model.reference_point.create",{"name":"load","xyz":[0,0,zt]}),("model.coupling.create",{"name":"load","reference_point":"load","set":"head","kind":"kinematic"}),
            ("model.load.create",{"name":"F","type":"force","target":{"reference_point":"load"},"vector":[H/2,0,-N/2]}),("model.load.create",{"name":"M","type":"moment","target":{"reference_point":"load"},"vector":[0,(Mt-H*zt)/2,0]})]; s.N,s.H,s.M=N,H,Mt; s.low=low; s.near=near
    def solve(s,ask=(),**k):
        st=("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"max_iterations":100,**k},"boundary_conditions":s.bc,"loads":["F","M"],"output":["displacement","stress","reaction_force"]})
        und=sorted({i+1 for i,p in enumerate(s.m.xyz) if abs(p[2])<1e-3 and (i+1) not in s.low}); s.und=und; n=len(s.c)+1; a=run(s.c+[st,("solve.nonlinear",{"step":"S","max_factor_entries":2000000000}),("solve.probe",{"step":"S","nodes":und})]+list(ask),timeout=3000)[n:]; s.r=a; r=a[0]
        s.T=[-s.k*p['displacement'][2]*-1*2 for nm in s.anch for p in r['reference_points'] if p['name']==nm]; C=next((x for x in r.get('contacts') or [] if x['name']=='c'),None); s.C=2*abs(C['force'][2]) if C else None; s.Q=2*abs(C['force'][0]) if C else None
        s.op=[(s.m.xyz[z['node']-1],y) for z in a[1]['nodes'] for y in (z.get('contact') or [])]; return r
    def tell(s,name=''):
        r=s.r[0]; T_=sum(s.T)
        if not s.C: print('%s: %d nodes; anchors on the pulled side %.1f kN in all'%(name,len(s.m.xyz),T_/1e3),[w[:140] for w in r['warnings']],flush=True); return
        cl=[p for p,y in s.op if y['status']!='open' and y['pressure']>0]; T_=s.T[0]; s.slack=s.T[1:]; xc=(s.M-T_*XB)/s.C if s.C else 0           # where the concrete pushes, from the balance of moments about the middle
        mx=max(((y['pressure'],p[0],p[1]) for p,y in s.op),default=(0,0,0)); print('%s: %d nodes, %d iterations; anchors on the pulled side %.1f kN in all; concrete pushes %.1f kN (N + anchors = %.1f), %.0f mm from the middle; friction %.1f kN; touches from x = %.0f; highest pressure %.1f at (%.0f, %.0f)'%(name,len(s.m.xyz),r['iterations'],T_/1e3,s.C/1e3,(s.N+T_)/1e3,xc,s.Q/1e3,min(p[0] for p in cl),*mx),[w[:140] for w in r['warnings']],flush=True)
if __name__=='__main__':
    q=int(sys.argv[1]) if sys.argv[1:] else 1; f=Foot(q); f.solve(); f.tell('foot, q %d'%q)
