"""Case 60 of silent.md: a sheet 100 x 20 x 1 mm pulled in its plane with 200 N (10 MPa) in total on its end edge. FC=path/to/fieldcraft-cli python3 silent7.py"""
import sys; sys.path.insert(0,'..'); from fc import run
G=lambda n,*g:("model.set.create",{"name":n,"geometry":[{"body":"P",**x} for x in g]})
for name,bias in (('even',1),('elements 1 to 4',4),('elements 1 to 8',8)):
    r=run([("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"P","kind":"quad4","corners":[[0,0,0],[100,0,0],[100,20,0],[0,20,0]],"divisions":[20,6],"bias":[1,bias],"edges":[{"corners":[1,4],"name":"root"},{"corners":[2,3],"name":"tip"}]}),G('all',{}),G('root',{"edge":"root"}),G('tip',{"edge":"tip"}),
      ("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":210e3,"poisson":0}}),("model.section.create",{"name":"s","set":"all","material":"S","kind":{"type":"shell","thickness":1}}),("model.boundary_condition.create",{"name":"c","type":"fixed","target":{"set":"root"}}),
      ("model.load.create",{"name":"F","type":"force","target":{"set":"tip"},"vector":[200,0,0]}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["c"],"loads":["F"]}),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","at":[[50,0,0],[50,20,0]]})])
    print('  %-16s stress halfway at the two sides: %.2f and %.2f MPa; says: %s'%(name,*[n['stress'][0] for n in r[-1]['nodes']],[w[:200] for w in r[-2]['warnings']]))
