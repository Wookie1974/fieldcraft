"""The same law on a ring (quad8, axisymmetric, through the thickness along Y), and a piece that is turned in space; and what the program says where the law does not act."""
from piece import *
import math
n=len(PATH); M=max(PATH); lp=[[0,0]]+[[(i+1)/n,p/M] for i,p in enumerate(PATH)]
c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"G","kind":"quad8","corners":[[50,0,0],[60,0,0],[60,2,0],[50,2,0]],"divisions":[4,1],"edges":[{"corners":[1,2],"name":"lo"},{"corners":[3,4],"name":"hi"}]})]
c+=[("model.set.create",{"name":s,"geometry":[{"body":"G",**({"edge":s} if s!='all' else {})}]}) for s in ('all','lo','hi')]
c+=[("model.material.create",{"name":"Fibre","elastic":{"type":"isotropic","young":300,"poisson":.25},"gasket":{**G,"normal":[0,1,0]}}),("model.section.create",{"name":"g","set":"all","material":"Fibre","kind":{"type":"axisymmetric"}}),("model.boundary_condition.create",{"name":"held","type":"fixed","target":{"set":"lo"}}),("model.load.create",{"name":"p","type":"pressure","set":"hi","magnitude":M}),
    ("model.step.create",{"name":"P","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"load_path":lp,"initial_increment":.5/n,"max_increment":.5/n},"boundary_conditions":["held"],"loads":["p"],"output":["displacement","stress"]})]
r=run(c+[("solve.nonlinear",{"step":"P"})])[-1]; inc=[x for x in r['increments'] if x.get('converged',True)]; fr=turns(inc)
q=run(c+[("solve.nonlinear",{"step":"P"})]+[("solve.probe",{"step":"P","at":[[55,2,0]],"frame":i+1}) for i in fr])[-len(fr):]; got=[-x['nodes'][0]['displacement'][1]/2 for x in q]; want=hand(PATH); print('ring',[round(x,5) for x in got],'largest difference %.1e'%max(abs(a-b) for a,b in zip(got,want)))
for what,chg in (('large displacements',dict(nonlinear_geometry=True)),('linear step',None)):
    d=list(c)
    if chg: d[-1]=(d[-1][0],{**d[-1][1],"procedure":{**d[-1][1]["procedure"],**chg}}); s=("solve.nonlinear",{"step":"P"})
    else: d[-1]=(d[-1][0],{"name":"P","procedure":{"type":"static"},"boundary_conditions":["held"],"loads":["p"]}); s=("solve.static",{"step":"P"})
    try: print(what,'| solves:',run(d+[s])[-1]['warnings'])
    except SystemExit as e: print(what,'|',' '.join(str(e).split())[:300])
for bad in ({"loading":[{"strain":.02,"stress":40}]},{"unloading":[]},{"loading":[{"strain":.02,"stress":4},{"strain":.01,"stress":9}]},{"normal":[0,0,0]}):
    try: run([("model.units",{"system":"mm-t-s-N-MPa"}),("model.material.create",{"name":"F","elastic":{"type":"isotropic","young":300,"poisson":.25},"gasket":{**G,**bad}})]); print('taken!',bad)
    except SystemExit as e: print('refused:',' '.join(str(e).split())[:260])
