"""How much of the outside load does the bolt take? The single bolt joint of Williams, Anley, Nash and Gray (Strathclyde), their Figure 4, axisymmetric; measured bolt force from their Figures 6 and 7."""
from bolt import *
TEST={6:[(.2,1.0072),(.4,1.0131),(.6,1.0215),(.709,1.0278)],17:[(.2,1.0035),(.4,1.0075),(.6,1.0124),(.793,1.0206)]}
def joint(f=2,mu=0.,share=(0,),dT=-20,mi=16,forget=False):
    """f divides the mesh; share: outside loads as parts of 12 kN, one step each"""
    g=Joint(); B=lambda p,x0,x1,y0,y1,nx,ny,tag='':g.box(p,(x0,y0),(x1,y1),(nx*f,ny*f),tag=tag)
    for y0,y1,n in ((-22.26,-15,4),(-15,15,14),(15,19.04,3)):
        B('bolt',0,3.175,y0,y1,3,n,'shank' if n==14 else '')
        if n!=14: B('bolt',3.175,5.6,y0,y1,3,n)
    for p,s in (('upper',1),('lower',-1)):
        for x0,x1,nx in ((3.925,5.6,2),(5.6,9,4),(9,22,9)):
            B(p,x0,x1,*sorted((0,s*15)),nx,8)
            if x0==9: B(p,x0,x1,*sorted((s*15,s*30)),nx,6)
    g.material('Rig',205000); g.material('Bolt',201000,thermal={"conductivity":50,"expansion":1.2e-4})       # a made-up expansion: a real one would need cooling below absolute zero
    for p,m in (('bolt','Bolt'),('upper','Rig'),('lower','Rig')): g.section(p,m,'axisymmetric')
    for n,p,f_ in (('Ub','upper',lambda x:near(x[1],0)),('Dt','lower',lambda x:near(x[1],0)),('Ut','upper',lambda x:near(x[1],15) and x[0]<9.01),('Db','lower',lambda x:near(x[1],-15) and x[0]<9.01),
        ('Hb','bolt',lambda x:near(x[1],15) and x[0]>3.1),('Nt','bolt',lambda x:near(x[1],-15) and x[0]>3.1),('Wu','upper',lambda x:near(x[0],9) and x[1]>14.9),('Wd','lower',lambda x:near(x[0],9) and x[1]<-14.9)): g.faces(n,p,f_)
    g.nodes('hold','lower',lambda x:near(x[1],0) and near(x[0],3.925)); g.nodes('axis','bolt',lambda x:near(x[0],0)); g.elements('shank',lambda e:e[2]=='shank')
    for n,a,b in (('plates','Dt','Ub'),('head','Ut','Hb'),('nut','Db','Nt')): g.contact(n,a,b,mu)
    g.hold('hold','hold',(None,0,None)); g.hold('axis','axis',(0,None,None)); g.cool('shank',dT); k=dict(nonlinear_geometry=False,max_iterations=mi); g.step('Tighten',['tighten'],initial_increment=1.,**k); last='Tighten'
    for i,p in enumerate(share):
        for n,s in (('Wu',1),('Wd',-1)): g.load('%s%d'%(n,i),'traction',n,[0,s*p*12000/(2*math.pi*9*15),0])
        g.step('P%d'%i,([] if forget else ['tighten'])+['Wu%d'%i,'Wd%d'%i],after=last,**k); last='P%d'%i
    return g.solve('Tighten',*['P%d'%i for i in range(len(share))])
def curve(f,mu,share=(.2,.4,.6,.8,.9,1.,1.1),**k):
    r=joint(f,mu,share,**k)
    if isinstance(r,str): return r[:330]
    F=force(r['Tighten'],1); return round(F),[(round(p*12000/F,3),round(force(r['P%d'%i],1)/F,4),round(abs(force(r['P%d'%i],2)))) for i,p in enumerate(share)],set(w for q in r.values() for w in q['warnings'])
if __name__=='__main__':
    for f in (1,2,4,8):
        for mu in (0.,.3,.8): print(f,mu,curve(f,mu),flush=True)
