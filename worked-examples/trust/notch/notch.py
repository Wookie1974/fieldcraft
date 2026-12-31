"""Fatigue life at the edge of a hole: a plate 100 wide with a hole of 20, pulled to and fro. The plate is held flat on both faces, so the stress at the hole is that of the plane problem: gross stress times Ktg,
Ktg = Ktn/(1 - d/W), Ktn = 2 + 0.284(1-d/W) - 0.600(1-d/W)^2 + 1.32(1-d/W)^3 (Heywood 1952, as in Peterson's Stress Concentration Factors, chart 4.1)."""
import sys,os,math,json,subprocess; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/../..'); from fc import run
D=H+'/plate.solidcraft'   # a quarter of the plate, 150 x 50 x 4 with the hole at the corner
R,W2,L2,T=10.,50.,150.,4.
x=1-R/W2; Ktg=(2+.284*x-.6*x*x+1.32*x**3)/x; sf,b=900.,-.09   # Basquin
S=60.; Sa=Ktg*S; N=.5*(Sa/sf)**(1/b); print('Ktg %.3f, stress %.1f MPa, life %.3g cycles'%(Ktg,Sa,N))
g=run([("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":D}),("geometry.bodies",{})])[-1]
F={}
for f in g[0]['faces']:
    c=f.get('centre') or f.get('center') or f.get('point'); F[f['name']]=f
if '-l' in sys.argv: print(json.dumps(g[0]['faces'])[:2500]); sys.exit()
x0,y0,x1,z0,z1=['F1:-x'],['F1:-y'],['F1:+x'],['F1:-z'],['F1:+z']; hole=[n for n in F if n.startswith('F2')]
ref=lambda l:[{"body":"P","face":n} for n in l]
def go(mesh,what,form=None,avg=None):
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":D}),*mesh,("model.set.create",{"name":"all","geometry":[{"body":"P"}]}),*[("model.set.create",{"name":n,"geometry":ref(l)}) for n,l in (('x0',x0),('y0',y0),('x1',x1),('z0',z0),('z1',z1),('hole',hole))],
       ("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":210000,"poisson":.3}}),("model.material.strength",{"name":"Steel","yield":900,"ultimate":1200}),("model.material.fatigue",{"name":"Steel","fatigue":{"curve":{"type":"basquin","coefficient":sf,"exponent":b}}}),
       ("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"solid"},**({"formulation":form} if form else {})}),*[("model.boundary_condition.create",{"name":n,"type":"symmetry","target":{"set":n},"plane":p}) for n,p in (('x0','x'),('y0','y'),('z0','z'),('z1','z'))],
       ("model.load.create",{"name":"F","type":"traction","set":"x1","vector":[S,0,0]}),("model.step.create",{"name":"L","procedure":{"type":"static"},"boundary_conditions":["x0","y0","z0","z1"],"loads":["F"]}),("model.fatigue.set",{"step":"L","loading":{"type":"constant_amplitude","max":1,"min":-1},"measure":"max_abs_principal","mean_stress":"none"}),
       ("solve.static",{"step":"L"}),("results.fatigue",{"step":"L","set":"hole"})]
    try: r=run(c,timeout=900)
    except SystemExit as e: print(what,'|',' '.join(str(e).split())[:300]); return
    m=r[-1]['min_life']; a=m['equivalent_amplitude'] if 'equivalent_amplitude' in m else m.get('stress_amplitude'); print('%-34s %7d unknowns: stress %.1f (%+.1f %%), life %.3g (%.2f of the right one) | %s'%(what,r[-2]['dofs'],a,100*(a/Sa-1),m['life'],m['life']/N,'; '.join(r[-2]['warnings']+r[-1].get('warnings',[]))[:330]))
N_=[int(a) for a in sys.argv[1:] if a.isdigit()] or (2,4,8,16)
for n in N_:          # elements along the quarter of the hole
    h=math.pi*R/2/n; size=[("mesh.size.set",{"name":"Hole","size":h,"faces":ref(hole),"growth":.3})]
    go(size+[("mesh.tet.generate",{"size":12,"order":"quadratic"})],'tet10, %d along the quarter hole'%n)
    go(size+[("mesh.hex.generate",{"size":12,"order":2})],'hex20, %d'%n)
    go(size+[("mesh.hex.generate",{"size":12,"order":1})],'hex8 IM, %d'%n,{"incompatible_modes":True})
    go(size+[("mesh.hex.generate",{"size":12,"order":1})],'hex8 as it starts, %d'%n)
    go(size+[("mesh.tet.generate",{"size":12})],'tet4 as it starts, %d'%n)
go([("mesh.tet.generate",{})],'tet, everything left as it is')
go([("mesh.hex.generate",{})],'hex, everything left as it is')
