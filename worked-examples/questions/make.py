"""The smallest model for each question that waits for a maintainer, as a script for `fieldcraft-cli run`. Writes NAME.json and prints what comes out."""
import sys,os,json,math; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/..'); from fc import run
U=("model.units",{"system":"mm-t-s-N-MPa"}); S=lambda n,**k:("model.set.create",{"name":n,**k}); geo=lambda *l:[{"body":b,**({"face":f} if f else {})} for b,f in l]
M=lambda **k:("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":210000,"poisson":.3},**k})
def box(b,lo,hi,div,names,kind="hex8"):
    (x,y,z),(X,Y,Z)=lo,hi; return ("mesh.block",{"body":b,"kind":kind,"corners":[[x,y,z],[X,y,z],[X,Y,z],[x,Y,z],[x,y,Z],[X,y,Z],[X,Y,Z],[x,Y,Z]],"divisions":div,"faces":names})
solid=lambda s:("model.section.create",{"name":s,"set":s,"material":"Steel","kind":{"type":"solid"},"formulation":{"incompatible_modes":True}})
fix=lambda n,s:("model.boundary_condition.create",{"name":n,"type":"fixed","target":{"set":s}})
hold=lambda n,s,v:("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":s},"values":(list(v)+[None]*6)[:6]})
force=lambda n,s,v,t="force":("model.load.create",{"name":n,"type":t,"target":{"set":s},"vector":v})
step=lambda b,l,p={"type":"static"},n="S",how="solve.static":[("model.step.create",{"name":n,"procedure":p,"boundary_conditions":b,"loads":l}),(how,{"step":n})]
def show(name,c,read):
    json.dump([{"command":a,"params":p} for a,p in c],open(H+'/%s.json'%name,'w'),separators=(',',':')); r=run(c); print(name,'|',read(r),'|',os.path.getsize(H+'/%s.json'%name),'bytes')
said=lambda q:'; '.join(w[:150] for w in q['warnings']) or 'no warning'
# 2203: a steel strip 200 x 10 x 10, yield 250, 833.3 N at its end: 1000 MPa by hand, collapse at 3/8 of it. And 400 x 10 x 2 with P L2 / E I = 3
I=10*2**3/12
show('2203',[U,box('B',(0,0,0),(200,10,10),[20,1,2],{"6":"root","4":"tip"}),S('B',geometry=geo(('B',''))),S('root',geometry=geo(('B','root'))),S('tip',geometry=geo(('B','tip'))),M(),("model.material.strength",{"name":"Steel","yield":250}),solid('B'),fix('fix','root'),force('F','tip',[0,0,-833.3]),*step(['fix'],['F'])],
     lambda r:'%.0f MPa, %.1f mm, %s'%(r[-1]['max_von_mises']['value'],r[-1]['max_displacement']['value'],said(r[-1])))
show('2203-turns',[U,box('B',(0,0,0),(400,10,2),[40,1,1],{"6":"root","4":"tip"}),S('B',geometry=geo(('B',''))),S('root',geometry=geo(('B','root'))),S('tip',geometry=geo(('B','tip'))),M(),solid('B'),fix('fix','root'),force('F','tip',[0,0,-round(3*210000*I/400**2,3)]),*step(['fix'],['F'])],
     lambda r:'%.0f mm of 400 (exact %.0f), %s'%(r[-1]['max_displacement']['value'],.603*400,said(r[-1])))
# 2274: a block pushed 3 mm into another without contact
show('2274',[U,box('low',(0,0,0),(40,40,10),[2,2,1],{"1":"base"}),box('top',(10,10,10),(30,30,20),[1,1,1],{"2":"lid"}) if 0 else ("mesh.block",{**box('top',(10,10,10),(30,30,20),[1,1,1],{"2":"lid"})[1],"merge":0}),S('low',geometry=geo(('low',''))),S('top',geometry=geo(('top',''))),S('base',geometry=geo(('low','base'))),S('lid',geometry=geo(('top','lid'))),M(),solid('low'),solid('top'),fix('fix','base'),hold('push','lid',(0,0,-3)),*step(['fix','push'],[],{"type":"nonlinear_static"},how="solve.nonlinear")],
     lambda r:'moves %.1f mm into it, reaction %.3g N, %s'%(r[-1]['max_displacement']['value'],abs(r[-1]['reaction_total'][2]),said(r[-1])))
