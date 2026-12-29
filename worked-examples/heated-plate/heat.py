import sys,math; sys.path.insert(0,'..'); from fc import *
E,NU,AL,T1,a,b=10.4e6,1/3,12.7e-6,150.,18.,12.
XS=[0,7.2,12.6,16.2]; YS=[1.5,5.75,9.5]
# read from the report's Figs. 7(a), 8(b) and 9(b), ksi, about +-0.1
M={'x':[[-6.6,-.25,4.95],[-5.0,.15,3.5],[-2.75,.45,1.6],[-.95,.2,.3]],'y':[[-1.35,-.8,-.35],[-1.45,-.85,-.2],[.2,.4,.35],[3.45,2.3,.75]],'xy':[[.35,.05,.3],[-.9,-1.55,-.9],[-1.1,-2.15,-1.5],[-.8,-1.3,-.7]]}
def theory(x,y):
    c,s=math.cosh(.1759*x),math.sinh(.1759*x); C,S=math.cos(.0923*x),math.sin(.0923*x)
    return 1651*(y-6)*(1-.0987*s*S-.1528*c*C),82.55*(y*y-12*y)*(.0326*c*S+.3600*s*C),2.752*(y**3-18*y*y+864)*(.2750*s*S-.6634*c*C)*(-1 if 0 else 1)
def lin(p,q,n): return [p+(q-p)*i/n for i in range(n+1)]
def solve(kind,h):
    # nodes on the gauge points
    X=sorted({round(v,9) for p,q in ((0,7.2),(7.2,12.6),(12.6,16.2),(16.2,18.)) for v in lin(p,q,max(1,round((q-p)/h)))}); Yy=sorted({round(v,9) for p,q in ((0,1.5),(1.5,5.75),(5.75,9.5),(9.5,12.)) for v in lin(p,q,max(1,round((q-p)/h)))})
    m=Mesh(tol=1e-6)
    if kind=='solid': m.hexes(lambda u,v,w:(u,v,w*.25),X,Yy,1,'p')
    else:
        mid=lambda A,i:A[i//2] if i%2==0 else (A[i//2]+A[i//2+1])/2
        for i in range(len(X)-1):
            for j in range(len(Yy)-1):
                m.add('CPS8',[m.node((mid(X,2*i+p),mid(Yy,2*j+q),0.)) for p,q in ((0,0),(2,0),(2,2),(0,2),(1,0),(2,1),(1,2),(0,1))],'p')
    m.write(kind+'.inp'); c=[("deck.read",{"format":"abaqus","units":"in-lbf-s-psi","path":os.path.abspath(kind+'.inp')}),("model.units",{"system":"in-lbf-s-psi"}),
      ("model.material.create",{"name":"Al","elastic":{"type":"isotropic","young":E,"poisson":NU},"thermal":{"expansion":AL,"reference_temperature":80}}),
      ("model.set.create",{"name":"a","elements":m.sets['p'],"nodes":list(range(1,len(m.xyz)+1))}),("model.section.create",{"name":"a","set":"a","material":"Al","kind":{"type":"solid"} if kind=='solid' else {"type":"plane_stress","thickness":.25}})]
    S=lambda n,f,v:c.extend([("model.set.create",{"name":n,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]}),("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3})])
    S('sx',lambda p:p[0]<1e-9,[0,None,None]); S('sy',lambda p:p[1]<1e-9,[None,0,None]); bc=['sx','sy']
    if kind=='solid': S('sz',lambda p:p[2]<1e-9 and p[0]<1e-9 and p[1]<1e-9 or p[2]<1e-9 and p[1]<1e-9 and p[0]>18-1e-9 or p[2]<1e-9 and p[0]<1e-9 and p[1]>12-1e-9,[None,None,0]); bc.append('sz')
    c+=[("model.load.create",{"name":"T","type":"temperature_field","target":{"set":"a"},"expression":"80 + 150*(1 - y/12)","length_unit":"in","temperature_unit":"°F"}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":bc,"loads":["T"]}),("solve.static",{"step":"S"})]
    n=[[m.node((x,y,0.)) for y in YS] for x in XS]; edge=m.node((18.,0,0)); c.append(("solve.probe",{"step":"S","nodes":sorted({k for r in n for k in r}|{edge,m.node((0,0,0)),m.node((0,12.,0))})})); r=run(c,kind+'.json'); by={q['node']:q['stress'] for q in r[-1]['nodes']}
    print(kind,h,len(m.xyz),'nodes; sx at centre %.0f, at the cold edge %.0f, sy at the middle of the end %.0f'%(by[m.node((0,0,0))][0],by[m.node((0,12.,0))][0],by[edge][1]),r[-2]['warnings']); return [[by[k] for k in q] for q in n]
if __name__=="__main__":
    solve('plane',1.); R=solve('plane',.5); solve('plane',.25); Q=solve('solid',1.)
    tot={}
    for k,ci,ti in (('x',0,0),('y',1,2),('xy',3,1)):
        for i,x in enumerate(XS):
            for j,y in enumerate(YS):
                me,fc,so,th=M[k][i][j],R[i][j][ci]/1e3,Q[i][j][ci]/1e3,theory(x,y)[ti]/1e3; tot.setdefault(k,[]).append((me-fc,th-fc)); print('s%-2s x %5.1f y %5.2f measured %6.2f FieldCraft %6.2f solid %6.2f report theory %6.2f'%(k,x,y,me,fc,so,th))
        print('   largest difference measured-FC %.2f, theory-FC %.2f'%(max(abs(p[0]) for p in tot[k]),max(abs(p[1]) for p in tot[k])))
