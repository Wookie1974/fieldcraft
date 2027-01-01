"""The platform in three models: `beams` (shell deck, everything else beam elements on the deck's nodes, as one draws it first), `offset` (the same with each beam at its real depth, see issue 2259) and `shells` (every plate and wall a shell)."""
import sys,os,math,json; sys.path.insert(0,'..'); from fc import run,Mesh
from hand import *
HERE=os.path.dirname(os.path.abspath(__file__)); W2=BB/2; C2=(CB-CT)/2; ZF=-(T/2+BH-BF/2); ZC=-(T/2+BH+HC)   # bottom flange's middle, foot of the columns
def line(L,h):                                            # mesh lines along a side: edges of flanges and column walls, stiffeners every SB, about h between
    k=sorted([-W2,-C2,-C2/2,0,C2/2,C2,W2]); k=k+[L+v for v in k]; k=sorted(k+[SB*i for i in range(1,int(L/SB)) if L==LX]); o=[k[0]]
    for a,b in zip(k,k[1:]): n=max(1,round((b-a)/h)); o+=[a+(b-a)*i/n for i in range(1,n+1)]
    return o
def model(kind,h=25.,offset=True):
    deep=kind=='offset'; name=kind; kind='beams' if deep else kind
    m=Mesh(); X,Y=line(LX,h),line(LY,h); near=lambda v,L:min(abs(v),abs(v-L))<W2
    for i in range(len(X)-1):
        for j in range(len(Y)-1):
            x,y=(X[i]+X[i+1])/2,(Y[j]+Y[j+1])/2; rim=near(x,LX) or near(y,LY)
            P=lambda z:[(X[i],Y[j],z),(X[i+1],Y[j],z),(X[i+1],Y[j+1],z),(X[i],Y[j+1],z)]
            if kind=='beams':
                if -1<x<LX+1 and -1<y<LY+1: m.quad(P(0.),'deck')
            else:
                inside=AFTER and min(abs(x),abs(x-LX))<C2 and min(abs(y),abs(y-LY))<C2; out=max(-x,x-LX,-y,y-LY)>W2 and not inside      # inside a column that runs through
                if not out: m.quad(P(0.),'rim' if rim and not inside else 'deck')
                if inside: m.quad(P(ZF),'plate')
                elif rim and not out: m.quad(P(ZF),'flange')
    st=[SB*i for i in range(1,NS+1)]
    if kind=='beams':
        seg=lambda A,name:[m.add('B31',[m.node(p),m.node(q)],name) for p,q in zip(A,A[1:])]
        XX=[v for v in X if -.01<v<LX+.01]; YY=[v for v in Y if -.01<v<LY+.01]
        for y in (0,LY): seg([(x,y,0) for x in XX],'beamx')
        for x in (0,LX): seg([(x,y,0) for y in YY],'beamy')
        for x in st: seg([(x,y,0) for y in YY],'stiff')
        hh=-ZC if deep else HC+BH/2; n=round(hh/100)
        for x in (0,LX):
            for y in (0,LY): seg([(x,y,-hh+hh*i/n) for i in range(n+1)],'column')
    else:
        Zw=[0]+[-SH*i/max(1,round(SH/h)) for i in range(1,max(1,round(SH/h))+1)]; a=Zw[-1]; n=max(1,round((a-ZF)/h)); Zb=Zw+[a+(ZF-a)*i/n for i in range(1,n+1)]
        for y in (0,LY): m.grid([[(x,y,z) for z in Zb] for x in X if (C2-.01<x<LX-C2+.01 if AFTER else True)],'web')
        for x in (0,LX): m.grid([[(x,y,z) for z in Zb] for y in Y if (C2-.01<y<LY-C2+.01 if AFTER else True)],'web')
        for x in st: m.grid([[(x,y,z) for z in Zw] for y in Y if -.01<y<LY+.01],'stiff')
        r=[-C2,-W2,-C2/2,0,C2/2,W2,C2] if AFTER else [-C2,-C2/2,0,C2/2,C2]; n=round((ZF-ZC)/h); Z=[ZC+(ZF-ZC)*i/n for i in range(n+1)]+(Zb[::-1][1:] if AFTER else [])
        for x in (0,LX):
            for y in (0,LY):
                for s in (-C2,C2): m.grid([[(x+s,y+v,z) for z in Z] for v in r],'column'); m.grid([[(x+v,y+s,z) for z in Z] for v in r],'column')
    f=HERE+'/%s%s.inp'%(name,'-after' if AFTER else ''); m.write(f)
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),("model.material.create",{"name":"S235","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":RHO}),("model.material.strength",{"name":"S235","yield":FY})]
    sec={'deck':{"type":"shell","thickness":T},'rim':{"type":"shell","thickness":T+BF,**({"offset":BF/2/(T+BF)} if offset else {})},'flange':{"type":"shell","thickness":BF},'plate':{"type":"shell","thickness":TP},'web':{"type":"shell","thickness":BW},
         'stiff':{"type":"shell","thickness":ST},'column':{"type":"shell","thickness":CT}}
    if kind=='beams':
        I={"type":"i","height":BH,"width":BB,"web":BW,"flange":BF}
        sec.update(beamx={"type":"beam","profile":I,"orientation":[0,1,0]},beamy={"type":"beam","profile":I,"orientation":[1,0,0]},stiff={"type":"beam","profile":{"type":"rectangle","width":ST,"height":SH},"orientation":[1,0,0]},column={"type":"beam","profile":{"type":"box","width":CB,"height":CB,"thickness":CT},"orientation":[1,0,0]})
        if deep:
            for p,d in (("beamx",BH),("beamy",BH),("stiff",SH)): sec[p]["offset"]={"type":"global","vector":[0,0,-(T+d)/2]}
    for p in sorted(m.sets): c+=[("model.set.create",{"name":"e_"+p,"elements":m.sets[p]}),("model.section.create",{"name":p,"set":"e_"+p,"material":"S235","kind":sec[p]})]
    S=lambda name,t:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if t(p)]}))
    z0=min(p[2] for p in m.xyz); feet=[]
    for a,x in enumerate((0,LX)):
        for b,y in enumerate((0,LY)):
            k='foot%d%d'%(a,b); feet.append(k); S(k,lambda p:p[2]<z0+.01 and abs(p[0]-x)<60 and abs(p[1]-y)<60)
            if kind=='beams': c.append(("model.boundary_condition.create",{"name":k,"type":"displacement","target":{"set":k},"values":[0,0,0,None,None,0]}))
            else: c+=[("model.reference_point.create",{"name":'P'+k,"xyz":[x,y,z0],"label":9000001+2*a+b}),("model.coupling.create",{"name":k,"reference_point":'P'+k,"set":k,"kind":"kinematic"}),("model.boundary_condition.create",{"name":k,"type":"displacement","target":{"reference_point":'P'+k},"values":[0,0,0,None,None,0]})]
    top=m.sets['deck']+m.sets.get('rim',[]); c.append(("model.set.create",{"name":"top","faces":[{"element":e,"face":1} for e in top]}))
    A=(LX+2*W2)*(LY+2*W2) if kind=='shells' else LX*LY
    for n,k in (('G_d',GG),('G_s',1.)): c.append(("model.load.create",{"name":n,"type":"gravity","acceleration":[0,0,-g*k]}))
    for n,k in (('Q_d',GQ),('Q_s',1.)): c.append(("model.load.create",{"name":n,"type":"pressure","set":"top","magnitude":Q*k*LX*LY/A}))   # the same total on both models
    H=HQ*Q*LX*LY; phi=column()['V']*lean(HC+BH/2)
    for d,v in (('x',[1,0,0]),('y',[0,1,0])):
        for n,k in (('_d',GQ*H+phi),('_s',H)): c.append(("model.load.create",{"name":"H"+d+n,"type":"traction","set":"top","vector":[k*a/A for a in v]}))
    BC=feet; stp=lambda n,p,l:c.append(("model.step.create",{"name":n,"procedure":p,"boundary_conditions":BC,"loads":l}))
    stp('Down',{"type":"static"},['G_d','Q_d']); stp('Sx',{"type":"static"},['G_d','Q_d','Hx_d']); stp('Sy',{"type":"static"},['G_d','Q_d','Hy_d']); stp('Serve',{"type":"static"},['G_s','Q_s']); stp('SwayX',{"type":"static"},['Hx_s']); stp('SwayY',{"type":"static"},['Hy_s'])
    stp('Modes',{"type":"frequency","modes":6},[]); stp('Buckle',{"type":"buckle","modes":6},['G_d','Q_d'])
    return m,c
