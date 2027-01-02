"""The nozzle alone in hex20 solids (the vessel example's net, scaled), under pressure: the crotch corner and both sides, for the same wall."""
import sys,os,math; WE=os.path.dirname(os.path.abspath(__file__))+'/..'; sys.path[:0]=[WE+'/vessel',WE]; import sol as s
K=5/1012.; s.ri,s.ro,s.Ri,s.Ro=[x*K for x in (149.45,161.95,1000.,1012.)]
s.R,s.r=1006*K,155.7*K
def go(n,n1,nt,P=1.6):
    m,(A,B,C,Ed),(NN,nt,NU),J,nrm,yj=s.smesh(n,n1,nt); f='/tmp/noz_%d.inp'%os.getpid(); m.xyz=[tuple(x/K for x in p) for p in m.xyz]; m.write(f); e=1e-3
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath(f)}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":207e3,"poisson":.3}})]+[("model.section.create",{"name":k,"set":k,"material":"St","kind":{"type":"solid"}}) for k in ('cyl','jun','noz')]
    fs=lambda l:[{"element":q,"face":k} for q,k in l]; inn=[(q,1) for (i,j,k),q in A+Ed+B if k==0]+[(q,6) for (i,j,k),q in B+C if i==0]
    for nme,l in (('inn',inn),('ce',[(q,4) for (i,j,k),q in Ed if i==9]),('ne',[(q,2) for (i,j,k),q in C if k==NU-1])): c.append(("model.set.create",{"name":nme,"faces":fs(l)}))
    S=lambda nme,g:c.append(("model.set.create",{"name":nme,"nodes":[i+1 for i,p in enumerate(m.xyz) if g(p)]})); X1=max(p[0] for p in m.xyz)
    S('sx',lambda p:abs(p[0])<e); S('sz',lambda p:abs(p[2])<e); S('y0',lambda p:abs(p[0]-X1)<e and p[1]<-990 and abs(p[2])<e); S('hot',lambda p:0<=p[0]<260 and p[1]>930 and abs(p[2])<70)
    for nme,w in (('sx',[0,None,None]),('sz',[None,None,0]),('y0',[None,0,None])): c.append(("model.boundary_condition.create",{"name":nme,"type":"displacement","target":{"set":nme},"values":w+[None]*3}))
    c+=[("model.load.create",{"name":"p","type":"pressure","set":"inn","magnitude":P}),("model.load.create",{"name":"cc","type":"force","target":{"set":"ce"},"vector":[P*math.pi*1000.**2/2,0,0]}),("model.load.create",{"name":"cn","type":"force","target":{"set":"ne"},"vector":[0,P*math.pi*149.45**2/4,0]}),
        ("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["sx","sz","y0"],"loads":["p","cc","cn"]}),("solve.static",{"step":"S","max_factor_entries":1500000000}),("solve.probe",{"step":"S","set":"hot"})]
    r=s.run(c,timeout=1500,threads=6); os.remove(f); q=r[-1]['nodes']; ref=P*1006/12; vm=lambda n:n['von_mises']; X=lambda n:m.xyz[n['node']-1]; m1=max(q,key=vm); cr=min(q,key=lambda n:math.dist(X(n),(149.45,1000.,0))); hoop=max(q,key=lambda n:n['stress'][2])
    print('%d round a quarter, %d through: %d nodes; crotch corner inside: round %.0f (%.2f), von Mises %.0f; largest von Mises %.0f (%.2f) at %s; largest round %.0f (%.2f) at %s'%(n,nt,len(m.xyz),cr['stress'][2],cr['stress'][2]/ref,vm(cr),vm(m1),vm(m1)/ref,[round(z) for z in X(m1)],hoop['stress'][2],hoop['stress'][2]/ref,[round(z) for z in X(hoop)]),r[-2]['warnings'],[round(z) for z in r[-2]['reaction_total']],flush=True)
if __name__=='__main__': go(*[int(x) for x in sys.argv[1:4]])
