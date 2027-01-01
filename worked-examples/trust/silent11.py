"""Case 69: a post that stands on a plate by one node, twisted by 100 N m. FC=path/to/fieldcraft-cli python3 silent11.py"""
import sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/..'); sys.dont_write_bytecode=True
from fc import run
for t in (5,10):
  for n in (4,8,16,32):
    L=200.; H=300.; d=20.; mid=(n//2)*(n+1)+n//2+1
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"P","kind":"quad4","corners":[[0,0,0],[L,0,0],[L,L,0],[0,L,0]],"divisions":[n,n],"edges":[{"corners":[i,i%4+1],"name":"e%d"%i} for i in (1,2,3,4)]}),
     ("mesh.node.add",{"label":99999,"xyz":[L/2,L/2,H]})]
    c+=[("model.set.create",{"name":"all","geometry":[{"body":"P","face":"area"}]}),("model.set.create",{"name":"rim","geometry":[{"body":"P","edge":"e%d"%i} for i in (1,2,3,4)]}),
     ("mesh.element.add",{"label":90000,"kind":"beam2","nodes":[mid,99999]}),("model.set.create",{"name":"post","elements":[90000]}),("model.set.create",{"name":"top","nodes":[99999]}),
     ("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":210000,"poisson":.3}}),
     ("model.section.create",{"name":"p","set":"all","material":"S","kind":{"type":"shell","thickness":t}}),
     ("model.section.create",{"name":"b","set":"post","material":"S","kind":{"type":"beam","profile":{"type":"circle","radius":d/2},"orientation":[1,0,0]}}),
     ("model.boundary_condition.create",{"name":"f","type":"fixed","target":{"set":"rim"}}),
     ("model.load.create",{"name":"T","type":"moment","target":{"set":"top"},"vector":[0,0,1e5]}),
     ("model.step.create",{"name":"s","procedure":{"type":"static"},"boundary_conditions":["f"],"loads":["T"]}),("solve.static",{"step":"s"}),("solve.probe",{"step":"s","nodes":[mid,99999]})]
    r=run(c); q=r[-1]['nodes']; G=210000/2.6; own=1e5*H/(G*3.14159265*d**4/32)
    # exact in-plane: disc of radius a in a plate turned by T: T/(4 pi G t)(1/a^2-1/R^2)
    a=d/2; ex=1e5/(4*3.14159265*G*t)*(1/a**2-1/(L/2)**2)
    print(t,n,q[0].get('xyz'),'foot turns',q[0]['rotation'][2],'top',q[1]['rotation'][2],'the post itself %.3e, plate round a stiff foot %.1e'%(own,ex),[w[:80] for w in r[-2].get('warnings',[])])
