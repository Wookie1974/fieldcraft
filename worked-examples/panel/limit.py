"""The panel with a perfectly plastic material: the limit load is the net section times the yield stress (F. A. Gaydon, A. W. McCrum, J. Mech. Phys. Solids 2:156, 1954, for a hole in a strip under plane stress)."""
import hole; from hole import *
import json,copy
def lim(nth,full=False,q='C3D20R'):
    keep=hole.run; box={}
    def grab(c,f): box['c']=c; raise KeyboardInterrupt
    hole.run=grab
    try: solve([(.00447,50000),(1.,50000.01)],nth=nth,loads=[1],q=q)
    except KeyboardInterrupt: pass
    hole.run=keep; c=[x for x in box['c'] if not x[0].startswith(('solve','model.step','model.load'))]
    for x in c:
        if x[0]=='model.material.create': x[1]['plastic']={"type":"bilinear","yield_stress":50000.}
    for x in c:
        if full and x[0]=='model.section.create': x[1].pop('formulation',None)
    c.append(("model.boundary_condition.create",{"name":"pull","type":"displacement","target":{"set":"end"},"values":[None,.4,None,None,None,None]}))
    m=Mesh(); xyz=[tuple(map(float,l.split(',')[1:4])) for l in open('hole.inp').read().split('*')[2 if '*Heading' in open('hole.inp').read() or '*HEADING' in open('hole.inp').read() else 1].splitlines()[1:] if l.strip()]
    c.insert(-1,("model.set.create",{"name":"end","nodes":[i+1 for i,p in enumerate(xyz) if abs(p[1]-L)<1e-6]}))
    c+=[("model.step.create",{"name":"C","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":.05,"max_increment":.05,"max_iterations":30},"boundary_conditions":["sx","sy"]+(["sz"] if q[1]=="3" else [])+["pull"],"loads":[]}),("solve.nonlinear",{"step":"C"}),("results.reactions",{"step":"C","sets":["end"]})]
    r=run(c,'limit.json'); P=r[-1]['sets'][0]['force'][1]; print(nth,'divisions,',q,'full' if full else 'reduced','integration: load %.0f lbf over net section x yield %.0f: %.4f'%((2 if q[1]=='P' else 4)*abs(P),NET*5e4,(2 if q[1]=='P' else 4)*abs(P)/(NET*5e4)),r[-2].get('warnings'),len(m.xyz) if 0 else len(xyz),flush=True)
import sys; QS=[("C3D20R",False),("C3D20R",True),("CPS8R",False),("CPS8",False),("CPS4",False)]
for n in map(int,sys.argv[1:] or (12,24,48)):
    for q,f in QS: lim(n,f,q)
