"""The small examples of "Before you trust a result", one per rule. python3 checks.py [rule number ...]"""
import math,sys; sys.path.insert(0,'..'); from fc import run
def base(*c): return [("model.units",{"system":"mm-t-s-N-MPa"}),*c]
def steel(name='Steel',**k): return ("model.material.create",{"name":name,"elastic":{"type":"isotropic","young":210000,"poisson":.3},**k})
def region(name,*g): return ("model.set.create",{"name":name,"geometry":[{"body":b,**({"face":f} if f else {})} if not f or not f.startswith('e:') else {"body":b,"edge":f[2:]} for b,f in g]})
def solve(bcs,loads,procedure={"type":"static"},how="solve.static"): return [("model.step.create",{"name":"Step","procedure":procedure,"boundary_conditions":bcs,"loads":loads}),(how,{"step":"Step"})]
def said(r): return ' | FieldCraft says: '+'; '.join(w[:110] for w in r['warnings']) if r.get('warnings') else ' | no warning'
def beam(kind,n,form=None,L=200.,b=10.,h=10.,F=1.,procedure={"type":"static"},how="solve.static",extra=(),dist='total'):
    c=[[0,0,0],[L,0,0],[L,b,0],[0,b,0],[0,0,h],[L,0,h],[L,b,h],[0,b,h]]
    return base(("mesh.block",{"body":"Bar","kind":kind,"corners":c,"divisions":n,"faces":{"6":"root","4":"tip"}}),steel(),region('all',('Bar','')),region('root',('Bar','root')),region('tip',('Bar','tip')),
        ("model.section.create",{"name":"bar","set":"all","material":"Steel","kind":{"type":"solid"},**({"formulation":form} if form else {})}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}),
        ("model.load.create",{"name":"F","type":"force","target":{"set":"tip"},"vector":[0,0,-F],"distribution":dist}),*extra,*solve(['fix'],['F'],procedure,how))
def rule1():
    L,b,h=200.,10.,10.; exact=L**3/3/210000/(b*h**3/12)+L/(5/6*210000/2.6*b*h)
    for what,kind,n,form in (('hex8','hex8',[20,2,2],None),('hex8 with incompatible modes','hex8',[20,2,2],{"incompatible_modes":True}),('hex20','hex20',[20,2,2],None),('tet4','tet4',[20,2,2],None),('tet4, 4 times finer','tet4',[80,8,8],None),('tet10','tet10',[20,2,2],None)):
        r=run(beam(kind,n,form))[-1]; print('  %-29s %6d unknowns: %3.0f %% of the real deflection%s'%(what,r['dofs'],100*r['max_displacement']['value']/exact,said(r)))
    I=b*h**3/12; f=1.8751**2/(2*math.pi)*math.sqrt(210000*I/(7.85e-9*b*h*L**4)) # Euler-Bernoulli
    for what,form in (('hex8',None),('hex8 with incompatible modes',{"incompatible_modes":True})):
        c=[(k,{**p,"density":7.85e-9} if k=="model.material.create" else p) for k,p in beam('hex8',[20,2,2],form) if k!="model.load.create"]; c=c[:-2]+solve(['fix'],[],{"type":"frequency","modes":1},"solve.frequency")
        r=run(c)[-1]; print('  %-29s first frequency %.0f %% of beam theory%s'%(what,100*r['modes'][0]['frequency']/f,said(r)))
def rule2():
    # a thin plate, 200 x 40 x 4
    L,b,h=200.,40.,4.; exact=L**3/3/210000/(b*h**3/12)+L/(5/6*210000/2.6*b*h)
    for form in (None,{"incompatible_modes":True}):
        for k in (1,2,3): r=run(beam('hex8',[40,8,k],form,b=b,h=h))[-1]; print('  hex8%s, %d through the thickness: %.0f %%%s'%(' with incompatible modes' if form else '',k,100*r['max_displacement']['value']/exact,said(r)))
