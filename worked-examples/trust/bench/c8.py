"""Roller on a block (NAFEMS R0094, first test): steel cylinder of radius 50 on aluminium, plane strain, no friction, 35 kN to the mm; Hertz: half width 6.21 mm, 3,585 MPa. FC=... python3 c8.py"""
from c7 import *; from fc import graded
R=50.; E1,E2,NU=210e3,70e3,.3; ES=2*E1*E2/((1-NU**2)*(E1+E2))
def hertz(F): return math.sqrt(8*F*R/math.pi/ES),math.sqrt(F*ES/2/math.pi/R)
def roller(h,geo=True,kind='quad4',F=35e3,form={"incompatible_modes":True},W_=100.,H_=200.,main='block'):
    m=Mesh(1e-6); K=lambda u,v:(R*u*math.sqrt(1-v*v/2),R+R*v*math.sqrt(1-u*u/2)); near=10.
    U=[x/R/math.sqrt(.5) for x in graded(0,near,h,h)]; U=U+graded(U[-1],1.,h/R*1.4,.12)[1:]; V=[-1+x/R for x in graded(0,near,h,h)]; V=V+graded(V[-1],1.,h/R,.12)[1:]
    G=[[(*K(u,v),0) for v in V] for u in U]
    def put(G,part):
        for i in range(len(G)-1):
            for j in range(len(G[0])-1): q=[G[i][j],G[i+1][j],G[i+1][j+1],G[i][j+1]]; [m.quad(x,part) for x in ([q] if kind=='quad4' else [q[:3],[q[0],q[2],q[3]]])]
    put(G,'roll'); X=graded(0,near,h*1.0,h)+graded(near,W_,h,12.)[1:]; Y=[-y for y in reversed(graded(0,near,h,h)+graded(near,H_,h,20.)[1:])]; n0=len(m.xyz)
    # the block's nodes apart from the cylinder's although they touch at one point
    f1='/tmp/_r%d.inp'%os.getpid(); off=n0; mb=Mesh(1e-6); m2=m; m=mb; put([[(x,y,0) for y in Y] for x in X],'block'); mb=m; m=m2
    open(f1,'w').write('*HEADING\nown mesh\n*NODE\n'+''.join('%d, %.10g, %.10g\n'%(i+1,*p[:2]) for i,p in enumerate(m.xyz))+''.join('%d, %.10g, %.10g\n'%(i+1+off,*p[:2]) for i,p in enumerate(mb.xyz))+''.join('*ELEMENT, TYPE=%s, ELSET=%s\n'%({'S4':'CPE4','S3':'CPE3'}[k],pt)+''.join('%d, %s\n'%(l+o2,', '.join(str(a+o1) for a in nn)) for l,nn in els) for mm,o1,o2 in ((m,0,0),(mb,off,m.n)) for (k,pt),els in mm.el.items()))
    def edges(mm,o1,o2,test):
        o=[]
        for els in mm.el.values():
            for l,nn in els:
                for i in range(len(nn)):
                    a,b=mm.xyz[nn[i]-1],mm.xyz[nn[(i+1)%len(nn)]-1]
                    if test(a) and test(b): o.append({"element":l+o2,"edge":i+1})
        return o
    N=lambda nm,mm,o,f:("model.set.create",{"name":nm,"nodes":[i+1+o for i,p in enumerate(mm.xyz) if f(*p)]}); low=lambda p:abs(math.hypot(p[0],p[1]-R)-R)<1e-4 and p[1]<R*.5
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f1})]+[("model.material.create",{"name":a,"elastic":{"type":"isotropic","young":e,"poisson":NU}}) for a,e in (('St',E1),('Al',E2))]+[("model.section.create",{"name":a,"set":a,"material":b,"kind":{"type":"plane_strain","thickness":1.},**({"formulation":form} if form and kind=='quad4' else {})}) for a,b in (('roll','St'),('block','Al'))]
    c+=[("model.set.create",{"name":"under","edges":edges(m,0,0,low)}),("model.set.create",{"name":"table","edges":edges(mb,off,m.n,lambda p:abs(p[1])<1e-9 and p[0]<40)}),N('sx',m,0,lambda x,y,z:x<1e-9),N('sx2',mb,off,lambda x,y,z:x<1e-9),N('foot',mb,off,lambda x,y,z:y<-H_+1e-6),N('top',m,0,lambda x,y,z:y>2*R-3.),N('line',m,0,lambda x,y,z:low((x,y)) and x<near)]
    a,b=('table','under') if main=='block' else ('under','table'); c+=[("interaction.contact.pair",{"name":"c","main":a,"secondary":b}),bc('sx','sx',[0]+[None]*5),bc('sx2','sx2',[0]+[None]*5),bc('foot','foot',[None,0]+[None]*4)]
    def solve(u): return run(c+[bc('push','top',[None,-u]+[None]*4),("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":geo,"initial_increment":.1,"max_increment":.25,"line_search":True,"max_iterations":30},"boundary_conditions":["sx","sx2","foot","push"],"loads":[]}),("solve.nonlinear",{"step":"S"}),("solve.probe",{"step":"S","set":"line"})],threads=4)
    u=.6; q=None
    for _ in range(4):
        r=solve(u); k=r[-2]['contacts'][0]; f=2*k['normal_force']; 
        if abs(f/F-1)<.004: break
        u*=(F/f)**.93
    os.remove(f1); a,p=hertz(f); pm=k['max_pressure']['value'] if isinstance(k['max_pressure'],dict) else k['max_pressure']; return len(m.xyz)+len(mb.xyz),f,pm,p,a,k,u,r,c
if __name__=='__main__':
    print('Hertz at 35 kN: half width %.3f, %.1f MPa'%hertz(35e3))
    for h,geo,kind,form in ((1.,False,'quad4',{"incompatible_modes":True}),(.5,False,'quad4',{"incompatible_modes":True}),(.25,False,'quad4',{"incompatible_modes":True}),(.5,True,'quad4',None),(.25,True,'quad4',None),(.5,True,'tri3',None),(.25,True,'tri3',None)):
        try: n,f,pm,p,a,k,u,r,c=roller(h,geo,kind,form=form)
        except SystemExit as e: print(h,geo,kind,form,'STOPS',' '.join(str(e).split())[100:420]); continue
        print('h %.2f %s %s %s nodes %d: load %.0f N, pressure %.1f, Hertz %.1f: %+.2f %%; half width %s, Hertz %.3f; pushed %.3f'%(h,'large' if geo else 'small',kind,'good bending' if form else '',n,f,pm,p,100*(pm/p-1),k.get('contact_area'),a,u),flush=True)
    print({x:(v if not isinstance(v,(list,dict)) else '..') for x,v in k.items()})
