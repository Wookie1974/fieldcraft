import sys,math; sys.path.insert(0,'..'); from fc import *
IN=25.4; P=44482.2; LOAD=(.6*P,-.8*P); PT=(20*IN,5*IN)
B=[(-3,-3),(-3,0),(-3,3),(3,-3),(3,0),(3,3)]
def book():
    J=90.;M=-(.6*5)-(.8*20); ax=-(-.8)*J/(6*M)*-1; 
    r=[]
    for x,y in B: # forces ON the plate from the bolts: balance P and M
        r.append((-.6/6-(-M)*0+(M/J)*y,.8/6-(M/J)*x))
    return r
def out(name,R):
    b=book(); print(name); worst=0
    for (x,y),f,g in zip(B,R,b):
        F=math.hypot(*f);G=math.hypot(*g); worst=max(worst,abs(F-G)/1.061); print('  bolt (%+d,%+d) Rx %+.3f Ry %+.3f R %.3f | book %+.3f %+.3f %.3f | %+.1f%%'%(x,y,*f,F,*g,G,100*(F/G-1)))
    print('  sum',[round(sum(f[i] for f in R),4) for i in(0,1)])
mat=lambda E=199948.:("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":E,"poisson":.3}})
def rigid(k=2e5):
    c=[("mesh.node.add",{"label":i+1,"xyz":[x*IN,y*IN,0]}) for i,(x,y) in enumerate(B)]+[("mesh.node.add",{"label":7,"xyz":[*PT,0]})]
    c+=[("mesh.element.add",{"label":i+1,"kind":"beam2","nodes":[i+1,7]}) for i in range(6)]
    c+=[mat(2e13),("model.set.create",{"name":"b","elements":list(range(1,7))}),("model.section.create",{"name":"b","set":"b","material":"St","kind":{"type":"beam","profile":{"type":"rectangle","width":100,"height":100},"orientation":[0,0,1]}}),
        ("model.set.create",{"name":"n","nodes":list(range(1,7))}),("model.set.create",{"name":"p","nodes":[7]}),
        ("model.spring.create",{"name":"kx","type":"spring","stiffness":k,"first":{"set":"n"},"direction":{"dof":1}}),("model.spring.create",{"name":"ky","type":"spring","stiffness":k,"first":{"set":"n"},"direction":{"dof":2}}),
        ("model.boundary_condition.create",{"name":"pl","type":"displacement","target":{"set":"n"},"values":[None,None,0,0,0,None]}),
        ("model.load.create",{"name":"P","type":"force","target":{"set":"p"},"vector":[*LOAD,0]}),
        ("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":["pl"],"loads":["P"]}),("solve.static",{"step":"U"}),("solve.probe",{"step":"U","nodes":list(range(1,7))})]
    r=run(c,'rigid.json')[-1]['nodes']; out('rigid plate on springs',[(-k*n['displacement'][0]/P,-k*n['displacement'][1]/P) for n in r])
def lin(a,b,n): return [a+(b-a)*i/n for i in range(n+1)]
def plate_cells(add,plain,n=4):
    """squares with a bolt circle in them, plain squares elsewhere: 9 in deep, x from -4.5 to 21"""
    xs=[-4.5,-1.5,1.5,4.5,7.5,10.5,13.5,16.5,18.75,21]
    for i in range(len(xs)-1):
        for y0 in (-4.5,-1.5,1.5):
            c=((xs[i]+xs[i+1])/2,y0+1.5)
            (add if c in B else plain)(xs[i],xs[i+1],y0,y0+3)