# 2259: a strip 20 x 5 with a rib 5 x 20 under it, 400 long, 10 N at its end: composite section by hand
n=20; L=400.; nodes=[("mesh.node.add",{"label":1+i+(n+1)*j,"xyz":[L*i/n,10*j-10,0]}) for j in range(3) for i in range(n+1)]
show('2259',[U,*nodes,*[("mesh.element.add",{"label":1+i+n*j,"kind":"quad4","nodes":[1+i+(n+1)*j,2+i+(n+1)*j,2+i+(n+1)*(j+1),1+i+(n+1)*(j+1)]}) for j in range(2) for i in range(n)],*[("mesh.element.add",{"label":101+i,"kind":"beam2","nodes":[n+2+i,n+3+i]}) for i in range(n)],S('plate',elements=list(range(1,2*n+1))),S('rib',elements=list(range(101,101+n))),
     M(),("model.section.create",{"name":"plate","set":"plate","material":"Steel","kind":{"type":"shell","thickness":5}}),("model.section.create",{"name":"rib","set":"rib","material":"Steel","kind":{"type":"beam","profile":{"type":"rectangle","width":5,"height":20},"orientation":[0,1,0]}}),S('root',nodes=[1,n+2,2*n+3]),S('tip',nodes=[2*n+2]),fix('fix','root'),force('F','tip',[0,0,-10]),*step(['fix'],['F'])],
     lambda r:'%.2f mm, by hand %.2f (rib as a beam on the same axis %.2f), %s'%(r[-1]['max_displacement']['value'],10*L**3/3/210000/(20*5**3/12+5*20**3/12+200*6.25**2),10*L**3/3/210000/(20*5**3/12+5*20**3/12),said(r[-1])))
# 1908: even pressure of 1 all round a quarter ring, tet10, 45 degrees to an element
arc={"center":[0,0,0]}; c=[[10,0,0],[20,0,0],[0,20,0],[0,10,0],[10,0,5],[20,0,5],[0,20,5],[0,10,5]]; F=('bore','outside','top','low','x0','y0')
show('1908',[U,("mesh.block",{"body":"R","kind":"tet10","corners":c,"divisions":[1,2,1],"edges":[{"corners":q,"arc":arc} for q in ([2,3],[4,1],[6,7],[8,5])],"faces":{"6":"bore","4":"outside","2":"top","1":"low","3":"y0","5":"x0"}}),S('all',geometry=geo(('R',''))),*[S(q,geometry=geo(('R',q))) for q in ('x0','y0','low')],S('press',geometry=geo(('R','bore'),('R','outside'),('R','top'))),M(),("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"solid"}}),
     hold('x','x0',(0,)),hold('y','y0',(None,0)),hold('z','low',(None,None,0)),("model.load.create",{"name":"P","type":"pressure","set":"press","magnitude":1}),*step(['x','y','z'],['P']),("solve.probe",{"step":"S","set":"all"})],lambda r:'largest error of any stress %.4f (exact -1 in the three directions, 0 in shear)'%max(abs(v+(1 if k<3 else 0)) for q in r[-1]['nodes'] for k,v in enumerate(q['stress'])))
# 1939: a pin 0.1 % too warm in a ring, 12 elements on the ring's quarter, 8 on the pin's
def fit(ring,pin):
    c=[U]
    for b,(a,o),k in (('pin',(4,20),pin),('ring',(20,40),ring)): c.append(("mesh.block",{"body":b,"kind":"hex8","merge":0,"corners":[[a,0,0],[o,0,0],[0,o,0],[0,a,0],[a,0,2],[o,0,2],[0,o,2],[0,a,2]],"divisions":[4,k,1],"edges":[{"corners":q,"arc":arc if i<2 else {"center":[0,0,2]}} for i,q in enumerate(([2,3],[4,1],[6,7],[8,5]))],"faces":{"6":"in","4":"out","1":"low","3":"y0","5":"x0"}}))
    return c+[*[S(b,geometry=geo((b,''))) for b in ('pin','ring')],*[S(q,geometry=geo(('pin',q),('ring',q))) for q in ('x0','y0','low')],S('bore',geometry=geo(('ring','in'))),S('skin',geometry=geo(('pin','out'))),M(thermal={"expansion":1.2e-5,"reference_temperature":0}),solid('pin'),solid('ring'),("interaction.contact.pair",{"name":"fit","main":"bore","secondary":"skin"}),
      hold('x','x0',(0,)),hold('y','y0',(None,0)),hold('z','low',(None,None,0)),("model.load.create",{"name":"T","type":"temperature","target":{"set":"pin"},"value":100}),*step(['x','y','z'],['T'],{"type":"nonlinear_static","nonlinear_geometry":False},how="solve.nonlinear")]
for k in ((12,8),(8,8)): show('1939' if k==(12,8) else '1939-right',fit(*k),lambda r:'normal force %.0f N, %s'%(r[-1]['contacts'][0]['normal_force'],said(r[-1])))
# 2005: IPE 200 twisted by 100 N m over 1 m
show('2005',[U,("mesh.node.add",{"label":1,"xyz":[0,0,0]}),("mesh.node.add",{"label":2,"xyz":[1000,0,0]}),("mesh.element.add",{"label":1,"kind":"beam2","nodes":[1,2]}),S('bar',elements=[1]),S('root',nodes=[1]),S('tip',nodes=[2]),M(),("model.section.create",{"name":"bar","set":"bar","material":"Steel","kind":{"type":"beam","profile":{"type":"i","height":200,"width":100,"web":5.6,"flange":8.5},"orientation":[0,0,1]}}),fix('fix','root'),force('T','tip',[100000,0,0],"moment"),*step(['fix'],['T']),("solve.probe",{"step":"S","nodes":[2]})],
     lambda r:'turns %.4f rad; with the table\'s J of 68,460 mm4 %.4f, %s'%(r[-1]['nodes'][0]['rotation'][0],1e5*1000/(210000/2.6)/68460,said(r[-2])))
