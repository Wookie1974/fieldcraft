"""A clamped bar 200 x 10 x 10 made of two halves that a tie holds together, their meshes not matching (4 x 4 against 3 x 3 across). It must bend, twist, vibrate and buckle as one bar.
Exact: Timoshenko's cantilever (kappa 5/6), Saint-Venant's twist of a square (0.1406 a^4), Euler-Bernoulli's first frequency and Euler's load, each with the shear of the bar. The same bar without a joint stands beside it."""
import sys,math,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/..'); from fc import run
E,NU,RHO=210000.,.3,7.85e-9; G=E/2/(1+NU); L,a=200.,10.; I=a**4/12; A=a*a; K=5/6*G*A
bend=L**3/3/E/I+L/K; J=.1406*a**4; twist=1000*L/G/J; f=1.8751**2/2/math.pi*math.sqrt(E*I/RHO/A/L**4); f=f/math.sqrt(1+0); P0=math.pi**2*E*I/4/L**2; P=P0/(1+P0/K)
KINDS={'tet10':('tet10',None),'hex20':('hex20',None),'hex8':('hex8',{"incompatible_modes":True})}
def box(n,x0,x1,k,d,faces): return ("mesh.block",{"body":n,"kind":k,"corners":[[x0,0,0],[x1,0,0],[x1,a,0],[x0,a,0],[x0,0,a],[x1,0,a],[x1,a,a],[x0,a,a]],"divisions":d,"faces":faces,"merge":0})
def g(n,b,f=None): return ("model.set.create",{"name":n,"geometry":[{"body":b,**({"face":f} if f else {})}]})
def model(main,second,cut=100.):
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":RHO})]
    if second is None:
        k,fo=KINDS[main]; c+=[box('A',0,L,k,[40,4,4],{"6":"root","4":"tip"}),g('A','A'),g('root','A','root'),g('tip','A','tip'),("model.section.create",{"name":"A","set":"A","material":"Steel","kind":{"type":"solid"},**({"formulation":fo} if fo else {})})]
    else:
        for n,k,x0,x1,m,fa in (('A',main,0,cut,4,{"6":"root","4":"joint"}),('B',second,cut,L,3,{"6":"joint","4":"tip"})):
            k,fo=KINDS[k]; c+=[box(n,x0,x1,k,[round((x1-x0)/5),m,m],fa),g(n,n),("model.section.create",{"name":n,"set":n,"material":"Steel","kind":{"type":"solid"},**({"formulation":fo} if fo else {})})]
        c+=[g('root','A','root'),g('tip','B','tip'),g('m','A','joint'),g('s','B','joint'),("interaction.tie",{"name":"glue","main":"m","secondary":"s"})]
    c+=[("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}),("model.reference_point.create",{"name":"P","xyz":[L,a/2,a/2]}),("model.coupling.create",{"name":"end","reference_point":"P","set":"tip","kind":"distributing"}),
        ("model.load.create",{"name":"F","type":"force","target":{"reference_point":"P"},"vector":[0,0,-1]}),("model.load.create",{"name":"T","type":"moment","target":{"reference_point":"P"},"vector":[1000,0,0]}),("model.load.create",{"name":"C","type":"traction","set":"tip","vector":[-1/A,0,0]})]
    s=lambda n,p,l:c.append(("model.step.create",{"name":n,"procedure":p,"boundary_conditions":["fix"],"loads":l}))
    s('Bend',{"type":"static"},['F']); s('Twist',{"type":"static"},['T'])
    c+=[("solve.static",{"step":"Bend"}),("solve.static",{"step":"Twist"})]
    c+=[("solve.probe",{"step":"Bend","nodes":[]})] if 0 else []
    return c
def point(r): return next(p for p in r['reference_points'] if p['name']=='P')
def free(c,step,solve):   # the modes and the buckling load without the reference point, which has no mass
    c=[x for x in c if x[0] not in('model.reference_point.create','model.coupling.create','solve.static') and not (x[0]=='model.load.create' and x[1]['name'] in 'FT') and x[0]!='model.step.create']
    return c+[("model.step.create",{"name":"S","procedure":step,"boundary_conditions":["fix"],"loads":['C'] if step['type']=='buckle' else []}),(solve,{"step":"S"})]
if __name__=='__main__':
    print('%-22s %8s %8s %8s %8s   (1 is exact)'%('main + secondary','bends','twists','vibrates','buckles'))
    for main,second in [(k,None) for k in KINDS]+[(m,s) for m in KINDS for s in KINDS]:
        c=model(main,second); r=run(c)
        if '-k' in sys.argv: print(point(r[-1])); sys.exit()
        u,w=[point(x) for x in r[-2:]]; v=run(free(c,{"type":"frequency","modes":2},"solve.frequency"))[-1]; b=run(free(c,{"type":"buckle","modes":2},"solve.buckle"))[-1]
        said=[t for x in r[-2:]+[v,b] for t in x.get('warnings',[])]
        print('%-22s %8.4f %8.4f %8.4f %8.4f   %s'%(main+(' + '+second if second else ', one piece'),-u['displacement'][2]/bend,w['displacement'][3]/twist,v['modes'][0]['frequency']/f,b['modes'][0]['load_factor']/P,'; '.join(sorted(set(said)))[:200]))
