"""shells on shells: strips that share a load, a tube inside a tube under pressure, two tubes squeezed against each other"""
from flat import *
E=210000.; pi=math.pi
def strips(what,n1=40,n2=27,t1=2.,t2=3.,kind='quad4',main='low',R=I3,units="mm-t-s-N-MPa",L=1.,F=1.,Lx=200.,b=10.,p=.02,P=5.,up=True,low_up=True,off=(0.,0.),opt={"max_iterations":400,"line_search":True}):
    """upper strip (t1) on a lower one (t2). 'span': both on two supports, pressure on the upper. 'arm': both clamped at one end, a force at the upper one's free end"""
    s=M(R,units,L,F); z1=t2/2+t1/2+off[0]*t1*(1 if up else -1); z2=off[1]*t2*(1 if low_up else -1); G=lambda z,u_:(lambda u,v:[u,v if u_ else b-v,z])
    def grid(z,n,u_,part): return s.grid((lambda u,v:[u,v,z]) if u_ else (lambda u,v:[u,b-v,z]),lin(0,Lx,n),lin(0,b,2),kind,part)[0]
    N=grid(z1,n1,up,'Up'); Q=grid(z2,n2,low_up,'Low'); s.material(nu=0.,E=E); s.section('Up',t1,offset=off[0]); s.section('Low',t2,offset=off[1]); s.nodes('side',lambda q:abs(q[1])<1e-9); s.plane('side',[0,1,0])
    half=what=='span'
    if half:                                                     # x = 0 is the middle, x = Lx the support
        s.nodes('mid',lambda q:q[0]==0); s.plane('mid',[1,0,0]); s.nodes('sup',lambda q:abs(q[0]-Lx)<1e-9)
        s.c.append(("model.spring.create",{"name":"sup","type":"spring","stiffness":1e9*F/L,"first":{"set":"sup"},"direction":{"vector":mul(R,[0,0,1])}}))
    else: s.nodes('clamp',lambda q:q[0]==0); s.fix('clamp'); s.set('tip',nodes=[N[n1,j] for j in range(3)])
    s.faces('ou',[(e,2 if up else 1) for e in s.sets['Up']]); s.faces('top',[(e,1 if up else 2) for e in s.sets['Up']]); s.faces('ol',[(e,1 if low_up else 2) for e in s.sets['Low']])
    if half: s.pressure('top',p)
    else: s.force('tip',[0,0,-P])
    s.contact('c',*(('ol','ou') if main=='low' else ('ou','ol'))); at=(0,1) if half else (n1,1); at2=(0,1) if half else (n2,1)
    r=s.solve([("solve.probe",{"step":"S","nodes":[N[at],Q[at2]]}),("solve.probe",{"step":"S","nodes":sorted([*N.values(),*Q.values()])}),("solve.probe",{"step":"S","nodes":[N[0,1],Q[0,1]]})],**opt); w=[-back(R,x['displacement'])[2]/L for x in r[1]['nodes']]; w=w if N[at]<Q[at2] else w[::-1]
    I1,I2=b*t1**3/12,b*t2**3/12; ex=5*p*b*(2*Lx)**4/384/E/(I1+I2) if half else P*Lx**3/3/E/(I1+I2); q=(p*I2/(I1+I2)*b*Lx) if half else P*I2/(I1+I2); f=abs(back(R,r[0]['contacts'][0]['force'])[2])/F
    M0=p*b*(2*Lx)**2/8 if half else P*Lx; sg=[x['von_mises']*L*L/F for x in r[3]['nodes']]; sg=sg if N[0,1]<Q[0,1] else sg[::-1]; se=[M0*t/2/(I1+I2) for t in (t1,t2)]          # largest bending stress, in the middle or at the clamp
    return 'moves %.5f and %.5f, exact %.5f (%.2f %%); stress %.1f and %.1f %% of exact; %sits %d %s'%(w[0],w[1],ex,100*w[0]/ex,100*sg[0]/se[0],100*sg[1]/se[1],'' if half else 'force between %.1f %%; '%(100*f/q),r[0]['iterations'],[x[:80] for x in r[0]['warnings'] if 'linear' not in x])
