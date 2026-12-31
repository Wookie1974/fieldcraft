"""Every way to load and to hold a part, on a coarse mesh with unequal elements: do force and moment at the support match what was typed? FC=path/to/fieldcraft-cli python3 loads.py"""
import sys,math; sys.path.insert(0,'..'); from fc import run
A,B,C=100.,20.,10.; TIP=[A,B/2,C/2]; cross=lambda a,b:[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
G=lambda n,*g:("model.set.create",{"name":n,"geometry":[{"body":"P",**x} for x in g]})
def part(kind):
    if kind=='shell':
        m=("mesh.block",{"body":"P","kind":"quad4","corners":[[0,0,0],[A,0,0],[A,B,0],[0,B,0]],"divisions":[6,4],"bias":[1,8],"edges":[{"corners":[1,4],"name":"root"},{"corners":[2,3],"name":"tip"}],"vertices":{"3":"corner"}})
        return [m,G('all',{}),G('root',{"edge":"root"}),G('tip',{"edge":"tip"}),G('corner',{"vertex":"corner"}),G('top',{"face":"area"})],{"type":"shell","thickness":C},{}
    c=[[0,0,0],[A,0,0],[A,B,0],[0,B,0]]; c+=[[x,y,C] for x,y,_ in c]
    m=("mesh.block",{"body":"P","kind":kind,"corners":c,"divisions":[6,3,3],"bias":[1,6,5],"faces":{"2":"top","4":"tip","6":"root"},"edges":[{"corners":[6,7],"name":"tip_edge"}],"vertices":{"7":"corner"}})
    return [m,G('all',{}),*[G(f,{"face":f}) for f in ('root','tip','top')],G('tip_edge',{"edge":"tip_edge"}),G('corner',{"vertex":"corner"})],{"type":"solid"},({"incompatible_modes":True} if kind=='hex8' else {})
def test(kind,name,load,F,at,M=(0,0,0),extra=(),moment=None):
    mesh,sec,form=part(kind); mid=[A/2,B/2,0 if kind=='shell' else C/2]; tip=TIP if kind!='shell' else [A,B/2,0]
    cmd=[("model.units",{"system":"mm-t-s-N-MPa"}),*mesh,("model.material.create",{"name":"S","density":1e-8,"elastic":{"type":"isotropic","young":210e3,"poisson":0.}}),("model.section.create",{"name":"s","set":"all","material":"S","kind":sec,**({"formulation":form} if form else {})}),
      ("model.boundary_condition.create",{"name":"c","type":"fixed","target":{"set":"root"}}),*extra]
    bcs=['c']+[p['name'] for c,p in extra if c=="model.boundary_condition.create"]; loads=[]
    if load: cmd.append(("model.load.create",{"name":"F",**load})); loads=['F']
    if moment: cmd.append(("model.load.create",{"name":"M","type":"moment","target":load['target'],"vector":moment})); loads.append('M')
    cmd+=[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":bcs,"loads":loads}),("solve.static",{"step":"S"}),("results.reactions",{"step":"S","sets":["root"],"about":tip})]
    try: r=run(cmd)
    except SystemExit as e: print('%-7s %-44s refused: %s'%(kind,name,str(e).strip().split('\n')[0][:230])); return
    q=r[-1]['sets'][0]; f=[-x for x in q['force']]; m=[-x for x in q['moment']]
    arm=[a-b for a,b in zip(at,tip)]; want=[a+b for a,b in zip(cross(arm,F),M)]
    df=max(abs(a-b) for a,b in zip(f,F)); dm=max(abs(a-b) for a,b in zip(m,want)); sF=max(map(abs,F)) or 1; off=dm/sF if max(map(abs,F)) else dm/(max(map(abs,M)) or 1)
    print('%-7s %-44s %s force %s, moment off by %s%s'%(kind,name,'ok   ' if df<1e-6*sF and off<1e-6*(A if max(map(abs,F)) else 1) else 'WRONG','right' if df<1e-6*sF else [round(x,2) for x in f],'nothing' if off<1e-6*A else ('%.2f mm x force'%off if max(map(abs,F)) else '%.0f %%'%(100*off)),''.join(' | says: '+w[:200] for w in r[-2]['warnings'])))
def base(kind):
    mesh,sec,form=part(kind); return [("model.units",{"system":"mm-t-s-N-MPa"}),*mesh,("model.material.create",{"name":"S","density":1e-8,"elastic":{"type":"isotropic","young":210e3,"poisson":0.}}),("model.section.create",{"name":"s","set":"all","material":"S","kind":sec,**({"formulation":form} if form else {})})]
def supports():
    """ways to hold: the same block pulled at its end with 2,000 N (10 MPa), or moved, and what the support says"""
    bc=lambda n,t,s,**k:("model.boundary_condition.create",{"name":n,"type":t,"target":{"set":s},**k}); E=210e3
    go=lambda c,b,l,*q:run(c+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":b,"loads":l}),("solve.static",{"step":"S"}),*q])
    pull=("model.load.create",{"name":"F","type":"traction","set":"tip","vector":[10,0,0]}); react=lambda *s:("results.reactions",{"step":"S","sets":list(s),"about":TIP}); probe=("solve.probe",{"step":"S","at":[[0,0,0],[A,B,C]]})
    said=lambda r:''.join(' | says: '+w[:200] for w in r['warnings'])
    for k in ('hex8','hex20','tet10'):
        side=[G('y0',{"face":"y0"}),G('z0',{"face":"z0"})]; b=base(k); b[1][1]["faces"].update({"3":"y0","1":"z0"}); b=b+side
        guide=[bc('y','symmetry','y0',plane='y'),bc('z','symmetry','z0',plane='z')]
        r=go(b+guide+[bc('x','displacement','root',values=[0]+[None]*5),bc('u','displacement','tip',values=[.01]+[None]*5)],['x','y','z','u'],[],react('root','tip'),probe); q=r[-2]['sets']; print('%-7s end moved by 0.01 mm: %.3f N, by hand %.3f; stress %.3f and %.3f, by hand %.3f; moment about the middle %s'%(k,q[1]['force'][0],E*200*1e-4,*[n['stress'][0] for n in r[-1]['nodes']],E*1e-4,[round(x,3) for x in q[1]['moment']]),said(r[-3]))
        r=go(b+guide+[bc('x','frictionless','root'),pull],['x','y','z'],['F'],react('root'),probe); q=r[-2]['sets'][0]; print('%-7s frictionless support: %.3f N of 2,000; stress %.3f and %.3f of 10; moment about the middle %s'%(k,-q['force'][0],*[n['stress'][0] for n in r[-1]['nodes']],[round(x,3) for x in q['moment']]),said(r[-3]))
        r=go(b+guide+[("model.spring.create",{"name":"k","type":"spring","stiffness":1000,"first":{"set":"root"},"direction":{"dof":1}}),pull],['y','z'],['F'],probe); n=r[-1]['nodes']; print('%-7s spring of 1,000 N/mm on the face: moves %.4f mm where 2 is meant'%(k,n[0]['displacement'][0]),said(r[-2]))
        r=go(b+guide+[("model.reference_point.create",{"name":"R","xyz":[0,B/2,C/2]}),("model.coupling.create",{"name":"c","reference_point":"R","set":"root","kind":"kinematic"}),("model.spring.create",{"name":"k","type":"spring","stiffness":1000,"first":{"reference_point":"R"},"direction":{"dof":1}}),pull],['y','z'],['F'],probe) if 0 else None
    bearing()
def bearing():
    """a ring, bore 20, outside 40, 10 thick, held at its outside; four uneven blocks; a bearing force of 1,000 N to +x or slanted"""
    h=lambda r,a:[r*math.cos(a),r*math.sin(a)]
    for k in ('hex8','hex20','tet10'):
        c=[("model.units",{"system":"mm-t-s-N-MPa"})]
        for i,(n,bias) in enumerate(((3,1),(5,4),(3,1),(5,.3))):
            a,b=i*math.pi/2,(i+1)*math.pi/2; q=[h(10,a),h(20,a),h(20,b),h(10,b)]; cc=[[*p,0] for p in q]+[[*p,10] for p in q]
            c.append(("mesh.block",{"body":"P","kind":k,"corners":cc,"divisions":[2,n,2],"bias":[1,bias,3],"faces":{"6":"bore","4":"rim"},"edges":[{"corners":[x,y],"arc":{"center":[0,0,z]}} for x,y,z in ((2,3,0),(1,4,0),(6,7,10),(5,8,10))]}))
        c+=[G('all',{}),G('bore',{"face":"bore"}),G('rim',{"face":"rim"}),("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":210e3,"poisson":.3}}),("model.section.create",{"name":"s","set":"all","material":"S","kind":{"type":"solid"}}),("model.boundary_condition.create",{"name":"c","type":"fixed","target":{"set":"rim"}})]
        for F in ([1000,0,0],[600,800,0]):
            try: r=run(c+[("model.load.create",{"name":"B","type":"bearing_load","set":"bore","origin":[0,0,0],"axis":[0,0,1],"force":F}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["c"],"loads":["B"]}),("solve.static",{"step":"S"}),("results.reactions",{"step":"S","sets":["rim"],"about":[0,0,5]})])
            except SystemExit as e: print(k,'bearing',F,'refused:',str(e)[:300]); continue
            q=r[-1]['sets'][0]; print('%-7s bearing force %s: arrives %s, moment about the middle of the bore %s'%(k,F,[round(-x,3) for x in q['force']],[round(x,3) for x in q['moment']]),''.join(' | says: '+w[:160] for w in r[-2]['warnings']))
