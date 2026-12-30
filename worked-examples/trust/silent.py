"""The small models of silent.md: results of FieldCraft develop that are wrong or misleading, with whatever the program says about them. python3 silent.py [name ...]"""
from checks import *
import os,tempfile
FLAT=lambda name,o,lx,ly,nx,ny,n0=0,e0=0,kind='quad4':[*[("mesh.node.add",{"label":n0+1+i+(nx+1)*j,"xyz":[o[0]+lx*i/nx,o[1]+ly*j/ny,o[2]]}) for j in range(ny+1) for i in range(nx+1)],
    *[("mesh.element.add",{"label":e0+1+i+nx*j,"kind":kind,"nodes":[n0+(nx+1)*j+i+1,n0+(nx+1)*j+i+2,n0+(nx+1)*(j+1)+i+2,n0+(nx+1)*(j+1)+i+1]}) for j in range(ny) for i in range(nx)],("model.set.create",{"name":name,"elements":list(range(e0+1,e0+nx*ny+1))})]
shell=lambda name,t,m='Steel',**k:("model.section.create",{"name":name,"set":name,"material":m,"kind":{"type":"shell","thickness":t,**k}})
nset=lambda n,l:("model.set.create",{"name":n,"nodes":l})
fix=lambda n,s,t="fixed":("model.boundary_condition.create",{"name":n,"type":t,"target":{"set":s}})
hold=lambda n,s,v:("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":s},"values":list(v)+[None]*(6-len(v))})
force=lambda n,s,v,**k:("model.load.create",{"name":n,"type":"force","target":{"set":s},"vector":v,**k})
beamsec=lambda n,s,w,h:("model.section.create",{"name":n,"set":s,"material":"Steel","kind":{"type":"beam","profile":{"type":"rectangle","width":w,"height":h},"orientation":[0,0,1]}})
block=lambda b,o,s,n,kind='hex20',faces={}:("mesh.block",{"body":b,"kind":kind,"corners":[[o[0]+s[0]*x,o[1]+s[1]*y,o[2]+s[2]*z] for x,y,z in ((0,0,0),(1,0,0),(1,1,0),(0,1,0),(0,0,1),(1,0,1),(1,1,1),(0,1,1))],"divisions":n,**({"faces":faces} if faces else {})})
solid=lambda n,m='Steel',**k:("model.section.create",{"name":n,"set":n,"material":m,"kind":{"type":"solid"},**k})
def beams():
    "a lightly loaded shell strip beside a beam that carries 100 MPa"
    r=run(base(*FLAT('plate',(0,0,0),100,20,10,2),*[("mesh.node.add",{"label":101+i,"xyz":[100*i/4,0,50]}) for i in range(5)],*[("mesh.element.add",{"label":101+i,"kind":"beam2","nodes":[101+i,102+i]}) for i in range(4)],("model.set.create",{"name":"arm","elements":[101,102,103,104]}),
        steel(),shell('plate',5.),beamsec('arm','arm',10.,10.),nset('roots',[1,12,23]),nset('root2',[101]),nset('t1',[11,22,33]),nset('t2',[105]),fix('fix','roots'),fix('fix2','root2'),force('a','t1',[0,0,-10]),force('b','t2',[0,0,-166.667]),*solve(['fix','fix2'],['a','b']),("results.reactions",{"step":"Step","sets":["root2"]})))
    print('  beam bent to 100 MPa beside a shell: largest stress shown %.1f MPa%s'%(r[-2]['max_von_mises']['value'],said(r[-2]))); print('  moment at its clamp, 16,667 N mm by hand: shown %s'%r[-1]['sets'][0]['moment'])
def springs():
    r=run(base(block('B',(0,0,0),(100,100,50),[2,2,1],faces={"1":"foot","2":"top"}),steel(),region('all',('B','')),solid('all'),region('foot',('B','foot')),region('top',('B','top')),*[("model.spring.create",{"name":"k%d"%d,"type":"spring","first":{"set":"foot"},"direction":{"dof":d},"stiffness":1e4}) for d in (1,2,3)],
        force('F','top',[0,0,-1000]),*solve([],['F']),("results.reactions",{"step":"Step"})))
    print('  block on springs, 1000 N down: total reaction shown %s%s'%(r[-1]['total']['force'],said(r[-2])))
