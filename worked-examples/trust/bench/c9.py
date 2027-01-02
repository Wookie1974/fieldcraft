"""Bars bent far, in bricks: LEE (NAFEMS NL7), BEND (45 degrees, Bathe and Bolourchi; NAFEMS 3DNLG-5), ZED (3DNLG-1), NL3, NL4. FC=... python3 c9.py LEE"""
from c7 import *
def frames(r): h=[x for x in r if isinstance(x,dict) and 'increments' in x][-1]; return h
def LEE(sizes=((20,1),(40,1)),form=None):
    L,d,w,E=1.2,.02,.03,71.74e9; EI=E*w*d**3/12
    for n,k in sizes:
        m=Mesh(1e-7); H=d/2; col=[(L-H)*i/n for i in range(n+1)]; bm=[H+(.2*L-H)*i/max(1,n//5) for i in range(max(1,n//5)+1)]; bm+=[.2*L+.8*L*(i+1)/(n-n//5) for i in range(n-n//5)]; D=[-H+d*i/k for i in range(k+1)]; Z=[0.,w]
        ident=lambda u,v,z:(u,v,z); m.hexes(ident,D,col,Z,'all'); m.hexes(ident,D,[L+x for x in D],Z,'all'); m.hexes(ident,bm,[L+x for x in D],Z,'all')
        c=deck(m,"SI" if False else "m-kg-s-N-Pa")+[mat(E,0.),solid(form=form),nset(m,'B',lambda x,y,z:abs(x)<1e-7 and abs(y)<1e-7),nset(m,'C',lambda x,y,z:abs(x-L)<1e-7 and abs(y-L)<1e-7),nset(m,'A',lambda x,y,z:abs(x-.2*L)<1e-7 and abs(y-L)<1e-7),nset(m,'all_n',lambda *p:True),
           bc('B','B',[0,0]+[None]*4),bc('C','C',[0,0]+[None]*4),bc('z','all_n',[None,None,0,None,None,None]),("model.load.create",{"name":"P","type":"force","target":{"set":"A"},"vector":[0,-20*EI/L/L,0]})]
        a=[i+1 for i,p in enumerate(m.xyz) if abs(p[0]-.2*L)<1e-7 and abs(p[1]-L)<1e-7][0]
        c+=[("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.05,"max_increments":400,"max_iterations":25,"arc_length":{"max_load_factor":1.6,"displacement_limit":{"node":a,"direction":2,"displacement":-.78*L}}},"boundary_conditions":["B","C","z"],"loads":["P"]}),("solve.nonlinear",{"step":"S"}),("solve.history",{"step":"S","node":a})]
        try: r=run(c,threads=4)
        except SystemExit as e: print(n,k,' '.join(str(e).split())[:400]); continue
        q=frames(r); print('Lee',n,k,len(m.xyz),'nodes; turning points P L2/EI',[(round(20*x['load_factor'],3),x.get('kind')) for x in q.get('critical_points',[])],'increments',len(q['increments']),q['warnings'][:1],str(r[-1])[:300],flush=True)
    return r
def far(m,c,P,loads,tip,first,form,extra=(),**pr):
    "force P up on the end face, in one step with stops at the loads given; the movement of the middle of the end at each"
    a=min(range(len(m.xyz)),key=lambda i:math.dist(m.xyz[i],tip))+1; top=max(loads); path=[[0,0]]+[[(k+1)/len(loads),q/top] for k,q in enumerate(loads)]
    c+=[("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}),("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":first,"max_increment":1/len(loads)/4,"max_increments":800,"max_iterations":30,"load_path":path,"line_search":True,**pr},"boundary_conditions":["fix"],"loads":P}),("solve.nonlinear",{"step":"S"}),("solve.history",{"step":"S","node":a})]
    r=run(c,threads=5,timeout=1500); h=r[-1]; U=h.get('displacement') or h.get('node_displacement') or h.get('node',{}).get('displacement'); lf=h['load_factor']; return r,h,lf,U
def face_load(m,part_end,F,nm='P'):
    "consistent shares of an even traction on the quadratic end face whose nodes satisfy part_end: by the program, over the element faces"
    q=[]; 
    for (k,pt),els in m.el.items():
        for l,n in els:
            for f,ix in {1:(0,1,2,3),2:(4,5,6,7),3:(0,1,5,4),4:(1,2,6,5),5:(2,3,7,6),6:(3,0,4,7)}.items():
                if all(part_end(*m.xyz[n[i]-1]) for i in ix): q.append({"element":l,"face":f})
    return [("model.set.create",{"name":"end","faces":q}),("model.load.create",{"name":nm,"type":"force","target":{"set":"end"},"vector":F})]
def BEND(meshes=((8,1),(16,1),(16,2)),form=None):
    for n,k in meshes:
        m=Mesh(1e-5); m.hexes(lambda u,v,w:((100+.5-v)*math.sin(u*math.pi/4),100-(100+.5-v)*math.cos(u*math.pi/4),w-.5),n,k,k,'all'); A=math.pi/4
        c=deck(m)+[mat(1e7,0.),solid(form=form),nset(m,'fix',lambda x,y,z:abs(x)<1e-6)]+face_load(m,lambda x,y,z:abs(x-(100-y))<1e-4*100,[0,0,600.])
        r,h,lf,U=far(m,c,['P'],[300.,450.,600.],(100*math.sin(A),100-100*math.cos(A),0),.05,form); U=U or []
        print('BEND',n,k,len(m.xyz),'nodes',[(round(600*a),[round(x,3) for x in u]) for a,u in zip(lf,U) if any(abs(600*a-q)<1e-3 for q in (300,450,600))][:6],list(h)[:12],r[-2]['warnings'][:1],flush=True)
def ZED(meshes=((8,2),(16,4)),form=None,nu=0.,w=1):
    t=1.7
    for n,w in meshes:
        m=Mesh(1e-5); a=math.atan2(30,60); X=[(0,0),(60,0),(120,30),(180,30)]; N=[(0,1),(-math.tan(a/2),1),(-math.tan(a/2),1),(0,1)]
        for (p,q,g,h) in zip(X,X[1:],N,N[1:]): m.hexes(lambda u,v,z:(p[0]+(q[0]-p[0])*u+t*(z-.5)*(g[0]*(1-u)+h[0]*u),20*v,p[1]+(q[1]-p[1])*u+t*(z-.5)*(g[1]*(1-u)+h[1]*u)),n,w,1,'all')
        c=deck(m)+[mat(2.05e5,nu),solid(form=form),nset(m,'fix',lambda x,y,z:abs(x)<1e-6)]+face_load(m,lambda x,y,z:abs(x-180)<1e-6,[0,0,4000.])
        r,h,lf,U=far(m,c,['P'],[104.5,1263.,4000.],(180,10,30),.005,form); U=U or []
        print('ZED nu %g'%nu,n,w,len(m.xyz),'nodes',[(round(4000*a,1),round(u[2],3)) for a,u in zip(lf,U) if any(abs(4000*a-q)<1e-2 for q in (104.5,1263,4000))],r[-2]['warnings'][:1],flush=True)
def ZED3(): ZED(nu=.3)
def bars(K1,K3,K4,Pn):
    "the two-variable bar by algebra: every equilibrium (P, u1, v) from u1: K1 v = N sin, P = K3 u + N cos, N = K2 (l0 - l)"
    L,h=2500.,25.; l0=math.hypot(L,h); K2=5e7/l0
    def vof(u,v):
        for _ in range(200):
            f=lambda v:K1*v-K2*(l0-math.hypot(L-u,h+v))*(h+v)/math.hypot(L-u,h+v); d=-f(v)/((f(v+1e-5)-f(v-1e-5))/2e-5); v+=max(-50,min(50,d))
            if abs(d)<1e-10: break
        return v
    o=[]; v=0.; u=0.
    while u<5010: v=vof(u,v); l=math.hypot(L-u,h+v); o.append((K3*u+K2*(l0-l)*(L-u)/l,u,v)); u+=.002 if u<2 else .05 if u<100 else 1.
    return o
def at(o,key,x): return [tuple(a[k]+(x-key(a))/(key(b)-key(a))*(b[k]-a[k]) for k in range(3)) for a,b in zip(o,o[1:]) if (key(a)-x)*(key(b)-x)<=0 and key(a)!=key(b)]
def barmodel(K1,K3,K4=None,a=100.,n=4):
    "the bar as 20-node bricks with stiff ends on reference points; K2 from its section"
    L,h=2500.,25.; l0=math.hypot(L,h); cs,sn=L/l0,h/l0; m=Mesh(1e-3); m.hexes(lambda u,v,w:(u*l0*cs-(v-.5)*a*sn,u*l0*sn+(v-.5)*a*cs,(w-.5)*a),n,1,1,'all')
    along=lambda x,y:(x*cs+y*sn)/l0; c=deck(m)+[mat(5e7/a/a,0.),solid(),nset(m,'e1',lambda x,y,z:along(x,y)<1e-6),nset(m,'e9',lambda x,y,z:along(x,y)>1-1e-6)]
    RP=lambda nm,x,y:("model.reference_point.create",{"name":nm,"xyz":[x,y,0]}); fixed=lambda nm,rp,v:("model.boundary_condition.create",{"name":nm,"type":"displacement","target":{"reference_point":rp},"values":v}); sp=lambda nm,rp,k,d,to=None:("model.spring.create",{"name":nm,"type":"spring","stiffness":k,"first":{"reference_point":rp},"direction":{"dof":d},**({"second":{"reference_point":to}} if to else {})})
    c+=[RP('n1',0,0),RP('n9',L,h),("model.coupling.create",{"name":"c1","reference_point":"n1","set":"e1","kind":"kinematic"}),("model.coupling.create",{"name":"c9","reference_point":"n9","set":"e9","kind":"kinematic"}),fixed('h1','n1',[None,0,0,0,0,None]),fixed('h9','n9',[0,None,0,0,0,None]),sp('K1','n9',K1,2),sp('K3','n1',K3,1)]; b=['h1','h9']
    if K4: c+=[RP('n11',-500,0),fixed('h11','n11',[None,0,0,0,0,0]),sp('K4','n11',K4,1,'n1')]; b.append('h11')
    return m,c,b
def NL3():
    o=bars(1.5,2.,None,0); T={1100:(.1803,10.37),2200:(.716,35.45),3300:(8.515,180.7),4400:(1339,2189),5500:(3468,2280),6600:(4986,236.3)}; P=list(T)
    m,c,b=barmodel(1.5,2.); c+=[("model.load.create",{"name":"P","type":"force","target":{"reference_point":"n1"},"vector":[6600,0,0]}),("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.01,"max_increment":.02,"max_increments":900,"max_iterations":40,"line_search":True,"load_path":[[0,0]]+[[(k+1)/6,p/6600] for k,p in enumerate(P)]},"boundary_conditions":b,"loads":["P"]}),("solve.nonlinear",{"step":"S"}),("solve.history",{"step":"S"})]
    try: r=run(c,threads=2); h=r[-1]
    except SystemExit as e: print('NL3 stops',' '.join(str(e).split())[:500]); h=None
    for p in P:
        x=[q for q in at(o,lambda a:a[0],p)]; f=None
        if h: rp={q['name']:q for q in h['reference_points']}; f=[(round(rp['n1']['displacement'][i][0],4),round(rp['n9']['displacement'][i][1],3)) for i,l in enumerate(h['load_factor']) if abs(l*6600-p)<1e-3]
        print('NL3 P %d: published %s, algebra %s, FieldCraft %s'%(p,T[p],[(round(a[1],4),round(a[2],3)) for a in x],f))
def NL4():
    K4=1.; o=bars(1.5,.25,K4,0); T={650:(649.9,.0904,5.241),1300:(1300,.2328,13.26),1950:(1949,.5149,27.08),2600:(2599,1.334,56.5),3250:(3243,7.089,162.6),3900:(-1099,4999,41.95)}; w=lambda a:a[1]+a[0]/K4
    m,c,b=barmodel(1.5,.25,K4); c+=[("model.load.create",{"name":"P","type":"force","target":{"reference_point":"n11"},"vector":[3300,0,0]}),("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.01,"max_increment":.01,"max_increments":900,"max_iterations":40,"arc_length":{"max_load_factor":1.9}},"boundary_conditions":b,"loads":["P"]}),("solve.nonlinear",{"step":"S"}),("solve.history",{"step":"S"})]
    try: r=run(c,threads=2); h=r[-1]; rp={q['name']:q for q in h['reference_points']}; f=[(l*3300,rp['n1']['displacement'][i][0],rp['n9']['displacement'][i][1]) for i,l in enumerate(h['load_factor'])]; print(len(f),'stops;',[(round(3300*q['load_factor'],1),q.get('kind')) for q in r[-2]['nonlinear' if 'nonlinear' in r[-2] else 'critical_points']] if r[-2].get('critical_points') else '',r[-2]['warnings'][-1:])
    except SystemExit as e: print('NL4 stops',' '.join(str(e).split())[:500]); f=[]
    for u in T: print('NL4 end moved %d: published %s, algebra %s, FieldCraft %s'%(u,T[u],[tuple(round(v,4) for v in a) for a in at(o,w,u)][-1:] if u==3900 else [tuple(round(v,4) for v in a) for a in at(o,w,u)][:1],[tuple(round(v,3) for v in a) for a in at(f,w,u)][-1 if u==3900 else 0:][:1]))
if __name__=='__main__':
    for a in sys.argv[1:]: globals()[a]()
