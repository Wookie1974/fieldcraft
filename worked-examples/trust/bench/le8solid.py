from c4 import *
def le8(n,m=4,t=.01,p_in=True):
    R,q=.25,.0625; th=math.asin(.6)
    def pt(s,z):  # s in 0..3 along the three pieces; z offset outward
        if s<=1: return (.25+z,.5*s)
        if s<=2: a=(pi/2+th)*(s-1); return (.1875+(q+z)*math.cos(a),.5+(q+z)*math.sin(a))
        a=-pi/2+th-th*(s-2); return ((R-z)*math.cos(a) if s<3 else 0.,.75+(R-z)*math.sin(a))
    S=[i/(2*n)/2 for i in range(4*n)]+[1+i/(2*n) for i in range(2*n)]+[2+i/(2*n) for i in range(2*n+1)]; N={}; c=[units()]
    for i,s in enumerate(S):
        for j in range(2*m+1):
            if i%2 and j%2: continue
            N[i,j]=len(N)+1; c.append(("mesh.node.add",{"label":N[i,j],"xyz":[*pt(s,t*(j/(2*m)-.5)),0]}))
    k=0; inner=[]; at={}
    for i in range(0,len(S)-2,2):
        for j in range(0,2*m,2):
            k+=1; q8=[(i,j),(i,j+2),(i+2,j+2),(i+2,j)]; q8=[(i,j),(i+2,j),(i+2,j+2),(i,j+2)]; 
            o=[q8[0],q8[3],q8[2],q8[1]]; mid=[tuple((a+b)//2 for a,b in zip(o[z],o[(z+1)%4])) for z in range(4)]
            c.append(("mesh.element.add",{"label":k,"kind":"quad8","nodes":[N[x] for x in o+mid]}))
            if j==0: inner.append({"element":k,"edge":4})
    D=S.index(2.0); ax=[N[len(S)-1,j] for j in range(2*m+1)]; ft=[N[0,j] for j in range(2*m+1)]
    c+=[("model.set.create",{"name":"all","elements":list(range(1,k+1))}),("model.set.create",{"name":"in","edges":inner}),("model.set.create",{"name":"ax","nodes":ax}),("model.set.create",{"name":"ft","nodes":ft}),mat(210e9,.3),sec({"type":"axisymmetric"}),
       ("model.boundary_condition.create",{"name":"ax","type":"displacement","target":{"set":"ax"},"values":[0,None,None,None,None,None]}),("model.boundary_condition.create",{"name":"ft","type":"displacement","target":{"set":"ft"},"values":[None,0,None,None,None,None]}),
       ("model.load.create",{"name":"p","type":"pressure","set":"in","magnitude":1e6}),step({"type":"static"},["ax","ft"],["p"]),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","nodes":[N[D,2*m],N[D,0],N[0,2*m]]})]
    r=run(c); return [[round(x/1e6,2) for x in n['stress'][:3]] for n in r[-1]['nodes']]
for n in (20,40): print(n,le8(n))
