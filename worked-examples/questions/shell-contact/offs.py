"""which side is offset? a flat strip cantilever pulled at its nodes: bends towards..."""
from flat import *
s=M(); N,_=s.grid(lambda u,v:[u,v,0],lin(0,100,10),lin(0,10,1),'quad4','P'); s.material(nu=0.); s.section('P',2.,offset=.25)
s.set('a',nodes=[N[0,0],N[0,1]]); s.fix('a'); s.set('b',nodes=[N[10,0],N[10,1]]); s.force('b',[1000,0,0])
s.c.append(("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":s.bc,"loads":s.ld})); n=len(s.c); r=run(s.c+[("solve.static",{"step":"S"}),("solve.probe",{"step":"S","nodes":[N[10,0]]})])[n:]
print('normal +z, offset +0.25, pulled at the nodes: the end moves',r[1]['nodes'][0]['displacement'][2])
