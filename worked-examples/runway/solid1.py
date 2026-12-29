import sys,math; sys.path.insert(0,'..'); from fc import *
H,B,TW,TF,R,L=406.4,177.9,7.9,12.8,10.2,6000.; XW=B/2-8.5; F=9375.
def mesh(h=8.,nt=3,patch=8.5,quad=True,nq=1,one=False):
    m=Mesh(); a=TW/2+R
    zs=sorted(set(graded(0,150-patch,h*1.5,h)+[150-patch+patch*i/nq for i in range(2*nq+1)]+graded(150+patch,400,h,3*h)+graded(400,L/2,3*h,150)))
    if one: zs=sorted(set([patch*i/nq for i in range(nq+1)]+graded(patch,300,h*.7,2*h)+graded(300,L/2,2*h,150)))
    Z=[z/(L/2) for z in zs]; xw=[a]+[a+(XW-patch-a)*i/max(2,round((XW-patch-a)/h)) for i in range(1,max(2,round((XW-patch-a)/h))+1)]+[XW-patch+patch*i/nq for i in range(1,2*nq+1)]
    xw=[x for x in xw if x<B/2-1e-6]+[B/2]; U=[(x-a)/(B/2-a) for x in xw]
    top={}
    for s,name in ((1,'bot'),(-1,'top')):
        Y=lambda y:y if s>0 else H-y
        def flip(P): return P if s>0 else (lambda u,v,w:P(1-u,v,w))
        fl=flip(lambda u,v,w:(a+u*(B/2-a),Y(v*TF),w*L/2)); UU=U if s>0 else [1-u for u in reversed(U)]
        els=m.hexes(fl,UU,nt,Z,'body',quad)
        if s>0: top=dict(els)
        m.hexes(flip(lambda u,v,w:(u*a,Y(v*TF),w*L/2)),3,nt,Z,'body',quad)
        def fil(u,v,w):
            t=v*math.pi/2; xr=a-R*math.sin(t); yr=TF+R-R*math.cos(t)   # arc from (a,TF) to (TW/2,TF+R)
            # blend: left side x=0 with y following v, right side the arc
            yl=TF+v*R; return (u*xr,Y(yl+(yr-yl)*u*u),w*L/2)
        m.hexes(flip(fil),3,3,Z,'body',quad)
    nweb=max(4,round((H-2*TF-2*R)/max(20,h*2)))
    m.hexes(lambda u,v,w:(u*TW/2,TF+R+v*(H-2*TF-2*R),w*L/2),3,nweb,Z,'body',quad)
    # wheel patch: top face of the lower flange, elements within the patch
    pat=[e for (i,j,k),e in top.items() if j==nt-1 and a+(U[i]+U[i+1])/2*(B/2-a)>XW-patch-1e-6 and abs((zs[k]+zs[k+1])/2-(0 if one else 150))<patch]
    return m,pat
def solve(**kw):
    m,pat=mesh(**kw); m.write('solid.inp')
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath('solid.inp')}),
       ("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":210000,"poisson":.3}}),
       ("model.set.create",{"name":"b","elements":m.sets['body']}),("model.section.create",{"name":"b","set":"b","material":"St","kind":{"type":"solid"}})]
    g=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]}))
    g('sx',lambda p:abs(p[0])<1e-6); g('sz',lambda p:abs(p[2])<1e-6); g('end',lambda p:abs(p[2]-L/2)<1e-4)
    c.append(("model.set.create",{"name":"wh","faces":[{"element":e,"face":5} for e in pat]}))
    for n,v in (('sx',[0,None,None]),('sz',[None,None,0]),('end',[0,0,None])): c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3}))
    c.append(("model.load.create",{"name":"w","type":"force","target":{"set":"wh"},"vector":[0,-F/(2 if kw.get('one') else 1),0]}))
    c.append(("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":["sx","sz","end"],"loads":["w"]})); c.append(("solve.static",{"step":"U"}))
    want={'mid shear centre':(0,H/2,0),'0 under':(TW/2+R,0,0 if kw.get('one') else 150),'0 upper':(TW/2+R,TF,0 if kw.get('one') else 150),'1 under':(XW,0,0 if kw.get('one') else 150),'1 upper':(XW,TF,0 if kw.get('one') else 150),'2 under':(B/2,0,0 if kw.get('one') else 150),'2 upper':(B/2,TF,0 if kw.get('one') else 150),'bottom at web, mid':(0,0,0),'top fibre mid':(0,H,0)}
    ids={k:m.node(p) for k,p in want.items()}; n=len(m.xyz)
    c.append(("solve.probe",{"step":"U","nodes":list(ids.values())})); r=run(c,'solid.json')
    by={x['node']:x for x in r[-1]['nodes']}
    print(kw,'nodes',n,'elements',m.n,'load',r[-2]['applied_total'],'patch',len(pat))
    for k,i in ids.items(): x=by[i]; print('  %-20s uy %.3f  long %.1f trans %.1f shear xz %.1f'%(k,x['displacement'][1],x['stress'][2],x['stress'][0],x['stress'][5]))
    return by,ids
solve(h=8.,nt=3,nq=2,one=True)
