"""Case 58 of silent.md: a simply supported plate 100 x 100 x 1 mm (a quarter of it) in linear bricks buckles too late. FC=path/to/fieldcraft-cli python3 silent5.py"""
import sys,math; sys.path.insert(0,'..'); from fc import run
def REST(n,nz):
    """the middle of the thickness along the two outer edges, in the block's numbering"""
    m=n+1; return [1+i+m*(j+m*k) for k in range(nz+1) for j in range(m) for i in range(m) if k==nz//2 and (i==0 or j==0)]
def plate(kind,n,nz,**form):
    b,t=100.,1.; c=[[0,0,0],[50,0,0],[50,50,0],[0,50,0],[0,0,t],[50,0,t],[50,50,t],[0,50,t]]
    G=lambda n,*f:("model.set.create",{"name":n,"geometry":[{"body":"P","face":x} if x else {"body":"P"} for x in f]})
    bc=lambda n,s,v:("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":s},"values":v+[None]*(6-len(v))})
    r=run([("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"P","kind":kind,"corners":c,"divisions":[n,n,nz],"faces":{"6":"x0","4":"x1","3":"y0","5":"y1"}}),G('all',''),*[G(q,q) for q in ('x0','x1','y0','y1')],
      ("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":210e3,"poisson":.3}}),("model.section.create",{"name":"s","set":"all","material":"S","kind":{"type":"solid"},**({"formulation":form} if form else {})}),
      bc('sx','x1',[0]),bc('sy','y1',[None,0]),("model.set.create",{"name":"rest","nodes":REST(n,nz)}),bc('rest','rest',[None,None,0]),("model.load.create",{"name":"p","type":"pressure","set":"x0","magnitude":1}),
      ("model.step.create",{"name":"B","procedure":{"type":"buckle","modes":1},"boundary_conditions":['sx','sy','rest'],"loads":['p']}),("solve.buckle",{"step":"B"})])[-1]
    ex=4*math.pi**2*210e3/(12*.91)/b**2; print('%-6s %d x %d x %d %s: %.1f MPa, Bryan %.1f, %.2f times; says: %s'%(kind,n,n,nz,form,r['modes'][0]['load_factor'],ex,r['modes'][0]['load_factor']/ex,[w[:260] for w in r['warnings']]))
for n in (8,16,32): plate('hex8',n,2)
plate('hex8',16,2,incompatible_modes=True)
