"""Cases 52 to 56 of silent.md. FC=path/to/fieldcraft-cli python3 silent3.py"""
import sys,os,math,tempfile; sys.path.insert(0,'..'); from fc import run
U=("model.units",{"system":"mm-t-s-N-MPa"}); T=tempfile.mkdtemp()
def steel(E=210000.,nu=.3,**k): return ("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":nu},**k})
def G(name,*g): return ("model.set.create",{"name":name,"geometry":[{"body":b,**({"face":f} if f else {})} for b,f in g]})
def block(body,L,b,h,n,kind='hex20',x=0,**k):
    c=[[x,0,0],[x+L,0,0],[x+L,b,0],[x,b,0]]; c+=[[p[0],p[1],h] for p in c]
    return ("mesh.block",{"body":body,"kind":kind,"corners":c,"divisions":n,"faces":{"1":"bottom","2":"up","3":"front","4":"tip","5":"back","6":"root"},**k})
def sec(**k): return ("model.section.create",{"name":"x","set":"all","material":"M","kind":{"type":"solid"},**k})
fix=lambda n,s:("model.boundary_condition.create",{"name":n,"type":"fixed","target":{"set":s}})
disp=lambda n,s,v:("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":s},"values":v+[None]*(6-len(v))})
def step(b,l,p={"type":"static"},how='solve.static'): return [("model.step.create",{"name":"S","procedure":p,"boundary_conditions":b,"loads":l}),(how,{"step":"S"})]
force=lambda s,v:("model.load.create",{"name":"F","type":"force","target":{"set":s},"vector":v})
def said(r): return '| says: '+'; '.join(w[:120] for w in r.get('warnings',[])) if r.get('warnings') else '| no warning'
def rubber():
    print('52 rubber pad 50 x 50 x 10, E 3 MPa, nu 0.4999, pressed by 0.1 mm')
    for form in ({},{"formulation":{"hybrid":True}}):
        r=run([U,block('A',50,50,10,[10,10,3],'hex8'),steel(3.,.4999),G('all',('A','')),G('low',('A','bottom')),G('top',('A','up')),sec(**form),fix('f','low'),disp('d','top',[0,0,-.1])]+step(['f','d'],[])+[("results.reactions",{"step":"S","sets":["top"]})])
        print('   hex8',form or 'as it starts','%.0f N'%-r[-1]['sets'][0]['force'][2],said(r[-2]))
def machine():
    print('53 weight of a bar (0.77 N) with a machine of 1 kg on it, as a point mass; right: 10.58 N')
    for s in ({},{"set":"all"}):
        r=run([U,block('A',100,10,10,[10,2,2]),steel(density=7.85e-9),G('all',('A','')),G('root',('A','root')),G('tip',('A','tip')),sec(),fix('f','root'),("model.reference_point.create",{"name":"P","xyz":[100,5,5]}),("model.coupling.create",{"name":"k","reference_point":"P","set":"tip","kind":"distributing"}),
               ("model.mass.create",{"name":"machine","target":{"reference_point":"P"},"mass":1e-3}),("model.load.create",{"name":"g","type":"gravity","acceleration":[0,0,-9810.],**s})]+step(['f'],['g'])); print('   gravity on',s.get('set','the whole model'),'%.2f N'%-r[-1]['applied_total'][2],said(r[-1]))
def on_a_face():
    print('54 a spring of 1,000 N/mm under a face, pulled with 1,000 N; meant: 1 mm. 55 a mass of 0.1 kg on the end of a bar')
    k=3*210000*20**4/12/100**3; f=math.sqrt(k/(1e-4+33/140*7.85e-9*40000))/2/math.pi
    for n in (2,4):
        B=[U,block('A',100,20,20,[10,n,n]),steel(density=7.85e-9),G('all',('A','')),G('root',('A','root')),G('tip',('A','tip')),sec()]
        r=run(B+[disp('g','all',[None,0,0]),("model.spring.create",{"name":"k","type":"spring","stiffness":1000.,"first":{"set":"root"},"direction":{"dof":1}}),force('tip',[1000,0,0])]+step(['g'],['F'])+[("solve.probe",{"step":"S","at":[[0,10,10]]})]); print('   %d x %d elements: moves %.3f mm'%(n,n,r[-1]['nodes'][0]['displacement'][0]),said(r[-2]))
        r=run(B+[fix('f','root'),("model.mass.create",{"name":"m","target":{"set":"tip"},"mass":1e-4})]+step(['f'],[],{"type":"frequency","modes":1},'solve.frequency')); print('   %d x %d elements: %.0f Hz, by hand about %.0f'%(n,n,r[-1]['modes'][0]['frequency'],f),said(r[-1]))
def itself():
    print('56 two blocks in a row, squeezed by 0.05 mm; right: 10,500 N and more')
    for s in ('root of B','tip of A, by mistake'):
        r=run([U,block('A',50,10,10,[5,2,2]),block('B',50,10,10,[4,3,3],x=50,merge=0),steel(),G('all',('A',''),('B','')),sec(),G('root',('A','root')),G('tip',('B','tip')),G('m',('A','tip')),G('s',('B','root') if s[0]=='r' else ('A','tip')),G('side',('A','front'),('B','front')),G('low',('A','bottom'),('B','bottom')),
               fix('f','root'),disp('sy','side',[None,0]),disp('sz','low',[None,None,0]),("interaction.contact.pair",{"name":"c","main":"m","secondary":"s"}),disp('push','tip',[-.05])]+step(['f','sy','sz','push'],[],{"type":"nonlinear_static","nonlinear_geometry":False},'solve.nonlinear')+[("results.reactions",{"step":"S","sets":["root"]})])
        print('   other side:',s,'%.0f N, largest stress %.0f MPa'%(r[-1]['sets'][0]['force'][0],r[-2]['max_von_mises']['value']),said(r[-2]))
for f in (rubber,machine,on_a_face,itself): f()
