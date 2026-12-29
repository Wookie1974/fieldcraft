from solid import *
def shell(h=8.,nq=1):
    m=Mesh(); a=TW/2+R; p=8.5; yb=TF/2; yt=H-TF/2
    Z=sorted(set(graded(0,150-p,h*1.5,h)+[150-p+p*i/nq for i in range(2*nq+1)]+graded(150+p,400,h,3*h)+graded(400,L/2,3*h,100)))
    n=round((XW-p-a)/h); X=[0,a/2]+[a+(XW-p-a)*i/n for i in range(n+1)]+[XW-p+p*i/nq for i in range(1,2*nq+1)]
    lin=lambda s,e,n:[s+(e-s)*i/n for i in range(n+1)]
    tag={}
    for y,s in ((yb,'lf'),(yt,'uf')):
        m.grid([[(x,y,z) for z in Z] for x in X],s)
    m.grid([[(0,y,z) for z in Z] for y in lin(yb,yt,24)],'web')
    pat=[l for (k,part),els in m.el.items() if part=='lf' for l,n in els if all(m.xyz[i-1][0]>XW-p-1e-6 and abs(m.xyz[i-1][2]-150)<p+1e-6 for i in n)]
    m.write('shell.inp'); c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath('shell.inp')}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":210000,"poisson":.3}})]
    for q,t in (('lf',TF),('uf',TF),('web',TW/2)): c+=[("model.set.create",{"name":"e"+q,"elements":m.sets[q]}),("model.section.create",{"name":q,"set":"e"+q,"material":"St","kind":{"type":"shell","thickness":t}})]
    g=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,q in enumerate(m.xyz) if f(q)]}))
    g('sx',lambda q:abs(q[0])<1e-6); g('sz',lambda q:abs(q[2])<1e-6); g('end',lambda q:abs(q[2]-L/2)<1e-4)
    c+=[("model.boundary_condition.create",{"name":"sx","type":"displacement","target":{"set":"sx"},"values":[0,None,None,None,0,0]}),
        ("model.boundary_condition.create",{"name":"sz","type":"displacement","target":{"set":"sz"},"values":[None,None,0,0,0,None]}),
        ("model.boundary_condition.create",{"name":"end","type":"displacement","target":{"set":"end"},"values":[0,0,None,None,None,None]}),
        ("model.set.create",{"name":"wh","faces":[{"element":e,"face":1} for e in pat]}),("model.load.create",{"name":"w","type":"force","target":{"set":"wh"},"vector":[0,-F,0]}),
        ("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":["sx","sz","end"],"loads":["w"]}),("solve.static",{"step":"U"})]
    want={'0':(a,yb,150),'1':(XW,yb,150),'2':(B/2,yb,150),'web mid':(0,yb+(yt-yb)/2,0)}; ids={k:m.node(q) for k,q in want.items()}
    pe={k:[l for (kk,part),els in m.el.items() if part!='uf' for l,n in els if i in n] for k,i in ids.items()}
    c.append(("solve.probe",{"step":"U","nodes":list(ids.values()),"elements":sorted(set(sum(pe.values(),[])))})); r=run(c,'shell.json'); P=r[-1]
    E={e['element']:e for e in P['elements']}; eln={l:n for els in m.el.values() for l,n in els}
    if 0: print(json.dumps(P['elements'][0])[:1500])
    for x in P['nodes']: 
        k=[k for k,i in ids.items() if i==x['node']][0]; print(h,k,'uy %.3f'%x['displacement'][1], 'top stress nodal',[round(v,1) for v in x['stress']])
    return m
if __name__=="__main__":
    for h,q in ((8.,2),(5.,4),(3.,8)): m=shell(h,q); print(len(m.xyz),m.n)
    N=[0,75,150,300]+[300+(3000-300)*i/18 for i in range(1,19)]
    for th in('timoshenko','euler_bernoulli'):
        c=[("mesh.node.add",{"label":i+1,"xyz":[0,0,z]}) for i,z in enumerate(N)]+[("mesh.element.add",{"label":i+1,"kind":"beam2","nodes":[i+1,i+2]}) for i in range(len(N)-1)]
        c+=[("model.set.create",{"name":"b","elements":list(range(1,len(N)))}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":210000,"poisson":.3}}),
            ("model.section.create",{"name":"b","set":"b","material":"St","kind":{"type":"beam","profile":{"type":"i","height":H,"width":B,"web":TW,"flange":TF},"orientation":[1,0,0]},"formulation":{"beam_theory":th}}),
            ("model.set.create",{"name":"m","nodes":[1]}),("model.set.create",{"name":"w","nodes":[3]}),("model.set.create",{"name":"e","nodes":[len(N)]}),
            ("model.boundary_condition.create",{"name":"m","type":"displacement","target":{"set":"m"},"values":[0,None,0,0,0,0]}),("model.boundary_condition.create",{"name":"e","type":"displacement","target":{"set":"e"},"values":[0,0,None,None,None,None]}),
            ("model.load.create",{"name":"w","type":"force","target":{"set":"w"},"vector":[0,-2*F,0]}),
            ("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":["m","e"],"loads":["w"]}),("solve.static",{"step":"U"}),("solve.probe",{"step":"U","nodes":[1],"elements":[1]})]
        r=run(c)[-1]; print(th,r['nodes'][0]['displacement'],r['elements'][0]['ends'][0])
