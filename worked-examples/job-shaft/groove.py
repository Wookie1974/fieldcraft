"""Exact: torsion of a round shaft (radius a) with a semicircular groove (radius b, centre on the surface) along it. Timoshenko & Goodier, Theory of Elasticity: phi = G theta/2 (r^2-b^2)(2 a cos(psi)/r - 1), largest shear G theta (2a-b) at the bottom of the groove."""
from keyway import *
def exact(a,b,n=2000):
    s=0
    for i in range(n):
        p=-math.pi/2+math.pi*(i+.5)/n; R=2*a*math.cos(p)
        if R<=b: continue
        F=lambda r:2*a*math.cos(p)*r**3/3-r**4/4-b*b*(2*a*math.cos(p)*r-r*r/2)
        s+=(F(R)-F(b))*math.pi/n
    J=s; return (2*a-b)/J/(16/math.pi/(2*a)**3)         # T = 2 * int phi dA = G theta s
if __name__=='__main__':
    a,b,L=24.,4.,152.; c=[{"command":"solid.cylinder","params":{"base":[-L/2,0,0],"axis":"X","radius":a,"height":L,"body_name":"Shaft"}},{"command":"solid.cylinder","params":{"base":[-L/2-5,0,a],"axis":"X","radius":b,"height":L+10,"operation":"cut","targets":["Shaft"]}}]
    json.dump({"commands":c},open('groove.json','w')); assert subprocess.run([SC,'run','groove.json','--out','groove.step','--quiet']).returncode==0
    print('exact factor %.4f'%exact(a,b))
    for size,fine in ((8,1.2),(8,.8)):
        C=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":H+'/groove.step'}),("mesh.size.growth",{"rate":.4}),("mesh.size.set",{"name":"g","size":fine,"sphere":{"center":[0,0,a-b],"radius":4}}),("mesh.tet.generate",{"size":size,"order":"quadratic"}),("model.set.create",{"name":"all","geometry":[{"body":"Shaft"}]}),("model.material.create",{"name":"m","elastic":{"type":"isotropic","young":210000,"poisson":.3}}),("model.section.create",{"name":"s","set":"all","material":"m","kind":{"type":"solid"}})]
        p=H+'/g.inp'; run(C+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":[],"loads":[]}),("deck.write",{"format":"abaqus","path":p,"units":"mm-t-s-N-MPa"})]); n,_=deck(p); os.remove(p)
        S=lambda k,f:C.append(("model.set.create",{"name":k,"nodes":[i for i,q in n.items() if f(q)]})); S('A',lambda q:q[0]<-L/2+.01); S('B',lambda q:q[0]>L/2-.01); S('g',lambda q:abs(q[0])<4 and abs(math.hypot(q[1],q[2]-a)-b)<.02)
        T=1e5; t0=16*T/math.pi/d**3
        C+=[("model.boundary_condition.create",{"name":"f","type":"fixed","target":{"set":"A"}}),("model.reference_point.create",{"name":"P","xyz":[L/2,0,0],"label":9000001}),("model.coupling.create",{"name":"k","reference_point":"P","set":"B","kind":"distributing"}),("model.load.create",{"name":"t","type":"moment","target":{"reference_point":"P"},"vector":[T,0,0]}),("model.step.create",{"name":"T","procedure":{"type":"static"},"boundary_conditions":["f"],"loads":["t"]}),("solve.static",{"step":"T","max_factor_entries":1200000000}),("solve.probe",{"step":"T","set":"g"})]
        r=run(C); v=sorted((principal(q['stress'])[0]/t0 for q in r[-1]['nodes']),reverse=True); near=[principal(q['stress'])[0]/t0 for q in r[-1]['nodes'] if abs(n[q['node']][1])<.6]
        print(size,fine,r[-2]['dofs'],'highest %.4f, mean at the bottom %.4f (%d nodes)'%(v[0],sum(near)/len(near),len(near)),flush=True)