def solid(tp=1.,lb=1.5,d=.875,n=4,nzp=2,nzb=4,fine=1):
    m=Mesh(); r=d/2
    def ring(cx,cy):
        # four O-grid blocks and a core square, as maps of (u,v) in inches
        maps=[]; q=r*.6
        for k in range(4):
            a0=math.pi/4+k*math.pi/2
            def f(u,v,k=k,a0=a0):  # u along the side (counter-clockwise), v from the circle out
                s=(-1+2*u); side=[(-s,1),(-1,-s),(s,-1),(1,s)][k]
                an=a0+u*math.pi/2; c=(r*math.cos(an),r*math.sin(an)); return (cx+c[0]+(side[0]*1.5-c[0])*v,cy+c[1]+(side[1]*1.5-c[1])*v)
            def g(u,v,k=k,a0=a0):  # from the core square to the circle
                s=(-1+2*u); side=[(-s,1),(-1,-s),(s,-1),(1,s)][k]; an=a0+u*math.pi/2; c=(r*math.cos(an),r*math.sin(an)); qq=q*.72; w=(side[0]*qq,side[1]*qq)
                return (cx+w[0]+(c[0]-w[0])*v,cy+w[1]+(c[1]-w[1])*v)
            maps.append((f,g))
        core=lambda u,v:(cx+(2*u-1)*q*.72,cy+(2*v-1)*q*.72)
        return maps,core
    ex=lambda fn,z0,z1:(lambda u,v,w:(*[c*IN for c in fn(u,v)],(z0+w*(z1-z0))*IN))
    rev=lambda fn:(lambda u,v:fn(1-u,v))
    def add(x0,x1,y0,y1):
        maps,core=ring((x0+x1)/2,(y0+y1)/2)
        for f,g in maps:
            m.hexes(ex(rev(f),0,tp),n,[0,.15,.4,1],nzp,'plate'); m.hexes(ex(rev(g),0,tp),n,1,nzp,'bolt'); m.hexes(ex(rev(g),-lb,0),n,1,nzb,'bolt')
        m.hexes(ex(core,0,tp),n,n,nzp,'bolt'); m.hexes(ex(core,-lb,0),n,n,nzb,'bolt')
    plain=lambda x0,x1,y0,y1:m.hexes(ex(lambda u,v:(x0+u*(x1-x0),y0+v*(y1-y0)),0,tp),n,n,nzp,'plate')
    plate_cells(add,plain); m.write('solid.inp')
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath('solid.inp')}),mat(),("model.set.create",{"name":"a","elements":m.sets['plate']+m.sets['bolt']}),("model.section.create",{"name":"a","set":"a","material":"St","kind":{"type":"solid"}})]
    names=[]
    for i,(x,y) in enumerate(B):
        ns=[j+1 for j,p in enumerate(m.xyz) if abs(p[2]+lb*IN)<1e-4 and math.hypot(p[0]/IN-x,p[1]/IN-y)<r+1e-3]; names.append("B%d"%(i+1)); c.append(("model.set.create",{"name":names[-1],"nodes":ns})); c.append(("model.boundary_condition.create",{"name":names[-1],"type":"displacement","target":{"set":names[-1]},"values":[0,0,0,None,None,None]}))
    c.append(("model.set.create",{"name":"zp","nodes":[j+1 for j,p in enumerate(m.xyz) if abs(p[2]-0)<1e-4]}))
    c.append(("model.boundary_condition.create",{"name":"zp","type":"displacement","target":{"set":"zp"},"values":[None,None,0,None,None,None]}))
    c.append(("model.set.create",{"name":"ld","nodes":[j+1 for j,p in enumerate(m.xyz) if p[0]>18.7*IN and p[1]>1.49*IN]}))
    c+=[("model.load.create",{"name":"P","type":"remote_load","set":"ld","point":[*PT,tp/2*IN],"force":[*LOAD,0]}),
        ("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":names+["zp"],"loads":["P"]}),("solve.static",{"step":"U"}),("results.reactions",{"step":"U","sets":names})]
    r_=run(c,'solid.json'); out('solid plate %g in, bolts %g in long, %d nodes'%(tp,lb,len(m.xyz)),[(s['force'][0]/P,s['force'][1]/P) for s in r_[-1]['sets']]); print(r_[-2]['max_von_mises'],r_[-2]['warnings'][:2])
if __name__=="__main__":
    solid(); solid(lb=3.); solid(n=6,nzp=3,nzb=6)