def rule3():
    for n in (2,4,8,16):
        R,H=10.,100.; s=R*math.sqrt(.5); arc={"center":[0,0,0]}
        blk=lambda c,e:("mesh.block",{"body":"Plate","kind":"quad8","corners":[[*p,0] for p in c],"divisions":[2*n,n],"bias":[30,1],"edges":e})
        r=run(base(blk([(R,0),(H,0),(H,H),(s,s)],[{"corners":[4,1],"arc":arc,"name":"hole"},{"corners":[1,2],"name":"y0"},{"corners":[2,3],"name":"end"}]),blk([(s,s),(H,H),(0,H),(0,R)],[{"corners":[4,1],"arc":arc,"name":"hole2"},{"corners":[3,4],"name":"x0"}]),steel(),region('all',('Plate','')),
            ("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"plane_stress","thickness":1}}),*[region(z,('Plate','e:'+z)) for z in ('y0','x0','end')],
            ("model.boundary_condition.create",{"name":"by","type":"displacement","target":{"set":"y0"},"values":[None,0]+[None]*4}),("model.boundary_condition.create",{"name":"bx","type":"displacement","target":{"set":"x0"},"values":[0]+[None]*5}),
            ("model.load.create",{"name":"T","type":"traction","set":"end","vector":[100,0,0]}),*solve(['by','bx'],['T'])))[-1]
        print('  %2d elements around a quarter of the hole: largest stress %.1f MPa%s'%(2*n,r['max_von_mises']['value'],said(r)))
def rule4():
    for dist in ('total','per_node'):
        r=run(beam('hex20',[20,2,2],F=1000.,b=20.,h=20.,dist=dist)+[("results.reactions",{"step":"Step","sets":["root"]})]); print('  1000 N entered as "%s": reaction %.0f N, tip %.2f mm%s'%(dist,r[-1]['sets'][0]['force'][2],r[-2]['max_displacement']['value'],said(r[-2])))
    # the left half of a beam on two supports, 400 long, with 1000 N in the middle
    for F in (1000.,500.):
        c=[[0,0,0],[200,0,0],[200,20,0],[0,20,0],[0,0,20],[200,0,20],[200,20,20],[0,20,20]]
        r=run(base(("mesh.block",{"body":"Half","kind":"hex20","corners":c,"divisions":[20,2,2],"faces":{"6":"left","4":"middle"}}),steel(),region('all',('Half','')),region('left',('Half','left')),region('middle',('Half','middle')),
            ("model.section.create",{"name":"b","set":"all","material":"Steel","kind":{"type":"solid"}}),("model.boundary_condition.create",{"name":"held","type":"displacement","target":{"set":"left"},"values":[None,0,0]+[None]*3}),
            ("model.boundary_condition.create",{"name":"half","type":"symmetry","target":{"set":"middle"},"plane":"x"}),("model.load.create",{"name":"F","type":"force","target":{"set":"middle"},"vector":[0,0,-F]}),*solve(['held','half'],['F']),("results.reactions",{"step":"Step","sets":["left"]})))
        print('  half model, %4.0f N entered: reaction %.0f N, middle %.3f mm (beam theory 0.480)%s'%(F,r[-1]['sets'][0]['force'][2],r[-2]['max_displacement']['value'],said(r[-2])))
def rule5():
    for n in (1,2,4,8,16):
        blk=lambda c,d,e=():("mesh.block",{"body":"Bracket","kind":"quad8","corners":[[*p,0] for p in c],"divisions":d,"edges":list(e)})
        r=run(base(blk([(0,0),(40,0),(40,40),(0,40)],[2*n,2*n]),blk([(40,0),(100,0),(100,40),(40,40)],[3*n,2*n],[{"corners":[2,3],"name":"arm"}]),blk([(0,40),(40,40),(40,100),(0,100)],[2*n,3*n],[{"corners":[3,4],"name":"top"}]),steel(),region('all',('Bracket','')),region('top',('Bracket','e:top')),region('arm',('Bracket','e:arm')),
            ("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"plane_stress","thickness":10}}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"top"}}),("model.load.create",{"name":"T","type":"traction","set":"arm","vector":[0,-2.5,0]}),*solve(['fix'],['T']),
            # the load up and down, with a made-up curve: 300 MPa at 10,000 cycles, 30 MPa at 10 million
            ("model.material.fatigue",{"name":"Steel","fatigue":{"curve":{"type":"table","points":[{"cycles":1e4,"amplitude":300},{"cycles":1e7,"amplitude":30}]}}}),("model.fatigue.set",{"step":"Step","loading":{"type":"constant_amplitude","max":1,"min":-1},"measure":"max_abs_principal","mean_stress":"none"}),("results.fatigue",{"step":"Step"})))
        life=r[-1]; r=r[-4]; w=[x for x in life.get('warnings',[]) if 'corner' in x]
        print('  elements of %5.2f mm: largest stress %3.0f MPa, tip %.4f mm, shortest life %s cycles%s'%(20/n,r['max_von_mises']['value'],r['max_displacement']['value'],'%.3g'%life['min_life']['life'] if life else '(no fatigue in this version)',said(dict(warnings=r['warnings']+w))))
def rule6():
    for own in (None,20):
        c=lambda z:[[0,0,z],[50,0,z],[50,10,z],[0,10,z],[0,0,z+5],[50,0,z+5],[50,10,z+5],[0,10,z+5]]
        r=run(base(*[("mesh.block",{"body":b,"kind":"hex20","corners":c(z),"divisions":[10,2,2],"faces":{"6":"end","3":"side","1":"bottom"}}) for b,z in (('Lower',0),('Upper',5))],
            steel('Library',thermal={"expansion":1.2e-5,"reference_temperature":20}),steel('Typed',thermal={"expansion":1.2e-5,**({"reference_temperature":own} if own is not None else {})}),region('lower',('Lower','')),region('upper',('Upper','')),region('both',('Lower',''),('Upper','')),
            ("model.section.create",{"name":"l","set":"lower","material":"Library","kind":{"type":"solid"}}),("model.section.create",{"name":"u","set":"upper","material":"Typed","kind":{"type":"solid"}}),region('end',('Lower','end')),region('side',('Lower','side'),('Upper','side')),("model.set.create",{"name":"corner","nodes":[1]}),
            *[("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3}) for n,v in (('end',[0,None,None]),('side',[None,0,None]),('corner',[None,None,0]))],
            ("model.load.create",{"name":"T","type":"temperature","target":{"set":"both"},"value":20}),*solve(['end','side','corner'],['T'])))[-1]
        print('  reference temperature of the typed-in steel %s: largest stress %.1f MPa at 20 degC%s'%('left out' if own is None else '20 degC',r['max_von_mises']['value'],said(r)))
def rule7():
    # a plate 120 x 30 x 3 held at one end, pulled with 4500 N and pushed up with 37.5 N: -50 MPa on top, 150 below by hand
    c=[[0,0,0],[120,0,0],[120,30,0],[0,30,0]]; nx,ny=48,12
    r=run(base(*[("mesh.node.add",{"label":1+i+(nx+1)*j,"xyz":[120*i/nx,30*j/ny,0]}) for j in range(ny+1) for i in range(nx+1)],*[("mesh.element.add",{"label":1+i+nx*j,"kind":"quad4","nodes":[(nx+1)*j+i+1,(nx+1)*j+i+2,(nx+1)*(j+1)+i+2,(nx+1)*(j+1)+i+1]}) for j in range(ny) for i in range(nx)],
        steel(),("model.set.create",{"name":"all","elements":list(range(1,nx*ny+1))}),("model.set.create",{"name":"root","nodes":[1+(nx+1)*j for j in range(ny+1)]}),("model.set.create",{"name":"tip","edges":[{"element":nx*(j+1),"edge":2} for j in range(ny)]}),
        ("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"shell","thickness":3}}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}),
        *[("model.set.create",{"name":n,"nodes":l}) for n,l in (('mid',[(nx+1)*(j+1) for j in range(1,ny)]),('ends',[nx+1,(nx+1)*(ny+1)]))],*[("model.load.create",{"name":n,"type":"force","target":{"set":n},"distribution":"per_node","vector":[4500*w,0,37.5*w]}) for n,w in (('mid',1/ny),('ends',.5/ny))],
        *solve(['fix'],['mid','ends']),("solve.probe",{"step":"Step","elements":[1+nx*(ny//2)]})))
    e=r[-1]['elements'][0]; pk=lambda s:max((x for x in s),key=lambda q:abs(q[0]))[0]; print('  largest stress reported %.0f MPa; at the held end %.0f MPa on top, %.0f MPa underneath%s'%(r[-2]['max_von_mises']['value'],pk(e['top']),pk(e['bottom']),said(r[-2])))
def rule8():
    im={"incompatible_modes":True}; r=run(beam('hex8',[20,2,2],im,F=1000*10*100/6/200.,extra=[("model.material.strength",{"name":"Steel","yield":250})]))[-1]; print('  yield 250 MPa, loaded to four times that: %.0f MPa reported%s'%(r['max_von_mises']['value'],said(r)))
    c=[[0,0,0],[100,0,0],[100,10,0],[0,10,0],[0,0,10],[100,0,10],[100,10,10],[0,10,10]]; planes=(('left',[0,None,None]),('side',[None,0,None]),('base',[None,None,0]),('right',[30,None,None]))
    c=base(("mesh.block",{"body":"Bar","kind":"hex8","corners":c,"divisions":[4,1,1],"faces":{"6":"left","3":"side","1":"base","4":"right"}}),steel(plastic={"type":"table","points":[{"strain":0,"stress":250},{"strain":.02,"stress":320},{"strain":.05,"stress":360}]}),region('all',('Bar','')),
        ("model.section.create",{"name":"bar","set":"all","material":"Steel","kind":{"type":"solid"},"formulation":im}),*[region(n,('Bar',n)) for n,_ in planes],*[("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3}) for n,v in planes],
        *solve([n for n,_ in planes],[],{"type":"nonlinear_static","nonlinear_geometry":False},"solve.nonlinear"))
    r=run(c)[-1]; print('  curve that ends at 0.05 with 360 MPa, stretched by 30 %%: %.0f MPa, plastic strain %.3f%s'%(r['max_von_mises']['value'],r['max_plastic_strain']['value'],said(r)))
    L,b,h=400.,10.,2.; EI=210000*b*h**3/12
    for k,exact in ((1,.302),(2,.494),(3,.603)):
        F=k*EI/L**2; a=run(beam('hex8',[80,2,1],im,L,b,h,F)+[("solve.probe",{"step":"Step","at":[[L,b/2,h/2]]})]); n=run(beam('hex8',[80,2,1],im,L,b,h,F,{"type":"nonlinear_static"},"solve.nonlinear")+[("solve.probe",{"step":"Step","at":[[L,b/2,h/2]]})])
        z=lambda r:-(r[-1].get('points') or r[-1]['nodes'])[0]['displacement'][2]; print('  strip %g mm long: linear step %.0f mm, nonlinear step %.0f mm, exact %.0f mm%s'%(L,z(a),z(n),exact*L,said(a[-2])))
RULES={1:('Elements that can bend',rule1),2:('Layers through the thickness',rule2),3:('Is the mesh fine enough?',rule3),4:('Reactions against loads',rule4),5:('Peak stress at a sharp corner',rule5),6:('Reference temperature',rule6),7:('Both faces of a shell',rule7),8:('When a linear step is not enough',rule8)}
if __name__=='__main__':
    for k in map(int,sys.argv[1:] or RULES): print('%d. %s'%(k,RULES[k][0])); RULES[k][1]()
