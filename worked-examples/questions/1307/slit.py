"""Slit ring plate (radii 6 and 10, thickness 0.03), one side of the slit clamped, the other lifted by 0.8 per length, in 20-node bricks with large movements. FC=... python3 slit.py NR NT [factor]"""
import sys,os,math; sys.path[:0]=[os.path.dirname(os.path.abspath(__file__))+'/../..']; from fc import run
def slit(nr,nt,E=21e6,q=.8,t=.03,red=True,inc=.05,turn=None):
    Z=[-t/2,0,t/2]; N={}; c=[("model.units",{"system":"m-kg-s-N-Pa"})]; Q=turn or (lambda p:p)
    def nd(i,j,k):
        if (i,j,k) not in N: r=6+4*i/(2*nr); a=2*math.pi*j/(2*nt); N[i,j,k]=len(N)+1; c.append(("mesh.node.add",{"label":N[i,j,k],"xyz":Q([r*math.cos(a),r*math.sin(a),Z[k]])}))
        return N[i,j,k]
    o=[(0,0,0),(2,0,0),(2,2,0),(0,2,0),(0,0,2),(2,0,2),(2,2,2),(0,2,2),(1,0,0),(2,1,0),(1,2,0),(0,1,0),(1,0,2),(2,1,2),(1,2,2),(0,1,2),(0,0,1),(2,0,1),(2,2,1),(0,2,1)]; e=0
    for j in range(nt):
        for i in range(nr): e+=1; c.append(("mesh.element.add",{"label":e,"kind":"hex20","nodes":[nd(2*i+a,2*j+b,d) for a,b,d in o]}))
    root=[v for (i,j,k),v in N.items() if j==0]; w=[1,4,1]; F={}
    for i in range(nr):
        for a in range(3): v=N[2*i+a,2*nt,1] if (2*i+a,2*nt,1) in N else None; F[2*i+a]=F.get(2*i+a,0)+q*4/nr*w[a]/6
    # on the two faces' nodes, as the middle has none between corners
    L={}
    for i,f in F.items():
        ks=[k for k in (0,2) if (i,2*nt,k) in N]
        for k in ks: L[N[i,2*nt,k]]=f/len(ks)
    up=Q([0,0,1]) if turn else [0,0,1]
    c+=[("model.set.create",{"name":"all","elements":list(range(1,e+1))}),("model.set.create",{"name":"root","nodes":root}),("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":0.}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"},**({"formulation":{"integration":"reduced"}} if red else {})}),("model.boundary_condition.create",{"name":"h","type":"fixed","target":{"set":"root"}})]
    ld=[]
    for n_,f in enumerate(sorted(set(round(x,12) for x in L.values()))): s="l%d"%n_; ld.append(s); c+=[("model.set.create",{"name":s,"nodes":[a for a,x in L.items() if round(x,12)==f]}),("model.load.create",{"name":s,"type":"force","target":{"set":s},"vector":[f*u for u in up],"distribution":"per_node"})]
    c+=[("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.01,"max_increment":inc,"max_increments":400,"max_iterations":30},"boundary_conditions":["h"],"loads":ld}),("solve.nonlinear",{"step":"S"}),("solve.probe",{"step":"S","nodes":[N[0,2*nt,0],N[2*nr,2*nt,0]]})]
    r=run(c,threads=8,timeout=6000); u=[sum(a*b for a,b in zip(n['displacement'],up)) for n in r[-1]['nodes']]; return u,len(r[-2]['increments']),r[-2]['max_displacement']['value']
if __name__=='__main__': print(sys.argv[1:],slit(int(sys.argv[1]),int(sys.argv[2])),flush=True)
