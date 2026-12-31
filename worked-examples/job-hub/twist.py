"""The fit in full, turned until it slips. z runs along the axis; the hub covers 0 <= z <= L, the shaft ends with it at z = 0 and sticks out 60 mm at the other end, where the torque comes in. The hub's rim is held against turning
only. Linear hexahedra with incompatible modes. twist.py DELTA MU TURN [N]: interference on the diameter in mm, friction, turn of the shaft's end in rad, elements round the shaft"""
from axi import *
from fc import Mesh
import json,time
d,D,L,out=60.,110.,60.,60.; E,nu=210000.,.3; G=E/2/(1+nu)
def build(delta,mu,turn,n=32,h=2.,inc=.05,core=.55,nl=False):
    m=Mesh(1e-4); r=d/2; k=n//8; q=core*r*math.sqrt(.5); O=1000.                                   # the hub's nodes are put 1000 mm away while the mesh is made, so that they stay its own
    Y=grade(0.,L,h,1.5,8.); Ys=Y+[L-v for v in reversed(one(-out,0.,h,1.5,12.))][1:]; A=[2*math.pi*i/n for i in range(n+1)]
    def edge(a):                                                              # the core: a square with bulging sides
        a=(a+math.pi/4)%(2*math.pi)-math.pi/4; s=int((a+math.pi/4)//(math.pi/2)); b=a-s*math.pi/2; t=q*math.tan(math.pi/4*0+b) if 0 else q*(b/(math.pi/4)); x=q+(core*r*.88-q)*(1-(b/(math.pi/4))**2); c,z=math.cos(s*math.pi/2),math.sin(s*math.pi/2); return x*c-t*z,x*z+t*c
    P=lambda u,a,w:(edge(a)[0]+(r*math.cos(a)-edge(a)[0])*u,edge(a)[1]+(r*math.sin(a)-edge(a)[1])*u,w)
    H=m.hexes(P,[0,.4,.72,.9,1.],A,Ys,'shaft',False); nu_=4
    skin=[{"element":e,"face":4} for (i,j,z),e in H if i==nu_-1]
    side=[edge(-math.pi/4+math.pi/2*i/(2*k)) for i in range(2*k+1)]; T=[i/(2*k) for i in range(2*k+1)]     # Coons patch of the core
    def C(u,v,w):
        i,j=round(u*2*k),round(v*2*k); f=[side[j],(-side[2*k-j][0]*1,-side[2*k-j][1]*1)]
        rt=lambda p,s:(p[0]*[1,0,-1,0][s]-p[1]*[0,1,0,-1][s],p[0]*[0,1,0,-1][s]+p[1]*[1,0,-1,0][s])
        e,t_,w_,b=side[j],rt(side[2*k-i],1),rt(side[2*k-j],2),rt(side[i],3)
        c={(0,0):rt(side[2*k],2),(1,0):side[0],(1,1):side[2*k],(0,1):rt(side[2*k],1)}
        return tuple((1-u)*w_[z]+u*e[z]+(1-v)*b[z]+v*t_[z]-((1-u)*(1-v)*c[0,0][z]+u*(1-v)*c[1,0][z]+u*v*c[1,1][z]+(1-u)*v*c[0,1][z]) for z in (0,1))+(w,)
    m.hexes(C,T,T,Ys,'shaft',False)
    Rh=[r+D/2-v for v in reversed(one(r,D/2,3.,1.4))]
    HH=m.hexes(lambda u,a,w:((u*(D/2-r)+r)*math.cos(a)+O,(u*(D/2-r)+r)*math.sin(a),w),[(v-r)/(D/2-r) for v in Rh],A,Y,'hub',False); bore=[{"element":e,"face":6} for (i,j,z),e in HH if i==0]
    own=[x[0]>O/2 for x in m.xyz]; m.xyz=[(x[0]-O*o,x[1],x[2]) for x,o in zip(m.xyz,own)]; f='/tmp/hub_%d.inp'%os.getpid(); m.write(f)
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),("model.set.create",{"name":"shaft_skin","faces":skin}),("model.set.create",{"name":"bore","faces":bore})]
    ns=lambda name,t:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,(x,o) in enumerate(zip(m.xyz,own)) if t(*x,o)]})); bc=[]
    for name,s in (('shaft',0.),('hub',1e-5)):
        c.append(("model.material.create",{"name":name,"elastic":{"type":"isotropic","young":E,"poisson":nu},"thermal":{"expansion":[s,s,0.],"reference_temperature":0.}})); c.append(("model.section.create",{"name":name,"set":name,"material":name,"kind":{"type":"solid"},"formulation":{"incompatible_modes":True}}))
    for i in range(n//2):                                                     # the rim may not turn
        a=A[i]; ns('rim%d'%i,lambda x,y,z,o:o and math.hypot(x,y)>D/2-1e-3 and abs(-x*math.sin(a)+y*math.cos(a))<1e-3); c.append(("model.boundary_condition.create",{"name":"rim%d"%i,"type":"symmetry","target":{"set":"rim%d"%i},"plane":{"normal":[-math.sin(a),math.cos(a),0.]}})); bc.append("rim%d"%i)
    ns('hub_end',lambda x,y,z,o:o and z<1e-6); ns('far',lambda x,y,z,o:not o and z>L+out-1e-6)
    c.append(("model.boundary_condition.create",{"name":"hub_z","type":"displacement","target":{"set":"hub_end"},"values":[None,None,0,None,None,None]}))
    c.append(("model.reference_point.create",{"name":"end","xyz":[0,0,L+out]})); 
    c.append(("model.coupling.create",{"name":"end","reference_point":"end","set":"far","kind":"kinematic"}))
    for w,v in (("still",0.),("turned",turn)): c.append(("model.boundary_condition.create",{"name":w,"type":"displacement","target":{"reference_point":"end"},"values":[0,0,0,0,0,v]}))
    c.append(("model.load.create",{"name":"shrink","type":"temperature","target":{"set":"hub"},"value":-(delta/d)/1e-5})); c.append(("interaction.contact.pair",{"name":"fit","main":"shaft_skin","secondary":"bore","friction":{"static":mu}})); bc.append("hub_z")
    k={"nonlinear_geometry":nl}
    c+=[("model.step.create",{"name":"Fit","procedure":{"type":"nonlinear_static","initial_increment":.5,**k},"boundary_conditions":bc+["still"],"loads":["shrink"]}),
        ("model.step.create",{"name":"Turn","procedure":{"type":"nonlinear_static","continues_from":"Fit","initial_increment":inc,"max_increment":inc,"max_increments":400,**k},"boundary_conditions":bc+["turned"],"loads":["shrink"]})]
    m.own=own; m.f=f; return m,c
if __name__=='__main__':
    delta,mu,turn=map(float,sys.argv[1:4]); n=int(sys.argv[4]) if len(sys.argv)>4 else 32; N=20; m,c=build(delta,mu,turn,n); t=time.time()
    rows=[[i+1 for i,(x,o) in enumerate(zip(m.xyz,m.own)) if not o and abs(x[2]-z)<1e-6 and abs(x[1])<1e-6 and x[0]>d/2-1e-6][0] for z in sorted({round(x[2],6) for x,o in zip(m.xyz,m.own) if o})]
    bore=[[i+1 for i,(x,o) in enumerate(zip(m.xyz,m.own)) if o and abs(x[2]-m.xyz[a-1][2])<1e-6 and abs(x[1])<1e-6 and abs(x[0]-d/2)<1e-6][0] for a in rows]
    r=run(c+[("solve.nonlinear",{"step":"Fit"}),("solve.nonlinear",{"step":"Turn"})]+[q for k in range(N+1) for q in (("results.reactions",{"step":"Turn","sets":["hub_end"],"frame":k}),("solve.probe",{"step":"Turn","nodes":rows+bore,"frame":k}))]); os.remove(m.f)
    q=2*N+2; a,b=r[-q-2],r[-q-1]; F,F2=a['contacts'][0]['normal_force'],b['contacts'][0]['normal_force']; A=math.pi*d*L; p=lame(d,D,delta,E)[0]; Ts=mu*p*A*d/2/1e6; GJ=G*math.pi*d**4/32/1e6
    print('%d nodes, %.0f s. Mean pressure %.2f MPa after the fit, %.2f once it turns, by Lame %.2f. Slips by hand at %.3f kN m'%(len(m.xyz),time.time()-t,F/A,F2/A,p,Ts)); [print('says:',w) for w in a['warnings']+b['warnings']]
    print(' turn of the end, mrad | torque kN m | turn by hand | hub slips over, mm | by hand | slip at the hub end, um')
    for k in range(N+1):
        T=r[-q+2*k]['reference_points'][0]['moment'][2]/1e6; u={x['node']:x['displacement'][1] for x in r[-q+2*k+1]['nodes']}; s=[(m.xyz[i-1][2],(u[i]-u[j])*1000) for i,j in zip(rows,bore)]
        z=[y for y,v in s if v>.02]; e=T*L/Ts; print(' %.3f | %.3f | %s | %.0f | %s | %.2f'%(turn*r[-q+2*k]['load_factor']*1000,T,'%.3f'%((T*out/GJ+T*min(e,L)/2/GJ)*1000) if T<.999*Ts else 'slips',L-min(z) if z else 0,'%.0f'%min(e,L),s[-1][1]))
