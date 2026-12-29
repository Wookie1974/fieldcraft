from b import *
def shell(k,tp=1.,d=.875,n=4,Es=199948.):
    m=Mesh(); r=d/2; rings={}
    def add(x0,x1,y0,y1):
        cx,cy=(x0+x1)/2,(y0+y1)/2; ns=[]
        for kk in range(4):
            a0=math.pi/4+kk*math.pi/2
            def f(u,v):
                s=-1+2*u; side=[(-s,1),(-1,-s),(s,-1),(1,s)][kk]; an=a0+u*math.pi/2; c=(r*math.cos(an),r*math.sin(an)); return ((cx+c[0]+(side[0]*1.5-c[0])*v)*IN,(cy+c[1]+(side[1]*1.5-c[1])*v)*IN,0)
            m.grid([[f(1-i/n,v) for v in (0,.15,.4,.7,1)] for i in range(n+1)],'plate'); ns+=[m.node(f(i/n,0)) for i in range(n+1)]
        rings[(cx,cy)]=sorted(set(ns))
    plain=lambda x0,x1,y0,y1:m.grid([[(x*IN,y*IN,0) for y in lin(y0,y1,n)] for x in lin(x0,x1,n)],'plate')
    plate_cells(add,plain); m.write('shell.inp')
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath('shell.inp')}),mat(Es),("model.set.create",{"name":"a","elements":m.sets['plate']}),("model.section.create",{"name":"a","set":"a","material":"St","kind":{"type":"shell","thickness":tp*IN}})]
    for i,b in enumerate(B):
        c+=[("model.set.create",{"name":"h%d"%i,"nodes":rings[b]}),("model.reference_point.create",{"name":"R%d"%i,"xyz":[b[0]*IN,b[1]*IN,0]}),("model.coupling.create",{"name":"h%d"%i,"reference_point":"R%d"%i,"set":"h%d"%i,"kind":"kinematic"}),
            ("model.connector.create",{"name":"b%d"%i,"kind":"bushing","first":{"reference_point":"R%d"%i},"stiffness":[k,k,1e6,1e8,1e8,0]})]
    c.append(("model.set.create",{"name":"ld","nodes":[j+1 for j,p in enumerate(m.xyz) if p[0]>18.7*IN and p[1]>1.49*IN]}))
    c+=[("model.load.create",{"name":"P","type":"remote_load","set":"ld","point":[*PT,0],"force":[*LOAD,0]}),("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":[],"loads":["P"]}),("solve.static",{"step":"U"})]
    s=run(c,'shell.json')[-1]; out('shell plate, bolts as springs %g N/mm, E %g, %d nodes'%(k,Es,len(m.xyz)),[(-k*p['displacement'][0]/P,-k*p['displacement'][1]/P) for p in s['reference_points']]); print(s['reaction_total'],s['warnings'])
shell(55000); shell(5e5); shell(55000,Es=2e8)
