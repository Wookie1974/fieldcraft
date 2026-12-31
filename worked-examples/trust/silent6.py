"""Case 59 of silent.md: a bar 100 x 20 x 10 mm pulled with 20 kN (100 MPa), the force given in total on picked nodes or on the face. FC=path/to/fieldcraft-cli python3 silent6.py"""
import os,sys,tempfile; sys.path.insert(0,'..'); from fc import run,Mesh
def bar(name,Z,quadratic,face):
    m=Mesh(); m.hexes(lambda u,v,w:(100*u,20*v,10*w),10,2,Z,'bar',quadratic); f=tempfile.mktemp(suffix='.inp'); m.write(f); at=lambda x:[i+1 for i,p in enumerate(m.xyz) if abs(p[0]-x)<1e-6]
    ends=set(at(100)); FACE={3:None}; faces=[]
    for (k,p),els in m.el.items():
        for l,n in els:
            if len([q for q in n[:8] if q in ends])==4: faces.append({"element":l,"face":4})          # the element's face at its larger x
    r=run([("model.units",{"system":"mm-t-s-N-MPa"}),("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":210e3,"poisson":.3}}),("model.section.create",{"name":"s","set":"bar","material":"S","kind":{"type":"solid"}}),
      ("model.set.create",{"name":"root","nodes":at(0)}),("model.set.create",{"name":"end",**({"faces":faces} if face else {"nodes":sorted(ends)})}),("model.boundary_condition.create",{"name":"c","type":"fixed","target":{"set":"root"}}),
      ("model.load.create",{"name":"F","type":"force","target":{"set":"end"},"vector":[20000,0,0],"distribution":"total"}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["c"],"loads":["F"]}),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","at":[[50,10,0],[50,10,10]]})]); os.remove(f)
    print('  %-34s %-5s stress halfway, underneath %.1f and on top %.1f MPa; says: %s'%(name,'face' if face else 'nodes',*[n['stress'][0] for n in r[-1]['nodes']],[w[:210] for w in r[-2]['warnings']]))
for name,Z,q in (('even layers, linear',4,False),('even layers, quadratic',4,True),('finer at the bottom, linear',[0,.1,.2,.4,1],False),('finer at the bottom, quadratic',[0,.1,.2,.4,1],True)):
    for face in (False,True): bar(name,Z,q,face)