def buckled():
    I=10*10**3/12; Pc=math.pi**2*210000*I/4/500**2; r=run(beam('hex20',[25,1,1],None,500.,10.,10.,1.)[:-3]+[("model.load.create",{"name":"F","type":"force","target":{"set":"tip"},"vector":[-3*Pc,0,0]})]+solve(['fix'],['F']))[-1]
    print('  strut at 3 times its buckling load, linear step: %.0f MPa, %.3f mm%s'%(r['max_von_mises']['value'],r['max_displacement']['value'],said(r)))
def tank():
    for h in (.1,.3,.5):
        r=run([("model.units",{"system":"m-kg-s-N-Pa"}),block('W',(0,0,0),(.1,1,1),[1,1,1],'hex8',{"4":"wet","6":"back"}),("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":2.1e11,"poisson":.3}}),region('all',('W','')),solid('all'),region('wet',('W','wet')),region('back',('W','back')),fix('fix','back'),
            ("model.load.create",{"name":"water","type":"hydrostatic_pressure","set":"wet","density":1000,"level":h,"gravity":10,"up":[0,0,1]}),*solve(['fix'],['water']),("results.reactions",{"step":"Step","sets":["back"]})]); print('  water %.1f m high on one element: %.0f N, exact %.0f N%s'%(h,abs(r[-1]['sets'][0]['force'][0]),5000*h*h,said(r[-2])))
def sweep():
    c=beam('hex20',[20,1,1],None,200.,10.,10.,10.)
    c=[(k,{**p,"density":7.85e-9} if k=="model.material.create" else p) for k,p in c][:-2]
    for n in (20,100,1000):
        r=run(c+solve(['fix'],['F'],{"type":"harmonic","start_hz":10,"stop_hz":1000,"points":n,"damping":{"structural":.02}},"solve.harmonic"))[-1]; print('  sweep from 10 to 1000 Hz with %4d points: largest movement %.2f mm%s'%(n,r['peak']['amplitude'],said(r)))
