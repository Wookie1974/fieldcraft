"""The same joint as a round body (quad8, axisymmetric): no holes, the bolts pull evenly on a ring as wide as their heads. A second model between the hand calculation and the solids; and a thin pipe on a thick flange, where the hand calculation should be exact."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..'); from fc import run
import hand,part
def go(tp=8.,T=22.,F0=30e3,p=4.,Eg=500.,n=1,hole=True,LP=120.,slide=False):
    for m in (hand,part): m.RI=m.RP-tp; m.T=T
    RI,RP,RO,RK,GI,GO,TG=part.RI,part.RP,part.RO,part.RK,part.GI,part.GO,part.TG; E,NU=hand.E,hand.NU; z0=TG/2; w=part.DN/2; F=F0*8      # kN round the whole joint
    R=[RI,RP,GI+0.,RK-w,GO,RK+w,RO]; R=sorted(set(R)); Z=[z0,z0+T]; c=[("model.units",{"system":"mm-t-s-N-MPa"})]; h=lambda l,s: max(1,round(l/s*n))
    def blk(body,r0,r1,a,b,nr,nz,names={}): c.append(("mesh.block",{"body":body,"kind":"quad4" if slide else "quad8","corners":[[r0,a,0],[r1,a,0],[r1,b,0],[r0,b,0]],"divisions":[nr,nz],"edges":[{"corners":list(k),"name":v} for k,v in names.items()],**({"merge":0} if slide and body=='Gasket' else {})}))
    for i,(a,b) in enumerate(zip(R,R[1:])):
        e={}
        if b<=GI+1e-9: e[(1,2)]='inner%d'%i
        elif b<=GO+1e-9: e[(1,2)]='seat%d'%i
        if a>=RK-w-1e-9 and b<=RK+w+1e-9: e[(3,4)]='head%d'%i
        if i==0: e[(4,1)]='bore0'
        blk('Steel',a,b,z0,z0+T,h(b-a,2.),h(T,2.),e)
    blk('Steel',RI,RP,z0+T,z0+T+LP,h(tp,2.),h(LP,2.),{(4,1):'bore1',(3,4):'end'})
    G=[r for r in R if GI-1e-9<=r<=GO+1e-9]
    for i,(a,b) in enumerate(zip(G,G[1:])): blk('Gasket',a,b,0.,z0,h(b-a,2.),max(1,n),{(1,2):'g%d'%i,(3,4):'t%d'%i,**({(4,1):'gin'} if i==0 else {})})
    names=lambda p: [q['name'] for x in c if x[0]=='mesh.block' for q in x[1]['edges'] if q['name'].rstrip('0123456789')==p]
    S=lambda n,body,p: c.append(("model.set.create",{"name":n,"geometry":[{"body":body,"edge":k} for k in names(p)]}))
    for b in ('Steel','Gasket'): c.append(("model.set.create",{"name":b,"geometry":[{"body":b}]}))
    for q in (('inner','Steel','inner'),('head','Steel','head'),('bore','Steel','bore'),('end','Steel','end'),('g','Gasket','g'),('gin','Gasket','gin')): S(*q)
    for m,y,v in (('Steel',E,NU),('Fibre',Eg,0.)): c.append(("model.material.create",{"name":m,"elastic":{"type":"isotropic","young":y,"poisson":v}}))
    for s,m in (('Steel','Steel'),('Gasket','Fibre')): c.append(("model.section.create",{"name":s,"set":s,"material":m,"kind":{"type":"axisymmetric"},**({"formulation":{"incompatible_modes":True}} if slide else {})}))
    c.append(("model.boundary_condition.create",{"name":"g","type":"displacement","target":{"set":"g"},"values":[None,0]+[None]*4}))
    if slide: S('seat','Steel','seat'); S('t','Gasket','t'); c.append(("model.set.create",{"name":"gs","geometry":[{"body":"Gasket"}]})); c.append(("mesh.node.merge",{"set":"gs"})); c.append(("interaction.contact.pair",{"name":"seat","main":"seat","secondary":"t"}))
    PROC,SOLVE=({"type":"nonlinear_static","nonlinear_geometry":False,"max_iterations":40},"solve.nonlinear") if slide else ({"type":"static"},"solve.static"); res=[]
    for q,(nm,P) in enumerate((('Tight',0.),('Press',p))):
        t=hand.solve(F0,p,Eg,hole=hole)[q]; FB=t['bolt']*8                                   # bolt force of this state, from the hand calculation
        L=[("head",-FB/(math.pi*((RK+w)**2-(RK-w)**2)))]
        c.append(("model.load.create",{"name":"bolts%d"%q,"type":"pressure","set":"head","magnitude":-L[0][1]}))
        ls=["bolts%d"%q]
        if P:
            for s in ('bore','inner','gin'): c.append(("model.load.create",{"name":"p"+s,"type":"pressure","set":s,"magnitude":P})); ls.append("p"+s)
            c.append(("model.load.create",{"name":"thrust","type":"traction","set":"end","vector":[0,P*RI**2/(RP**2-RI**2),0]})); ls.append('thrust')
        z=z0+T; line=lambda f,r0,a,r1,b,m: ("results.path",{"step":nm,"field":f,"points":[[r0,a,0],[r1,b,0]],"samples":m})
        zs=(2,4,8,12,16,24); pts=[[r,z+d,0] for r in (RP,RI) for d in zs]+[[GI,z0/2,0],[GO,z0/2,0],[GI,z0+T/2,0],[RO,z0+T/2,0]]
        c+= [("model.step.create",{"name":nm,"procedure":PROC,"boundary_conditions":["g"],"loads":ls}),(SOLVE,{"step":nm}),("solve.probe",{"step":nm,"at":pts})]; res.append((nm,len(c)-1,t,zs))
    r=run(c)
    for nm,i,t,zs in res:
        q=r[i]['nodes']; s=[x['stress'][1] for x in q]; k=len(zs); b=[(s[j]-s[j+k])/2 for j in range(k)]; zz=[x['xyz'][1]-z0-T for x in q[:k]]
        print('   %s: gasket %.1f to %.1f (by hand %.1f to %.1f), turn %.5f (%.5f), bending in the pipe %s, by hand %s'%(nm,-s[2*k],-s[2*k+1],t['gasket_in'],t['gasket_out'],(q[-2]['displacement'][1]-q[-1]['displacement'][1])/(RO-GI),t['turn'],[round(v) for v in b],[round(t['bend'](v)) for v in zz]),flush=True)
if __name__=='__main__':
    print('this flange, without holes'); go(hole=False); go(hole=False,n=2)
    print('the same, gasket free to slide and lift off'); go(hole=False,slide=True,n=3); print('with a gasket of 3000 MPa from the start: glued, then free'); go(hole=False,Eg=3000.); go(hole=False,Eg=3000.,slide=True,n=3)
    print('pipe 2 mm, flange 44 mm'); go(2.,44.,hole=False,n=1); go(2.,44.,hole=False,n=2)
    print('pipe 1 mm, flange 44 mm'); go(1.,44.,hole=False,n=3)
