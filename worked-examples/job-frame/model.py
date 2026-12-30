"""The frame under a motor and pump, in flat shells at the middle of the tube walls. mm, t, s, N, MPa. x along the shaft, z up; z = 0 is the middle of the tubes."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
G=9810.; E,NU,FY,RHO=210e3,.3,235.,7.85e-9                                   # S235
B,T=float(os.environ.get('TUBE','80')),float(os.environ.get('WALL','4')); C=(B-T)/2                    # square tube, first proposal 80 x 80 x 4; half its width between wall middles
LX,YR=2000.,400.; XC=(60.,700.,1300.,1940.)                                  # rails 2 m long, 800 mm apart; the four cross members
FEET=tuple(float(x) for x in os.environ.get('FEET','150,1850').split(','))                                                            # feet under the rails, one tube width long
PAD=200.; HP=float(os.environ.get('HALFPAD','28.5'))                                                            # pads on the two middle cross members, at y = +-200, 57 x 57 mm
MASS=.8; ZM=C+T/2+450.; JM=(56.7e3,86.7e3,78.0e3)                            # motor and pump on one stiff base: 800 kg, centre 450 mm above the frame, inertia of a block 900 x 600 x 700
RPM=1480.; MT=75e3/(2*math.pi*RPM/60)*1e3                                    # 75 kW: torque in N mm
FP=3000.; MS,FS=5*MT,8000.                                                   # pipes push sideways in operation; emergency stop: five times the torque, and a push along the shaft
def cuts(a,b,h,*at):
    p=sorted({round(x,6) for x in (a,b,*at) if a-1e-9<=x<=b+1e-9}); out=[p[0]]
    for q in p[1:]: n=max(1,round((q-out[-1])/h)); s=out[-1]; out+=[s+(q-s)*i/n for i in range(1,n+1)]
    return out
class Frame:
    def __init__(s,n=8,plate=0.,slide=False):
        """n elements across a tube wall; plate: thickness of the plates welded on under the pads; slide: the feet at one end can move along the rails"""
        s.m=M=Mesh(); h=2*C/n; w=cuts(-C,C,h*1.05,-HP,HP); n=len(w)-1; s.plate=plate; s.n=n
        X=cuts(0,LX,h*1.35,*[x+q for x in XC for q in w],*[x+q for x in FEET for q in w]); s.foot=[]
        for y0 in (-YR,YR):
            for i in range(len(X)-1):
                for j in range(n):
                    for part,P in (('rail',lambda x,q:(x,y0+q,C)),('rail',lambda x,q:(x,y0+C,-q)),('rail',lambda x,q:(x,y0-q,-C)),('rail',lambda x,q:(x,y0-C,q))):   # normals outwards
                        e=M.quad([P(X[i],w[j]),P(X[i+1],w[j]),P(X[i+1],w[j+1]),P(X[i],w[j+1])],part)
        Y=cuts(-YR+C,YR-C,h*1.35,*[y+q for y in (-PAD,PAD) for q in w if abs(q)<=HP+1e-6])
        for xc in XC:
            for i in range(len(Y)-1):
                for j in range(n):
                    for P in (lambda y,q:(xc-q,y,C),lambda y,q:(xc-C,y,-q),lambda y,q:(xc+q,y,-C),lambda y,q:(xc+C,y,q)):
                        a=P(Y[i],w[j]); ym=(Y[i]+Y[i+1])/2; top=P(0,0)[2]==C and abs(P(0,w[0])[2]-C)<1e-9 and abs(P(0,w[-1])[2]-C)<1e-9
                        part='under' if top and xc in XC[1:3] and abs(abs(ym)-PAD)<HP+20 else 'cross'
                        M.quad([a,P(Y[i+1],w[j]),P(Y[i+1],w[j+1]),P(Y[i],w[j+1])],part)
        s.f='/tmp/frame_%d.inp'%os.getpid(); M.write(s.f); N=lambda g:[i+1 for i,p in enumerate(M.xyz) if g(*p)]
        near=lambda a,b:abs(a-b)<1e-6
        s.feet={'%s%s'%('ABCD'[k],'LR'[y0>0]):N(lambda x,y,z:near(z,-C) and abs(x-FEET[k])<=(C if not os.environ.get('LINE') else 5.5)+1e-6 and abs(y-y0)<=C+1e-6) for k in range(len(FEET)) for y0 in (-YR,YR)}
        s.pads=N(lambda x,y,z:near(z,C) and any(abs(x-xc)<=HP+1e-6 for xc in XC[1:3]) and abs(abs(y)-PAD)<=HP+1e-6)
        shell=lambda n,s_,t:("model.section.create",{"name":n,"set":s_,"material":"S235","kind":{"type":"shell","thickness":t}})
        s.c=[("model.units",{"system":"mm-t-s-N-MPa"}),("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":s.f}),("model.material.create",{"name":"S235","density":RHO,"elastic":{"type":"isotropic","young":E,"poisson":NU}}),
             shell('rail','rail',T),shell('cross','cross',T),shell('under','under',T+plate),*[("model.set.create",{"name":k,"nodes":v}) for k,v in s.feet.items()],("model.set.create",{"name":"pads","nodes":s.pads}),
             *[("model.boundary_condition.create",{"name":k,"type":"displacement","target":{"set":k},"values":[None if slide and k[0]=="B" else 0,0,0,None,None,None]}) for k in s.feet],
             ("model.reference_point.create",{"name":"machine","xyz":[LX/2,0,ZM]}),("model.coupling.create",{"name":"base","reference_point":"machine","set":"pads","kind":"kinematic","dofs":[1,2,3]}),
             ("model.mass.create",{"name":"machine","target":{"reference_point":"machine"},"mass":MASS,"inertia":[*JM,0,0,0]})]
        s.steps=[]
    def case(s,name,g=(0,0,0),f=(0,0,0),m=(0,0,0)):
        """one load combination as a step of its own: g in units of gravity, f and m at the machine, all with their factors"""
        l=[]
        if any(g): l.append(name+'_g'); s.c.append(("model.load.create",{"name":l[-1],"type":"gravity","acceleration":[x*G for x in g]}))
        if any(f): l.append(name+'_f'); s.c.append(("model.load.create",{"name":l[-1],"type":"force","target":{"reference_point":"machine"},"vector":list(f)}))
        if any(m): l.append(name+'_m'); s.c.append(("model.load.create",{"name":l[-1],"type":"moment","target":{"reference_point":"machine"},"vector":list(m)}))
        s.c.append(("model.step.create",{"name":name,"procedure":{"type":"static"},"boundary_conditions":list(s.feet),"loads":l})); s.steps.append(name)
    def solve(s,more):
        try: r=run(s.c+list(more))
        finally: os.remove(s.f)
        return r[len(s.c):]
# the load list: name, what it is, gravity, force and moment at the machine (all with their factors)
def table():
    t=[]
    for a,gg in (('',1.35),('u',1.0)):
        for d in (1,-1): t.append(('Op%s%s'%('+' if d>0 else '-',a),'%.2f weight %s 1.5 operation'%(gg,'+' if d>0 else '−'),(0,0,-gg),(0,1.5*d*FP,0),(1.5*d*MT,0,0)))
    for d in (1,-1):
        for e in (1,-1): t.append(('Stop%s%s'%('+' if d>0 else '-','+' if e>0 else '-'),'weight %s stop torque %s push along the shaft'%('+' if d>0 else '−','+' if e>0 else '−'),(0,0,-1.),(e*FS,0,0),(d*MS,0,0)))
    for n,g in (('Tx+',(.8,0,-1)),('Tx-',(-.8,0,-1)),('Ty+',(0,.5,-1)),('Ty-',(0,-.5,-1))): t.append((n,'1.35 (weight %s %.1f g %s)'%('+' if max(g[:2])>0 else '−',max(abs(g[0]),abs(g[1])),'along' if g[0] else 'across'),tuple(1.35*x for x in g),(0,0,0),(0,0,0)))
    t.append(('Service','weight + operation',(0,0,-1.),(0,FP,0),(MT,0,0))); t.append(('Weight','weight',(0,0,-1.),(0,0,0),(0,0,0)))
    return [(n.replace('+','p').replace('-','m'),*x) for n,*x in t]
