"""Hemisphere, radius 10, thickness 0.04, with an 18 degree hole at the top, pulled and pushed by 400 at four points of its edge; a quarter of it, in 20-node bricks with large movements. FC=... python3 hemi.py N [thickness]"""
import sys,os,math; sys.path[:0]=[os.path.dirname(os.path.abspath(__file__))+'/../..']; from fc import run
def hemi(n,t=.04,P=400.,inc=.1,hole=18.,red=True):
    N={}; c=[("model.units",{"system":"m-kg-s-N-Pa"})]; top=math.radians(90-hole)
    def nd(i,j,k):
        if (i,j,k) not in N: a=math.pi/2*i/(2*n); b=top*j/(2*n); r=10+t*(k-1)/2; N[i,j,k]=len(N)+1; c.append(("mesh.node.add",{"label":N[i,j,k],"xyz":[r*math.cos(b)*math.cos(a),r*math.cos(b)*math.sin(a),r*math.sin(b)]}))
        return N[i,j,k]
    o=[(0,0,0),(2,0,0),(2,2,0),(0,2,0),(0,0,2),(2,0,2),(2,2,2),(0,2,2),(1,0,0),(2,1,0),(1,2,0),(0,1,0),(1,0,2),(2,1,2),(1,2,2),(0,1,2),(0,0,1),(2,0,1),(2,2,1),(0,2,1)]; e=0
    for j in range(n):
        for i in range(n): e+=1; c.append(("mesh.element.add",{"label":e,"kind":"hex20","nodes":[nd(2*i+a,2*j+b,d) for a,b,d in o]}))
    S=lambda s,f:("model.set.create",{"name":s,"nodes":[v for k,v in N.items() if f(k)]})
    c+=[("model.set.create",{"name":"all","elements":list(range(1,e+1))}),S('x0',lambda k:k[0]==2*n),S('y0',lambda k:k[0]==0),("model.set.create",{"name":"one","nodes":[N[0,2*n,1]]}),("model.set.create",{"name":"A","nodes":[N[0,0,1]]}),("model.set.create",{"name":"B","nodes":[N[2*n,0,1]]}),
        ("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":6.825e7,"poisson":.3}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"},**({"formulation":{"integration":"reduced"}} if red else {})}),
        ("model.boundary_condition.create",{"name":"x0","type":"symmetry","target":{"set":"x0"},"plane":"x"}),("model.boundary_condition.create",{"name":"y0","type":"symmetry","target":{"set":"y0"},"plane":"y"}),("model.boundary_condition.create",{"name":"one","type":"displacement","target":{"set":"one"},"values":[None,None,0,None,None,None]}),
        ("model.load.create",{"name":"pull","type":"force","target":{"set":"A"},"vector":[P/2,0,0]}),("model.load.create",{"name":"push","type":"force","target":{"set":"B"},"vector":[0,-P/2,0]}),
        ("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.02,"max_increment":inc,"max_increments":400,"max_iterations":30},"boundary_conditions":["x0","y0","one"],"loads":["pull","push"]}),("solve.nonlinear",{"step":"S"}),("solve.probe",{"step":"S","nodes":[N[0,0,1],N[2*n,0,1]]})]
    r=run(c,threads=8,timeout=6000); a,b=r[-1]['nodes']; return a['displacement'][0],b['displacement'][1],len(r[-2]['increments'])
if __name__=='__main__': print(sys.argv[1:],hemi(int(sys.argv[1]),*map(float,sys.argv[2:])),flush=True)
