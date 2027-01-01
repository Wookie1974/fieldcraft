"""The joint with a gasket that is soft when pressed and stiff when let go, in one run: tightened, then under pressure. Needs a tool built from our branch claude/gasket."""
import os,sys; from job import *
CURVES={'straight':{"loading":[{"strain":.1,"stress":50.}],"unloading":[{"stress":0.,"modulus":3000.}]}}        # as in job.py and release.py: 500 pressed, 3000 let go; a maker's curve goes in the same way
STEP=float(os.environ.get("STEP",".1"))      # share of the movement or pressure put on at a time
def joint(size,law,ends,P,mfe):
    c=model(size,size/2,500.,'tie'); i=[k for k,x in enumerate(c) if x[0]=='model.material.create' and x[1]['name']=='Fibre'][0]; c[i]=(c[i][0],{**c[i][1],"gasket":CURVES[law]})
    N={"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":STEP,"max_increment":STEP,"max_iterations":15,"line_search":True}; bc=['x0','y0','g0','u']; S=("solve.nonlinear",)
    z=TG/2+T; out=["displacement","stress","reaction_force"]
    L=lambda n,f,r0,z0,r1,z1,a,m: ("results.path",{"step":n,"field":f,"points":[[r0*math.cos(math.radians(a)),r0*math.sin(math.radians(a)),z0],[r1*math.cos(math.radians(a)),r1*math.sin(math.radians(a)),z1]],"samples":m})
    ask=lambda n: [("solve.nonlinear",{"step":n,"max_factor_entries":mfe}),("results.reactions",{"step":n,"sets":["ends","g0"]})]+[L(n,"stress_zz",GI+.3,TG/4,GO-.3,TG/4,a,21) for a in (22.5,45.)]+[L(n,"stress_zz",r,z+.5,r,z+30,45.,60) for r in (RP-.02,RI+.02)]
    c+=[("model.boundary_condition.create",{"name":"u","type":"displacement","target":{"set":"ends"},"values":[None,None,-ends,None,None,None]})]+pressure(P)
    c+=[("model.step.create",{"name":"Tight","procedure":{**N,"initial_increment":1.,"max_increment":1.} if law=="straight" else N,"boundary_conditions":bc,"loads":[],"output":out})]; k=1
    if P: c+=[("model.step.create",{"name":"Press","procedure":{**N,"continues_from":"Tight"},"boundary_conditions":bc,"loads":LOADS,"output":out})]; k=2
    q=run(c+[x for n in ('Tight','Press')[:k] for x in ask(n)],timeout=6000); m=len(ask('x')); return [q[len(q)-m*(k-i):len(q)-m*(k-i-1) or None] for i in range(k)]
def say(n,a):
    f=[x['force'][2] for x in a[1]['sets']]; g=[[-v for v in x['values']] for x in a[2:4]]; w=[x['values'] for x in a[4:6]]; at=lambda d: min(range(60),key=lambda k:abs(.5+k*29.5/59-d))
    print('%s: bolt %.2f kN; gasket inner / middle / outer: at a bolt %.1f %.1f %.1f, between %.1f %.1f %.1f; bending in the pipe 2, 4, 8 mm above %s'%(n,abs(f[0])/2e3,g[0][0],g[0][10],g[0][-1],g[1][0],g[1][10],g[1][-1],[round((w[0][at(d)]-w[1][at(d)])/2) for d in (2,4,8)]),[x[:120] for x in a[0]['warnings'] if 'tie' not in x][:3],flush=True)
if __name__=='__main__':
    law=sys.argv[1] if sys.argv[1:] else 'straight'; size=float(sys.argv[2]) if sys.argv[2:] else 10.; P=float(os.environ.get('P','4')); mfe=int(float(os.environ.get('MFE','8e8'))); F=30.
    d=.1366; 
    for _ in range(0 if law=='straight' else 3):                    # the bolt ends are moved until each bolt pulls 30 kN
        b=abs(joint(size,law,d,0,mfe)[0][1]['sets'][0]['force'][2])/2e3; print('   moved %.4f mm: %.2f kN'%(d,b),flush=True); d2,b2=(d,b) if _==0 else (d2,b2); nd=d*F/b if _==0 else d+(F-b)*(d-d2)/(b-b2) if abs(b-b2)>1e-9 else d; d2,b2,d=d,b,nd
    for n,a in zip(('Tight','Under pressure'),joint(size,law,d,P,mfe)): say(n,a)