SHELL_UP=False                                                                # a pressure pushes on the shell's top, against its normal
if __name__=='__main__':
    S=lambda s:{"set":s}
    for k in ('hex8','hex20','tet10','shell'):
        z=0 if k=='shell' else C; tip=[A,B/2,0] if k=='shell' else TIP
        if k!='shell':
            test(k,'pressure on the end face',{"type":"pressure","set":"tip","magnitude":10},[-2000,0,0],TIP)
            test(k,'traction on the end face',{"type":"traction","set":"tip","vector":[3,4,5]},[600,800,1000],TIP)
            test(k,'total force on the end face',{"type":"force","target":S('tip'),"vector":[300,400,500]},[300,400,500],TIP)
            test(k,'total force on an edge',{"type":"force","target":S('tip_edge'),"vector":[300,400,500]},[300,400,500],[A,B/2,C])
            test(k,'liquid on top, surface at 60 mm',{"type":"hydrostatic_pressure","set":"top","density":1e-6,"level":60,"gravity":9810,"up":[0,0,1]},[0,0,-.4905*2000],[A/2,B/2,C])
            test(k,'moment on the end face',{"type":"moment","target":S('tip'),"vector":[1000,2000,3000]},[0,0,0],TIP,[1000,2000,3000])
        test(k,'pressure on '+('the shell' if k=='shell' else 'top'),{"type":"pressure","set":"top","magnitude":1},[0,0,2000 if k=='shell' and SHELL_UP else -2000],[A/2,B/2,z])
        test(k,'total force on a corner',{"type":"force","target":S('corner'),"vector":[300,400,500]},[300,400,500],[A,B,z])
        if k=='shell':
            test(k,'total force on the end edge',{"type":"force","target":S('tip'),"vector":[300,400,500]},[300,400,500],tip)
            test(k,'total moment on the end edge',{"type":"moment","target":S('tip'),"vector":[1000,2000,3000]},[0,0,0],tip,[1000,2000,3000])
        M=[1000,0 if k=='shell' else 2000,3000]
        test(k,'remote load, 30 mm off the end',{"type":"remote_load","set":"tip","point":[A+30,B/2,z],"force":[300 if k!='shell' else 0,400,0 if k=='shell' else 500],"moment":M},[300 if k!='shell' else 0,400,0 if k=='shell' else 500],[A+30,B/2,z],M)
        test(k,'gravity',{"type":"gravity","acceleration":[100,200,-9810]},[.02,.04,-1.962],[A/2,B/2,0 if k=='shell' else C/2])
        test(k,'force per volume',{"type":"body_force","set":"all","vector":[.01,.02,.03]},[200,400,600],[A/2,B/2,0 if k=='shell' else C/2])
        P=[A+30,B/2,z]; F,M=[300,400,500],[1000,2000,3000]
        for kind in ('kinematic','distributing'):
            test(k,'reference point, '+kind,{"type":"force","target":{"reference_point":"R"},"vector":F},F,P,M,[("model.reference_point.create",{"name":"R","xyz":P}),("model.coupling.create",{"name":"k","reference_point":"R","set":"tip","kind":kind})],moment=M)
    supports()