def near(m,p): return min(range(len(m.xyz)),key=lambda i:sum((a-b)**2 for a,b in zip(m.xyz[i],p)))+1
if __name__=='__main__':
    kind=sys.argv[1]; h=float(sys.argv[2]) if len(sys.argv)>2 else 25.
    m,c=model(kind,h); k=len(c); st=('Down','Sx','Sy','Serve','SwayX','SwayY'); pts={'middle of the deck, on a stiffener':near(m,(1500,1000,0)),'between stiffeners':near(m,(1250,1000,0)),'middle of the long beam':near(m,(1500,0,0)),'corner':near(m,(0,0,0))}
    c+=[("solve.static",{"step":s}) for s in st]+[("solve.frequency",{"step":"Modes"})]+([("solve.buckle",{"step":"Buckle"})] if kind=='shells' else [])
    j=len(c); c+=[("solve.probe",{"step":s,"nodes":list(pts.values())}) for s in ('Serve','SwayX','SwayY')]
    r=run(c); print(kind,h,len(m.xyz),'nodes',m.n,'elements',r[k]['dofs'],'unknowns'); print(' warnings',[(s,x['warnings']) for s,x in zip(st,r[k:]) if x['warnings']])
    print(' largest von Mises',[(s,round(x['max_von_mises']['value'],1),[round(v) for v in m.xyz[x['max_von_mises']['node']-1]]) for s,x in zip(st,r[k:]) if x.get('max_von_mises')])
    for (n,i),x in zip(pts.items(),r[j]['nodes']): print('  sinks %.2f mm'%-[q for q in r[j]['nodes'] if q['node']==i][0]['displacement'][2],n)
    for a,x in zip('xy',r[j+1:]): print('  sway %s %.2f mm'%(a,max(abs(q['displacement']['xy'.index(a)]) for q in x['nodes'])))
    f=r[k+6]; print(' frequencies',[round(q['frequency'],2) for q in f['modes']],f.get('warnings'),'mass',f.get('total_mass'))
    if kind=='shells': print(' buckling',[round(q['load_factor'],2) for q in r[k+7]['modes']],r[k+7]['warnings'])