def tubes(what,n1=48,n2=36,t1=2.,t2=3.,kind='quad4',main='one',R=I3,units="mm-t-s-N-MPa",L=1.,F=1.,R1=50.,b=10.,p=1.,P=20.,opt={"max_iterations":400,"line_search":True},flip=(False,False)):
    """'in': one inside the other, pressure inside, a quarter. 'side': two alike pressed together, half of each"""
    s=M(R,units,L,F); ins=what=='in'; R2=R1+t1/2+t2/2 if ins else R1; T2=t2 if ins else t1; a1=pi/2 if ins else pi; z2=0. if ins else -2*R1-t1
    def grid(r,z,n,fl,part): return s.grid(lambda u,v:[r*math.sin(u),v if not fl else b-v,z-r*math.cos(u)],lin(0,a1,n),lin(0,b,1),kind,part)[0]      # normal inwards, outwards when flipped
    N=grid(R1,0.,n1,flip[0],'One'); Q=grid(R2,z2,n2,flip[1],'Two'); s.material(nu=0.,E=E); s.section('One',t1); s.section('Two',T2); near=lambda x:abs(x)<1e-9
    s.nodes('side',lambda q:near(q[1])); s.plane('side',[0,1,0]); s.nodes('x0',lambda q:near(q[0])); s.plane('x0',[1,0,0]); o=lambda f,inner:(1 if inner else 2) if not f else (2 if inner else 1)
    s.faces('a',[(e,o(flip[0],False)) for e in s.sets['One']]); s.faces('b',[(e,o(flip[1],ins)) for e in s.sets['Two']]); s.contact('c',*(('b','a') if main=='two' else ('a','b')))
    if ins:
        s.nodes('z0',lambda q:near(q[2])); s.plane('z0',[0,0,1]); s.faces('p',[(e,o(flip[0],True)) for e in s.sets['One']]); s.pressure('p',p)
        r=s.solve([("solve.probe",{"step":"S","nodes":[N[n1//2,0],Q[n2//2,0]]}),("results.reactions",{"step":"S","sets":["z0"]}),("solve.probe",{"step":"S","nodes":sorted([*N.values(),*Q.values()])})],**opt); u=[math.hypot(*back(R,x['displacement'])[::2])/L for x in r[1]['nodes']]
        k1,k2=E*t1/R1**2,E*t2/R2**2; Rs=R1+t1/2; ex=p*R1/(k1*R1+k2*R2); q=k2*R2*ex/Rs; pr=[y['pressure']*L*L/F for x in r[3]['nodes'] for y in (x.get('contact') or [])]
        return 'grow %.6f and %.6f, by hand %.6f (%.2f, %.2f %%); pressure between %.4f..%.4f, by hand %.4f; its %d %s'%(*u,ex,100*u[0]/ex,100*u[1]/ex,min(pr),max(pr),q,r[0]['iterations'],[x[:80] for x in r[0]['warnings'] if 'linear' not in x])
    s.set('top',nodes=[N[n1,j] for j in (0,1)]); s.set('foot',nodes=[Q[0,j] for j in (0,1)]); s.plane('foot',[0,0,1]); s.force('top',[0,0,-P/2]); s.c.append(("model.spring.create",{"name":"k","type":"spring","stiffness":.001*F/L,"first":{"set":"top"},"direction":{"vector":mul(R,[0,0,1])}}))
    r=s.solve([("solve.probe",{"step":"S","nodes":[N[n1,0]]})],**opt); w=-back(R,r[1]['nodes'][0]['displacement'])[2]/L; EI=E*b*t1**3/12; ex=2*P*R1**3/EI*(pi/4-2/pi)+2*P*R1/(E*b*t1)*(pi/4); gap=0.
    return 'top down %.5f, by hand %.5f (%.2f %%); force between %.4f of %.0f; its %d %s'%(w,ex,100*w/ex,2*abs(back(R,r[0]['contacts'][0]['force'])[2])/F,P,r[0]['iterations'],[x[:80] for x in r[0]['warnings'] if 'linear' not in x])
if __name__=='__main__':
    T=rot([1,2,3],1.1); V=[dict(),dict(kind='tri3'),dict(R=T),dict(L=.001,units='m-kg-s-N-Pa'),dict(F=.001,units='mm-kg-ms-kN-GPa')]
    def tell(f,w,k):
        try: x=f(w,**k)
        except SystemExit as e: x='ERR '+str(e)[120:420].replace('\n',' ')
        print(w,{a:(b if a!='R' else 'turned') for a,b in k.items()},x,flush=True)
    for w in ('span','arm'):
        for k in V+[dict(main='up'),dict(n1=20,n2=13),dict(n1=80,n2=53),dict(up=False),dict(low_up=False,off=(.5,-.5)),dict(t1=3.,t2=1.),dict(t1=2.,t2=2.,n1=40,n2=40)]: tell(strips,w,k)
    for w in ('in','side'):
        for k in V+[dict(main='two'),dict(n1=24,n2=18),dict(n1=96,n2=72),dict(n1=192,n2=144) if w=='side' else dict(n1=48,n2=48),dict(flip=(True,False)),dict(flip=(False,True),main='two')]: tell(tubes,w,k)
