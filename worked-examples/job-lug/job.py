"""The client's lug: `linear`, `contact` (elastic, against Hertz), `yield_` (up to several times the load). Each prints its table."""
from model import *
from hand import *
import time
S355=[(0.,FY),(.012,FY*1.012),(.05,470.),(.15,540.)]                 # yield plateau, then up to the strength 470 (true stress 540 at 0.15); ours, for S355
BACK=150.; SHK=D/2
def lug(n=60,nz=1,d0=D0,plastic=False,pin=True,mu=0.,half=HALF,back=BACK):
    j=Joint(); t=T/2; bite=.5*((d0-D)/2)*(math.pi/n)**2*2; a=(d0-D)/2+bite; j.plate('lug',1,0.,t,d0,half,half,back,round_=True,n=(max(8,n//4),n),nz=nz); hole=j.hole['lug']
    if pin: j.pin(D,None,a,[t*i/nz for i in range(nz+1)],n=(max(6,n//6),n))
    j.finish(); j.nodes('y0',lambda x,y,z:abs(y)<1e-5); j.nodes('z0',lambda x,y,z:abs(z)<1e-5); j.nodes('weld',lambda x,y,z:x<-back+1e-4,'lug'); j.faces('hole',hole); j.steel('S355',E,S355 if plastic else None); j.section('lug','S355')
    if pin: j.steel('Pin',E); j.section('pin','Pin'); j.nodes('core',lambda x,y,z:max(abs(x-a),abs(y))<D/4+1e-4,'pin'); j.faces('skin',[f for f,i,q,k in j.skin]); j.contact('c','hole','skin',mu)
    j.bc=[j.hold('y0',(None,0,None)),j.hold('z0',(None,None,0)),j.hold('weld',(0,None,None))]; j.d0=d0; return j
def read(j,q,p,step=True):
    """the ring stress on the hole's edge beside the pin (90 degrees), at the end (0) and the largest anywhere on the edge"""
    pts=[]
    for x in p['nodes']:
        X=j.m.xyz[x['node']-1]; a=math.atan2(X[1],X[0]); s=x['stress']; c,g=math.cos(a),math.sin(a); pts.append((math.degrees(a),s[0]*g*g+s[1]*c*c-2*s[3]*g*c,s[0]*c*c+s[1]*g*g+2*s[3]*g*c))
    side=min(pts,key=lambda r:abs(r[0]-90))[1]; top=max(pts,key=lambda r:r[1]); end=min(pts,key=lambda r:r[0]); return side,top[1],top[0],-min(r[2] for r in pts)
def edge(j): return [i+1 for i,x in enumerate(j.m.xyz) if j.owner[i]=='lug' and abs(math.hypot(x[0],x[1])-j.d0/2)<1e-4 and x[2]<1e-4]
def linear():
    """no pin: the load spread over the half of the hole as a cosine, one linear step"""
    for n in (40,80):
        j=lug(n,pin=False); L=[]; p0=2*SER*1e3/math.pi/(D0/2)/T                         # pressure p0 cos(angle); FieldCraft's own Bearing load refuses half a hole
        for i,f in enumerate(j.hole['lug']):
            a=(i%n+.5)*math.pi/n
            if a<math.pi/2: q='q%d'%i; j.faces(q,[f]); j.c.append(("model.load.create",{"name":q,"type":"pressure","set":q,"magnitude":p0*math.cos(a)})); L.append(q)
        j.c.append(("model.step.create",{"name":"L","procedure":{"type":"static"},"boundary_conditions":j.bc,"loads":L})); r=j.solve([("solve.static",{"step":"L"}),("solve.probe",{"step":"L","nodes":edge(j)}),("results.reactions",{"step":"L","sets":["weld"]})])
        if isinstance(r,str): print(r); return
        s=read(j,r[0],r[1]); net=SER*1e3/(2*(HALF-D0/2)*T); print('linear step, %d round: reaction %.1f kN of a quarter %.1f; beside the hole %.0f MPa = %.2f times the mean stress; largest %.0f at %.0f degrees'%(n,-r[2]['sets'][0]['force'][0]/1e3,SER/4,s[0],s[0]/net,s[1],s[2]),r[0]['warnings'],flush=True)
def push(j,F,geo=True,mi=30):
    """the pin's middle takes the forces F (kN, whole lug) one after the other"""
    last=None; N=[]
    for i,f in enumerate(F): j.c.append(("model.load.create",{"name":'F%d'%i,"type":"force","target":{"set":"core"},"vector":[f*250,0,0]})); j.step('S%d'%i,j.bc,['F%d'%i],after=last,nonlinear_geometry=geo,max_iterations=mi,max_increments=400,initial_increment=.1 if i==0 else .5); last='S%d'%i; N.append(last)
    return N
def run_(label,F,n=60,geo=False,mi=30,**k):
    j=lug(n,**k); N=push(j,F,geo,mi); e=edge(j); core=[i for i in range(len(j.m.xyz)) if j.owner[i]=='pin' and abs(j.m.xyz[i][1])<1e-5 and abs(j.m.xyz[i][2])<1e-5][:1]; t=time.time()
    r=j.solve([("solve.nonlinear",{"step":q}) for q in N]+[("solve.probe",{"step":q,"nodes":e+[core[0]+1]}) for q in N])
    if isinstance(r,str): print(label,'stops:',r); return
    net=2*(HALF-j.d0/2)*T
    for f,q,p in zip(F,r,r[len(F):]):
        mv=p['nodes'][-1] if p['nodes'][-1]['node']==core[0]+1 else [x for x in p['nodes'] if x['node']==core[0]+1][0]; p={'nodes':[x for x in p['nodes'] if x['node']!=core[0]+1]}; s=read(j,q,p); c=q['contacts'][0]
        print('%s, %.0f kN: contact %.1f kN, pressure %.0f MPa; beside the hole %.0f MPa = %.2f times the mean; largest %.0f at %.0f degrees; plastic %.4f; pin moves %.3f mm'%(label,f,4*c['normal_force']/1e3,c['max_pressure']['value'],s[0],s[0]*net/f/1e3,s[1],s[2],(q.get('max_plastic_strain') or {'value':0})['value'],mv['displacement'][0]),[w[:70] for w in q['warnings'] if 'overclosure' not in w][:2],flush=True)
    print('  %d nodes, %.0f s'%(len(j.m.xyz),time.time()-t))
def contact():
    for d0 in (40.,37.): 
        for n in (60,120): run_('hole %.0f, elastic, %d round'%(d0,n),(SER,),n,d0=d0)
        print('  Hertz: %.0f MPa'%hertz(SER,d0)[0])
def yield_(n=60,F=(SER,ED,300.,400.,500.,600.)):
    for d0 in (40.,37.): run_('hole %.0f, yielding'%d0,F,n,plastic=True,d0=d0)
    run_('hole 40, yielding, large displacements',F,n,geo=True,plastic=True)
if __name__=='__main__':
    for a in sys.argv[1:] or ['linear','contact','yield_']: globals()[a]()
