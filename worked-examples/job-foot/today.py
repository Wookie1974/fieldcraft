"""The foot on today's version: without friction. Held sideways at one place, and two soft springs carry the post until the plate has touched."""
from job import *
def hold(f):
    f.c+=[("model.set.create",{"name":"one","nodes":[i+1 for i,p in enumerate(f.m.xyz) if abs(p[0])<1e-3 and abs(p[2]-T)<1e-3 and p[1]<1e-3]}),("model.boundary_condition.create",{"name":"one","type":"displacement","target":{"set":"one"},"values":[0]+[None]*5})]; f.bc.append("one")
    for d,k in ((3,100.),(5,1e7)): f.c.append(("model.spring.create",{"name":"soft%d"%d,"type":"spring","stiffness":k,"first":{"reference_point":"load"},"direction":{"dof":d}}))
if __name__=='__main__': f=Foot(1,N=50e3,mu=0); hold(f); f.solve(); f.tell('bridge empty, no friction')
