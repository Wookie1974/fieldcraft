"""A horizontal vessel on two saddles in flat shells, a quarter of it: x along the axis from the middle, z up, y to the side. Angles p run from the top. mm, t, s, N, MPa."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
E,NU,G=207e3,.3,9810.; RHOS,RHOW=7.85e-9,1e-9
def lines(pts,size):
    """from pts[0] to pts[-1] with a node at each of pts, spaced by size(s)"""
    o=[pts[0]]
    for a,b in zip(pts,pts[1:]):
        k=400; c=[0.]
        for i in range(k): c.append(c[-1]+(b-a)/k/size(a+(b-a)*(i+.5)/k))
        n=max(1,math.ceil(c[-1]-1e-9)); j=0
        for m in range(1,n):
            w=c[-1]*m/n
            while c[j+1]<w: j+=1
            o.append(a+(b-a)/k*(j+(w-c[j])/(c[j+1]-c[j])))
        o.append(b)
    return o
def near(fine,hmax,g=.25): return lambda s:min([hmax]+[h+g*abs(s-a) for a,h in fine])
class Vessel:
    """R: middle radius; L: length of the cylinder; A: saddle centre to its end; theta, b: angle and width of the saddle. pad=(angle,width,thickness) welded on. head: 'disc' (rigid) or the depth of an ellipsoid. saddle: 'rigid' or dict(web,ribs,height,t). nozzle: dict(r,t,h)"""
    def __init__(s,R,t,L,A,theta,b,h=12.,hmax=None,head='disc',saddle='rigid',pad=None,nozzle=None,hn=None,young=E,rw=RHOW):
        s.R,s.t,s.L,s.A,s.b=R,t,L,A,b; s.ph=ph=math.pi-math.radians(theta)/2; s.xs=xs=L/2-A; M=s.m=Mesh(); hmax=hmax or R/9; s.pad=pad; s.nz=nozzle; s.young=young; s.rw=rw
        xp=[0,xs-b/2,xs,xs+b/2,L/2]; fx=[(xs-b/2,h*1.5),(xs+b/2,h*1.5),(L/2,3*h)]; fp=[(R*ph,h)]; pp=[0,R*ph,R*math.pi]; web=isinstance(saddle,dict)
        if web or saddle=='line': fx.append((xs,2*h))
        if pad: w2=pad[1]/2; pa=math.pi-math.radians(pad[0])/2; xp+=[xs-w2,xs+w2]; pp.append(R*pa); fx+=[(xs-w2,h*1.5),(xs+w2,h*1.5)]; fp.append((R*pa,h))
        if nozzle: a=2.2*nozzle['r']; xp.append(a); pp.append(a); fx.append((0,nozzle['r']/5)); fp.append((0,nozzle['r']/5)); fx.append((a,nozzle['r']/4)); fp.append((a,nozzle['r']/4))
        X=s.X=lines(sorted(set(xp)),near(fx,hmax)); S=s.S=lines(sorted(set(pp)),near(fp,hmax)); P=s.P=lambda x,q,r=R:(x,r*math.sin(q/R),r*math.cos(q/R))
        s.cyl=[]; e=1e-6
        for i in range(len(X)-1):
            for j in range(len(S)-1):
                if nozzle and X[i+1]<=a+e and S[j+1]<=a+e: continue
                on=pad and X[i]>=xs-w2-e and X[i+1]<=xs+w2+e and S[j]>=R*pa-e
                s.cyl.append((M.quad([P(X[i],S[j]),P(X[i+1],S[j]),P(X[i+1],S[j+1]),P(X[i],S[j+1])],'pad' if on else 'wall'),i,j))
        s.inner=[q[0] for q in s.cyl]; s.top=[]
        if nozzle:
            r=nozzle['r']; out=[(a,q) for q in S if q<=a+e]+[(x,a) for x in reversed(X) if x<a-e]; ang=[math.atan2(q,x) for x,q in out]; J=[(r*math.cos(f),R*math.asin(r*math.sin(f)/R)) for f in ang]; h0=hn or .35*math.sqrt(r*nozzle['t'])
            W=lines([0,1],lambda w:min(nozzle['r']/4,h0+.3*w*1.2*r)/(1.2*r)); s.J,s.ang,s.W=J,ang,W
            at=lambda k,w:P(J[k][0]+(out[k][0]-J[k][0])*w,J[k][1]+(out[k][1]-J[k][1])*w); s.ring=[[M.quad([at(k,W[i]),at(k,W[i+1]),at(k+1,W[i+1]),at(k+1,W[i])],'wall') for k in range(len(J)-1)] for i in range(len(W)-1)]
            H=nozzle['h']; V=lines([0,1],lambda w:min(nozzle['r']/3,h0+.3*w*H)/H); tb=lambda k,v:(r*math.cos(ang[k]),r*math.sin(ang[k]),math.sqrt(R*R-(r*math.sin(ang[k]))**2)*(1-v)+(R+H)*v)
            s.tube=[[M.quad([tb(k,V[i]),tb(k+1,V[i]),tb(k+1,V[i+1]),tb(k,V[i+1])],'tube') for k in range(len(J)-1)] for i in range(len(V)-1)]; s.inner+=[q for a_ in s.ring+s.tube for q in a_]; s.top=[M.node(tb(k,1)) for k in range(len(J))]
        if head!='disc':
            n=lines([0,1],near([(0,3*h/(1.2*R)),(1,hmax/2/R)],hmax/1.2/R,.2)); hd=lambda u,q:(L/2+head*math.sin(u*math.pi/2),R*math.cos(u*math.pi/2)*math.sin(q/R),R*math.cos(u*math.pi/2)*math.cos(q/R))
            s.inner+=[M.quad([hd(n[i],S[j]),hd(n[i+1],S[j]),hd(n[i+1],S[j+1]),hd(n[i],S[j+1])],'head') for i in range(len(n)-1) for j in range(len(S)-1)]
        if web:
            zb=-saddle['height']; arc=[q for q in S if q>=R*ph-e]; V=lines([0,1],lambda w:min(hmax,1.5*h+.3*w*300)/(saddle['height']-R)); at=lambda x,q,v:(x,R*math.sin(q/R),R*math.cos(q/R)*(1-v)+zb*v)
            for a0,a1 in zip(arc,arc[1:]): [M.quad([at(xs,a0,v),at(xs,a1,v),at(xs,a1,w),at(xs,a0,w)],'web') for v,w in zip(V,V[1:])]
            xb=[x for x in X if xs-b/2-e<=x<=xs+b/2+e]; ys=[i*R*math.sin(ph)/saddle['ribs'] for i in range(1,saddle['ribs']+1)]; s.ribs=sorted({min(arc,key=lambda q:abs(R*math.sin(q/R)-y)) for y in ys})
            for q in s.ribs:
                for x0,x1 in zip(xb,xb[1:]): [M.quad([at(x0,q,v),at(x1,q,v),at(x1,q,w),at(x0,q,w)],'rib') for v,w in zip(V,V[1:])]
        s.f='/tmp/vessel_%d.inp'%os.getpid(); M.write(s.f); N=lambda f:[i+1 for i,p in enumerate(M.xyz) if f(p)]; ns=lambda n,l:("model.set.create",{"name":n,"nodes":l}); sh=lambda n,t,o=0.:("model.section.create",{"name":n,"set":n,"material":"Steel","kind":{"type":"shell","thickness":t,"offset":o}})
        c=s.c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":s.f}),("model.material.create",{"name":"Steel","density":RHOS,"elastic":{"type":"isotropic","young":young,"poisson":NU}}),sh('wall',t),ns('mid',N(lambda p:abs(p[0])<e)),ns('side',N(lambda p:abs(p[1])<e)),
            ("model.boundary_condition.create",{"name":"mid","type":"symmetry","target":{"set":"mid"},"plane":"x"}),("model.boundary_condition.create",{"name":"side","type":"symmetry","target":{"set":"side"},"plane":"y"})]; s.bc=['mid','side']
        if pad: T=t+pad[2]; c.append(sh('pad',T,-(T/2-t/2)/T))
        if nozzle: c.append(sh('tube',nozzle['t']))
        if head!='disc': c.append(sh('head',t))
        else: c+=[("model.reference_point.create",{"name":"end","xyz":[L/2,0,0]}),ns('end',N(lambda p:abs(p[0]-L/2)<e)),("model.coupling.create",{"name":"end","reference_point":"end","set":"end","kind":"kinematic","dofs":[1,2,3,4,5,6]})]
        if web: c+=[sh('web',saddle['t']),sh('rib',saddle['t']),ns('base',N(lambda p:abs(p[2]-zb)<e)),("model.boundary_condition.create",{"name":"base","type":"displacement","target":{"set":"base"},"values":[None,0,0,0,0,0]})]; s.bc.append('base'); s.hold='base'
        else: c+=[ns('base',N(lambda p:xs-b/2-e<=p[0]<=xs+b/2+e and p[2]<0 and abs(math.hypot(p[1],p[2])-R)<1e-3 and math.acos(p[2]/R)>=ph-1e-6)),("model.boundary_condition.create",{"name":"base","type":"fixed","target":{"set":"base"}}) if saddle=='rigid' else ("model.boundary_condition.create",{"name":"base","type":"frictionless","target":{"set":"base"}})]; s.bc.append('base')
        if saddle in('line','edges'):
            del c[-2:]; s.bc.pop(); xl=[xs] if saddle=='line' else [xs-b/2,xs+b/2]
            for q in S:
                if q>=R*ph-e: n='r%d'%len(s.bc); c+=[ns(n,N(lambda p:min(abs(p[0]-x) for x in xl)<1e-3 and abs(p[1]-R*math.sin(q/R))<1e-3 and abs(p[2]-R*math.cos(q/R))<1e-3)),("model.boundary_condition.create",{"name":n,"type":"symmetry" if 0 else "displacement","target":{"set":n},"values":[None]*6})]; c[-1]=("model.boundary_condition.create",{"name":n,"type":"symmetry","target":{"set":n},"plane":{"normal":[0,math.sin(q/R),math.cos(q/R)]}}); s.bc.append(n)
            c.append(ns('base',N(lambda p:xs-b/2-e<=p[0]<=xs+b/2+e and p[2]<0)))
        if saddle=='loose': c[-2]=("model.set.create",{"name":"base","faces":[{"element":q,"face":1} for q,i,j in s.cyl if X[i]>=xs-b/2-e and X[i+1]<=xs+b/2+e and S[j]>=R*ph-e]})
        c+=[("model.set.create",{"name":"in","faces":[{"element":q,"face":2} for q in s.inner]}),("model.load.create",{"name":"water","type":"hydrostatic_pressure","set":"in","density":s.rw,"level":R,"gravity":G,"up":[0,0,1]}),("model.load.create",{"name":"steel","type":"gravity","acceleration":[0,0,-G]})]
    def pressure(s,p):
        s.c.append(("model.load.create",{"name":"p","type":"pressure","set":"in","magnitude":p})); o=['p']
        if s.top: s.c+=[("model.set.create",{"name":"blind","nodes":s.top}),("model.load.create",{"name":"blind","type":"force","target":{"set":"blind"},"vector":[0,0,p*math.pi*s.nz['r']**2/4]})]; o.append('blind')
        return o
    def solve(s,steps,els=None,keep=()):
        """steps: name -> loads; gives per step the reply, the reactions and {element: probe}"""
        c=list(s.c); els=els or s.inner; o={}
        for n,l in steps.items(): c.append(("model.step.create",{"name":n,"procedure":{"type":"static"},"boundary_conditions":s.bc,"loads":l}))
        for n in steps: c+=[("solve.static",{"step":n}),("results.reactions",{"step":n,"sets":["base"]})]+[("solve.probe",{"step":n,"elements":els[i:i+8000]}) for i in range(0,len(els),8000)]
        c+=list(keep); r=run(c,timeout=1500)[len(s.c)+len(steps):]; k=2+math.ceil(len(els)/8000)
        for i,n in enumerate(steps): q=r[i*k:i*k+k]; o[n]=(q[0],q[1],{x['element']:x for z in q[2:] for x in z['elements']})
        return o
    def table(s,pr):
        """{(element): [(x,p,{side:(hoop,along,shear)})...]} for the cylinder's grid"""
        conn={l:n for (k,part),els in s.m.el.items() for l,n in els}; o={}
        for q,i,j in s.cyl:
            e=pr.get(q); v=[]
            if not e: continue
            for n,a,b in zip(conn[q],e['top'],e['bottom']):
                x,y,z=s.m.xyz[n-1]; f=math.atan2(y,z); c_,s_=math.cos(f),-math.sin(f)        # round: (0,cos p,-sin p)
                h=lambda w:(w[1]*c_*c_+w[2]*s_*s_+2*c_*s_*w[5],w[0],w[3]*c_+w[4]*s_); v.append((n,x,f,h(a),h(b)))
            o[q]=(i,j,v)
        return o