def thick():
    L,t,n=100.,10.,20; e=[i+1 for i in range((n+1)**2) if i%(n+1) in (0,n) or i//(n+1) in (0,n)]
    r=run(base(*FLAT('plate',(0,0,0),L,L,n,n),steel(density=7.85e-9),shell('plate',t),nset('edge',e),nset('c',[1]),nset('d',[n+1]),hold('w','edge',(None,None,0)),hold('p','c',(0,0)),hold('q','d',(None,0)),*solve(['w','p','q'],[],{"type":"frequency","modes":12},"solve.frequency")))[-1]
    print('  plate 100 x 100 x 10, frequencies %s Hz, of which only the first six are real%s'%(' '.join('%.0f'%m['frequency'] for m in r['modes']),said(r)))
def offset():
    for o in (0.,.5):
        r=run(base(*FLAT('plate',(0,0,0),100,10,40,4),steel(density=7.85e-9),shell('plate',5.,offset=o),nset('root',[1+41*j for j in range(5)]),fix('fix','root'),("model.step.create",{"name":"Step","procedure":{"type":"frequency","modes":3},"boundary_conditions":["fix"],"loads":[]}),("solve.frequency",{"step":"Step","mass":"lumped"})))[-1]
        print('  shell strip with offset %.1f of its thickness: %s Hz%s'%(o,' '.join('%.1f'%m['frequency'] for m in r['modes']),said(r)))
def layers():
    c=base(block('A',(0,0,0),(100,5,5),[20,1,2],faces={"6":"end","3":"side","1":"low"}),block('B',(0,0,5),(100,5,5),[20,1,2],faces={"6":"end","3":"side"}),*[("model.material.create",{"name":n,"elastic":{"type":"isotropic","young":200000,"poisson":0},"thermal":{"expansion":a,"reference_temperature":0}}) for n,a in (('Cold',0.),('Warm',1e-5))],
        region('a',('A','')),region('b',('B','')),region('both',('A',''),('B','')),region('end',('A','end'),('B','end')),solid('a','Cold'),solid('b','Warm'),nset('p',[1]),region('side',('A','side'),('B','side')),region('low',('A','low')),hold('x','end',(0,)),hold('y','side',(None,0)),hold('z','p',(None,None,0)),("model.load.create",{"name":"T","type":"temperature","target":{"set":"both"},"value":100}),*solve(['x','y','z'],['T']))
    r=run(c+[("solve.probe",{"step":"Step","at":[[50,2.5,5]]})]); print('  two bonded layers, +-100 MPa where they meet: shown %.1f MPa%s'%((r[-1].get('points') or r[-1]['nodes'])[0]['stress'][0],said(r[-2])))
def shell_fatigue():
    for s in (1,-1):
        nx,ny=48,12; r=run(base(*FLAT('plate',(0,0,0),120,30,nx,ny),steel(),shell('plate',3.),nset('root',[1+(nx+1)*j for j in range(ny+1)]),("model.set.create",{"name":"tip","edges":[{"element":nx*(j+1),"edge":2} for j in range(ny)]}),fix('fix','root'),force('F','tip',[4500,0,37.5*s]),*solve(['fix'],['F']),
            ("model.material.fatigue",{"name":"Steel","fatigue":{"curve":{"type":"table","points":[{"cycles":1e4,"amplitude":300},{"cycles":1e7,"amplitude":30}]}}}),("model.fatigue.set",{"step":"Step","loading":{"type":"constant_amplitude","max":1,"min":-1},"measure":"max_abs_principal","mean_stress":"none"}),("results.fatigue",{"step":"Step"})))
        w=r[-1]; print('  plate pushed %s: shortest life %.2g cycles%s'%('up' if s>0 else 'down',w['min_life']['life'],said(dict(warnings=[x for x in w['warnings'] if 'sur' in x or 'underside' in x]))))
def shell_beam():
    for n in (2,4,8):
        nx=10*n//2; r=run(base(*FLAT('plate',(0,0,0),500,50,nx,n),steel(),shell('plate',5.),*[("mesh.node.add",{"label":2001+i,"xyz":[500+500*(i+1)/5,25,0]}) for i in range(5)],*[("mesh.element.add",{"label":2001+i,"kind":"beam2","nodes":[(nx+1)*(n//2)+nx+1 if i==0 else 2000+i,2001+i]}) for i in range(5)],("model.set.create",{"name":"arm","elements":[2001,2002,2003,2004,2005]}),
            ("model.section.create",{"name":"arm","set":"arm","material":"Steel","kind":{"type":"beam","profile":{"type":"rectangle","width":50.,"height":5.},"orientation":[0,1,0]}}),nset('root',[1+(nx+1)*j for j in range(n+1)]),nset('tip',[2005]),fix('fix','root'),force('F','tip',[0,10,0]),*solve(['fix'],['F'])))[-1]
        print('  shell strip carried on by a beam at one node, %d elements wide: tip moves %.1f times beam theory%s'%(n,r['max_displacement']['value']/(10*1000**3/3/210000/(5*50**3/12)),said(r)))
def reimport():
    p=tempfile.mktemp(suffix='.vtu'); run(beam('hex20',[20,2,2])+[("results.export.vtu",{"step":"Step","path":p})]); r=run(base(("results.import.vtu",{"path":p})))[-1]; os.remove(p); print('  bar of 200 mm exported and read back: its 200 is taken in %s%s'%(r['unit'],said(r)))
def explicit():
    r=run(base(*[("mesh.node.add",{"label":1+i,"xyz":[10*i,0,0]}) for i in range(7)],*[("mesh.element.add",{"label":1+i,"kind":"beam2","nodes":[1+i,2+i]}) for i in range(6)],("model.set.create",{"name":"arm","elements":[1,2,3,4,5,6]}),steel(density=7.85e-9),beamsec('arm','arm',6.,3.),nset('root',[1]),nset('tip',[7]),fix('fix','root'),force('F','tip',[0,0,-3]),
        *solve(['fix'],['F'],{"type":"explicit_dynamic","end_time":.004},"solve.explicit"),("results.contour",{"step":"Step","field":"von_mises"})))
    print('  beam under 3 N at once, 20 MPa at rest at the root by hand:',str(r[-1])[:420],said(r[-2]))
ALL=[beams,springs,buckled,tank,sweep,thick,offset,layers,shell_fatigue,shell_beam,reimport,explicit]
if __name__=='__main__':
    for f in ALL:
        if sys.argv[1:] and f.__name__ not in sys.argv[1:]: continue
        print(f.__name__)
        try: f()
        except (SystemExit,KeyError,IndexError,TypeError) as e: print('  FAILED',type(e).__name__,' '.join(str(e).split())[:300])
