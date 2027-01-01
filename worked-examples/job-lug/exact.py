"""The pin against an exact solution: a round pin in a hole of a very wide plate, same steel, no friction, elastic (A. Persson, On the Stress Distribution of Cylindrical Elastic Bodies in Contact, Chalmers, 1964).
b = tan(half the angle of contact / 2). The pressure formula was checked with our own series (Michell's solutions for the hole and the pin): with it the gap is zero all along the contact. The factor in `load` comes from that series."""
from job import *
import model
sg=model.seg; model.seg=lambda a,b,n,q=1.: sg(a,b,n,300. if q==6. else q)   # the wide plate needs small elements at the hole
def integ(f,a,b,n=4000):
    h=(b-a)/n; return sum(f(a+(i+.5)*h) for i in range(n))*h
L=lambda b,t: math.log((math.sqrt(b*b+1)+math.sqrt(max(b*b-t*t,0)))/(math.sqrt(b*b+1)-math.sqrt(max(b*b-t*t,0))))
def load(b): # E times the clearance at the radius over the load per mm of thickness
    I=integ(lambda t:L(b,t)/(1+t*t),-b,b); return 2/math.pi*(1-b*b)/b/b-I/(math.pi**2*b*b*(1+b*b))
def p(b,phi):  # p R/Q
    y=math.tan(phi/2)
    if abs(y)>=b: return 0.
    return 2/math.pi/math.sqrt(b*b+1)*math.sqrt(b*b-y*y)/(1+y*y)+L(b,y)/(2*math.pi*b*b*(1+b*b))
def solve(x):
    lo,hi=1e-3,1.3
    for _ in range(60):
        m=(lo+hi)/2; lo,hi=(m,hi) if load(m)>x else (lo,m)
    return lo
def ring(b,phi,nu=.3):
    """ring stress at the hole's edge, s R/Q: -p + 2 p0 + (3-nu)/2 cos(phi)/pi (Michell's series for a hole in a wide plate, p0 the mean pressure round the hole)"""
    e=2*math.atan(b); p0=integ(lambda f:p(b,f),0,e)/math.pi
    return -p(b,phi)+2*p0+(3-nu)/2/math.pi*math.cos(phi)
def go(d0,F,n,half=800.,flat=False):
    """a pin of 35 in a hole d0 of a wide plate, elastic, plane stress (free faces, one element through a thin plate)"""
    t=1.; j=Joint(); dr=(d0-D)/2; a=dr+.5*dr*(math.pi/n)**2; j.plate('lug',1,0.,t,d0,half,half,half+60,round_=True,n=(n//2,n),nz=1); hole=j.hole['lug']; j.pin(D,None,a,[0.,t],n=(max(6,n//5),n)); j.finish()
    j.nodes('y0',lambda x,y,z:abs(y)<1e-5); j.nodes('z0',lambda x,y,z:True if flat else abs(z)<1e-5); j.nodes('weld',lambda x,y,z:x<-half-60+1e-4 or x>0 and math.hypot(x,y)>half-1e-3,'lug'); j.faces('hole',hole); j.steel('S',E); j.section('lug','S'); j.section('pin','S')
    j.nodes('core',lambda x,y,z:max(abs(x-a),abs(y))<D/4+1e-4,'pin'); j.faces('skin',[f for f,i,q,k in j.skin]); j.contact('c','hole','skin',0.)
    j.bc=[j.hold('y0',(None,0,None)),j.hold('z0',(None,None,0)),j.hold('weld',(0,None,None))]
    j.step('A',j.bc+[j.hold('touch',(.005,None,None),'core')],nonlinear_geometry=False,max_iterations=60); j.c.append(("model.load.create",{"name":"F","type":"force","target":{"set":"core"},"vector":[F/2,0,0]})); j.step('B',j.bc,['F'],after='A',nonlinear_geometry=False,max_iterations=60,initial_increment=.25)
    e=[i+1 for i,x in enumerate(j.m.xyz) if j.owner[i]=='lug' and abs(math.hypot(x[0],x[1])-d0/2)<1e-4 and x[2]<1e-4]
    r=j.solve([("solve.nonlinear",{"step":q}) for q in 'AB']+[("solve.probe",{"step":"B","nodes":e})])
    if isinstance(r,str): print(d0,F,n,'stops',r[:300]); return
    pts=[]
    for x in r[2]['nodes']:
        X=j.m.xyz[x['node']-1]; g=math.atan2(X[1],X[0]); s=x['stress']; c,q=math.cos(g),math.sin(g); pts.append((math.degrees(g),s[0]*q*q+s[1]*c*c-2*s[3]*q*c,-(s[0]*c*c+s[1]*q*q+2*s[3]*q*c)))
    pts.sort(); Es=E/(1-NU**2) if flat else E; Q=F/t; b=solve(Es*dr/Q); pm=p(b,0)*Q/(D/2)
    # with no clearance R is the same for both; in a loose hole the exact theory takes the mean
    P=r[1]['contacts'][0]['max_pressure']['value']; h=hertz(F/1e3,d0,t=t)[0] if flat and dr else 0
    top=max(pts,key=lambda v:v[1]); R=D/2; print('   ring stress exact %.1f at the edge of the contact, %.1f at 90'%(ring(b,2*math.atan(b)+1e-6)*Q/R,ring(b,math.pi/2)*Q/R)); print('hole %g, %d round: clearance measure %.3f, contact to %.0f deg; pressure %.1f, exact %.1f with R pin, %.1f with R hole (%+.1f %%) %s; ring stress largest %.1f at %.0f deg, %.1f at 90; pressure from stress at 0: %.1f'%(d0,n,Es*dr/Q,math.degrees(2*math.atan(b)),P,pm,pm*D/d0,100*(P/pm-1),'Hertz %.1f'%h if h else '',top[1],top[0],min(pts,key=lambda v:abs(v[0]-90))[1],pts[0][2]),flush=True); return pts,b
if __name__=='__main__':
    for d0 in (35.,35.5,36.5,40.):
        for n in (48,96): go(d0,6400.,n)
