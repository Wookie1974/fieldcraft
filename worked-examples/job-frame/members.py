"""The frame drawn with beams on the middle lines of its tubes, and each member against the Eurocode sheet for tubes (steel/tube.py). Every load combination; forces at the ends of pieces of about 50 mm. `python3 members.py`, or with FEET=150,700,1300,1850. HELD=1: the feet also keep the rails from turning."""
from model import *; sys.path.insert(0,HERE+'/../steel'); from tube import Tube,check
def beams():
    held=bool(os.environ.get('HELD')); nodes={}; c=[("model.units",{"system":"mm-t-s-N-MPa"})]; els={'rail':[],'cross':[],'stub':[]}; E_=[]
    def nd(*p):
        p=tuple(round(v,4) for v in p)
        if p not in nodes: nodes[p]=len(nodes)+1; c.append(("mesh.node.add",{"label":nodes[p],"xyz":list(p)}))
        return nodes[p]
    def line(part,pts):
        for a,b in zip(pts,pts[1:]): E_.append((part,nd(*a),nd(*b))); els[part].append(len(E_))
    for y in (-YR,YR): line('rail',[(x,y,0) for x in cuts(0,LX,50,*XC,*FEET)])
    for x in XC: line('cross',[(x,y,0) for y in cuts(-YR,YR,50,-PAD,PAD)])
    for x in XC[1:3]:
        for y in (-PAD,PAD): line('stub',[(x,y,0),(x,y,C+T/2)])
    c+=[("mesh.element.add",{"label":i+1,"kind":"beam2","nodes":[a,b]}) for i,(_,a,b) in enumerate(E_)]
    c.append(("model.material.create",{"name":"S235","density":RHO,"elastic":{"type":"isotropic","young":E,"poisson":NU}}))
    for p,o in (('rail',[0,0,1]),('cross',[0,0,1]),('stub',[1,0,0])): c+=[("model.set.create",{"name":p,"elements":els[p]}),("model.section.create",{"name":p,"set":p,"material":"S235","kind":{"type":"beam","profile":{"type":"box","width":B,"height":B,"thickness":T},"orientation":o}})]
    feet=[]
    for k,x in enumerate(FEET):
        for y in (-YR,YR): n='%s%s'%('ABCD'[k],'LR'[y>0]); feet.append(n); c+=[("model.set.create",{"name":n,"nodes":[nd(x,y,0)]}),("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":[0,0,0,None,0 if held else None,None]})]
    c+=[("model.set.create",{"name":"pads","nodes":[nd(x,y,C+T/2) for x in XC[1:3] for y in (-PAD,PAD)]}),("model.reference_point.create",{"name":"machine","xyz":[LX/2,0,ZM]}),("model.coupling.create",{"name":"base","reference_point":"machine","set":"pads","kind":"kinematic","dofs":[1,2,3]}),("model.mass.create",{"name":"machine","target":{"reference_point":"machine"},"mass":MASS,"inertia":[*JM,0,0,0]})]
    return c,feet,els
if __name__=='__main__':
    c,feet,els=beams(); tab=[t for t in table() if t[0] not in('Service','Weight')]; s=Frame.__new__(Frame); s.c,s.feet,s.steps=c,feet,[]
    for n,_,g,f,m in tab: Frame.case(s,n,g,f,m)
    k=len(c); c+=[x for n in s.steps for x in (("solve.static",{"step":n}),("solve.probe",{"step":n,"elements":els['rail']+els['cross']}))]; q=run(c)[k:]
    tube=Tube(B,B,T,cold=True); L=dict(rail=max(b-a for a,b in zip(FEET,FEET[1:])),cross=2*YR); best={}; rail=set(els['rail'])
    for i,(n,*_) in enumerate(tab):
        for e in q[2*i+1]['elements']:
            part='rail' if e['element'] in rail else 'cross'
            for a in e['ends']:
                a=dict(zip(('N','V_y','V_z','T','M_y','M_z'),a))                # tension is positive here
                r=check(tube,FY,-a['N'],a['M_y'],a['M_z'],a['V_z'],a['V_y'],a['T'],Ly=L[part],Lz=L[part]); el=(abs(a['N'])/tube.A+(abs(a['M_y'])+abs(a['M_z']))*B/2/tube.Iy); best[part]=max(best.get(part,(0,)),(r['use'],n,max((v,w) for w,v in r.items() if w in('strength','in plane (6.61)','sideways (6.62)'))[1],r['strength'],{w:round(a[w]/(1e3 if w[0] in'NV' else 1e6),2) for w in ('N','V_y','V_z','T','M_y','M_z')},round(el)),key=lambda v:v[0])
    for p,b in best.items(): print('%-6s use %.2f in %s (%s; strength alone %.2f); kN and kN m: %s; bending and force alone %d MPa'%(p,*b))
