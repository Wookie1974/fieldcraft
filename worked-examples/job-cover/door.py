"""The cover in shells, FieldCraft v0.11.0: FC=path/to/fieldcraft-cli python3 door.py quad4 20 [clamped]; PART=cover-better.step for the better one; `solid 20` for bricks"""
import sys,os,json,math; HERE=os.path.dirname(os.path.abspath(__file__)); W=HERE+'/..'; sys.path[:0]=[W,W+'/job-shaft']; from fc import run; from mesh_nodes import deck
P=os.environ.get('PART',HERE+'/cover.step'); E,NU,RHO=210000.,.3,7.85e-9; Q=.0008; FP=1000.; TS=float(os.environ.get('TS','2')); A=100.                # wind 0.8 kN/m2; a person 1 kN on 200 x 200 mm
BOLTS=[(x,y) for x in (-470,470) for y in [float(v) for v in os.environ.get('BY','-490,40,570').split(',')]]
def model(kind,size,extra=()):
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":P}),("geometry.midsurface",{"name":"Mid","body":"Cover","max_thickness":4})]
    th=run(c)[-1]['thicknesses']; c+=[("mesh.shell",{"size":size,"kind":kind}),("model.material.create",{"name":"S235","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":RHO}),("model.material.strength",{"name":"S235","yield":235,"ultimate":360})]
    for t in th: n='t%g'%t['thickness']; c+=[("model.set.create",{"name":n,"geometry":t['geometry']}),("model.section.create",{"name":n,"set":n,"material":"S235","kind":{"type":"shell","thickness":t['thickness']}})]
    return c
def nodes(c):
    p='/tmp/_cover_%d.inp'%os.getpid(); run(c+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":[],"loads":[]}),("deck.write",{"format":"abaqus","path":p,"units":"mm-t-s-N-MPa"})]); n,el=deck(p); os.remove(p); return n,el
def solid(size,z=True):
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":P}),("mesh.cells",{"size":size,"order":2}),("model.material.create",{"name":"S235","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":RHO}),
       ("model.set.create",{"name":"all","geometry":[{"body":"Cover"}]}),("model.section.create",{"name":"all","set":"all","material":"S235","kind":{"type":"solid"}})]; return c
def job(c,n,t2=None,spots=(('panel',0,265),('rib',0,0)),modes=6,hold=(0,0,0,None,None,None)):
    S=lambda a,f:c.append(("model.set.create",{"name":a,"nodes":[k for k,p in n.items() if f(p)]})); near=lambda p,x,y,r:math.hypot(p[0]-x,p[1]-y)<r
    S('bolts',lambda p:abs(p[2]-1)<1e-3 and any(near(p,x,y,4.6) for x,y in BOLTS)); c.append(("model.boundary_condition.create",{"name":"bolts","type":"displacement","target":{"set":"bolts"},"values":list(hold)}))
    for i,(x,y) in enumerate(BOLTS): S('b%d'%i,lambda p:abs(p[2]-1)<1e-3 and near(p,x,y,4.6))
    if t2: c+=[("model.set.create",{"name":"front","geometry":[{"body":"Cover/Mid","face":f} for f in t2]}),("model.load.create",{"name":"wind","type":"body_force","set":"front","vector":[0,0,-Q/TS]})]
    else: c+=[("model.set.create",{"name":"front","geometry":[{"body":"Cover","face":"F1:face:5"}]}),("model.load.create",{"name":"wind","type":"pressure","set":"front","magnitude":-Q})]
    ld=['wind']; zf=1. if t2 else 0.
    for nm,x,y in spots: S(nm,lambda p:abs(p[2]-zf)<1e-3 and abs(p[0]-x)<A+1e-6 and abs(p[1]-y)<A+1e-6); c.append(("model.load.create",{"name":nm,"type":"force","target":{"set":nm},"vector":[0,0,FP]})); ld.append(nm)
    for l in ld: c+=[("model.step.create",{"name":l,"procedure":{"type":"static"},"boundary_conditions":['bolts'],"loads":[l]}),("solve.static",{"step":l}),("results.reactions",{"step":l,"sets":['bolts']+['b%d'%i for i in range(6)]})]
    c+=[("model.step.create",{"name":"own","procedure":{"type":"frequency","modes":modes},"boundary_conditions":['bolts'],"loads":[]}),("solve.frequency",{"step":"own"})]; return c,ld
def faces(c): return [g['face'] for g in run(c)[-1]['thicknesses'][0]['geometry'] if g['face']=='mid:F1:face:10&F1:face:5']
def show(tag,r,ld):
    st=[x for x in r if isinstance(x,dict) and 'max_displacement' in x and 'step' in x]; re=[x for x in r if isinstance(x,dict) and 'total' in x and 'sets' in x]
    for l,a,b in zip(ld,st,re): print('%s %-6s moves %.3f mm at node %d; largest von Mises %.1f MPa at %d; support %.1f N; bolts %s %s'%(tag,l,a['max_displacement']['value'],a['max_displacement']['node'],a['max_von_mises']['value'],a['max_von_mises']['node'],b['sets'][0]['force'][2],[round(x['force'][2]) for x in b['sets'][1:]],[w[:160] for w in a['warnings']]),flush=True)
    print(tag,'frequencies',[round(m['frequency'],2) for m in r[-1]['modes']],flush=True)
if __name__=='__main__':
    k=sys.argv[1]; s=float(sys.argv[2]); import time; T=time.time()
    if k=='solid': c=solid(s); n,_=nodes(c); c,ld=job(c,n)
    else: c=model(k,s); n,se=nodes(c); print('rib and sheet share',len(set(se['t2'])&set(se['t3'])),'nodes'); c,ld=job(c,n,['mid:F1:face:10&F1:face:5'],hold=(0,0,0,0,0,0) if 'clamped' in sys.argv else (0,0,0,None,None,None))
    r=run(c); show('%s %g, %d nodes,'%(k,s,len(n)),r,ld); print('%.0f s'%(time.time()-T))
