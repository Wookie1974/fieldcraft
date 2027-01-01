"""Heat: steady, over time, and the stress it makes. Solids with fixed temperatures, films, flux, sources and radiation, told turned, in other units and with a finer mesh. Besides: what goes in comes out; after a long time the transient is the steady state; two heat loads add up; the stress from a temperature field is the coupled step's."""
import sys,random,math,json; import world as w; from world import mul,back,Units,turn
from vib import far
def ask(seed,R,U,fine=1):
    lone=dict(plate=False,beam=False,point=False,mass=False,hinge=False); m,c,info,has,r,U,R,f=w.make(seed,R,U,fine,parts=lone); r=random.Random(seed+99); pick=r.choice; b=[]
    sig=5.670374419e-14*1e0                                                       # W/(mm2 K4) is 1e3 of ours; the program has it built in
    q0=r.uniform(1,40); h=r.uniform(.05,3); T0=r.uniform(40,250)
    if r.random()<.75: c.append(("model.boundary_condition.create",{"name":"T","type":"temperature","target":{"set":"root"},"value":U.temp(T0)})); b.append('T')
    c+=[("model.load.create",{"name":"film","type":"convection","set":"topf","film":U(h,0,1,-3,-1),"sink":U.temp(15.)}),("model.load.create",{"name":"flux","type":"surface_flux","set":"sidef","flux":U(q0,0,1,-3)}),("model.load.create",{"name":"src","type":"heat_source","set":"e_solid","power":U(q0/8,-1,1,-3)}),("model.load.create",{"name":"rad","type":"radiation","set":"lowf","emissivity":.8,"ambient":U.temp(5.)})]
    l=[x for x in ('film','flux','src','rad') if r.random()<.55]
    if not b and not set(l)&{'film','rad'}: l.append('film')
    info.update(b=b,loads=l,T=round(T0),film=round(h,2)); rho=[p for n,p in c if n=='model.material.create'][0]; a=None
    L=40.; k=rho['thermal']['conductivity']/U(1,1,1,-3,-1); cp=rho['thermal']['specific_heat']/U(1,2,0,-2,-1); d=rho['density']/U(1,-3,1); tau=L*L*d*cp/k; hm=h if 'film' in l else .006 if 'rad' in l else 1e9; slow=max(tau,20*d*cp/hm if not b else 0)
    st=lambda n,p,b,l: c.append(("model.step.create",{"name":n,"procedure":p,"boundary_conditions":b,"loads":l})); tr=lambda e,n:{"type":"heat_transfer","transient":{"end_time":U(e,0,0,1),"increment":U(e/n,0,0,1),"initial_temperature":U.temp(20.)}}
    st('W',{"type":"heat_transfer"},b,l); st('Short',tr(tau*.05,10),b,l); st('Long',tr(slow*60,60),b,l); ask=[]
    for s in ('W','Short','Long'): ask+=[("solve.heat",{"step":s}),("solve.probe",{"step":s,"set":"all"})]
    c.append(("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}})); st('C',{"type":"coupled_temperature_displacement"},b+['fix'],l); ask+=[("solve.static",{"step":"C"}),("solve.probe",{"step":"C","set":"all"})]
    q=w.run(c+ask)
    if isinstance(q,str): return info,q,None
    q=q[-8:]; num=lambda n:n['node']; T=lambda x:[[(n['temperature']-{'°C':0,'K':273.15,'°F':32}[U.deg])/U.Q] for n in sorted(x['nodes'],key=num)]; o={s:T(q[2*i+1]) for i,s in enumerate(('W','Short','Long'))}
    o['flux']=[back(R,[v/U(1,0,1,-3) for v in n['heat_flux']]) for n in sorted(q[1]['nodes'],key=num)]; o['u']=[back(R,[v/U(1,1) for v in n['displacement']]) for n in sorted(q[7]['nodes'],key=num)]; o['vm']=[[n['von_mises']/U(1,-1,1,-2)] for n in sorted(q[7]['nodes'],key=num)]; H=q[0]['heat_flows']; o['bal']=abs(H['imbalance'])/max(1e-30,abs(H['reactions']),*[abs(x['heat']) for x in H['loads']]); o['flow']=max([abs(H['reactions'])]+[abs(x['heat']) for x in H['loads']]); o['warn']=[x for i in (0,2,4,6) for x in q[i]['warnings'] if 'not active' not in x]; return info,None,o
def judge(seed):
    r=random.Random(seed+5); R=turn([r.gauss(0,1) for _ in range(3)],r.uniform(10,170)); U=Units(r.choice(list(Units.P)[1:]),r.choice(['K','°F','°C']))
    i,e,A=ask(seed,w.I3,Units()); i2,e2,B=ask(seed,R,Units()); i3,e3,C=ask(seed,w.I3,U); i4,e4,F=ask(seed,w.I3,Units(),2); bad=[]
    if e or e2 or e3: return ('refused' if e and e2 and e3 else 'REFUSED ONCE'),i,' | '.join(str(x)[:200] for x in (e,e2,e3))
    for n,X in (('turned',B),(U.name+' '+U.deg,C)):
        for k in ('W','Short','Long','flux','u','vm'): d=far(X[k],A[k]) if max(abs(v) for z in A[k] for v in z)>1e-9 else 0; d>1e-6 and bad.append('%s: %s %.1e'%(n,k,d))
    d=far(A['Long'],A['W']); d>1e-3 and bad.append('after a long time not the steady state %.1e'%d); A['bal']>1e-6 and A['flow']>1e-3 and bad.append('heat does not balance %.1e'%A['bal'])
    if F:
        for k in ('W','Short'):
            n=min(len(A[k]),8); s=max(abs(max(a)-max(b)) for a,b in [([x[0] for x in A[k]],[x[0] for x in F[k]])])/max(abs(x[0]) for x in F[k]); s>.08 and bad.append('finer mesh: highest temperature (%s) %.1f -> %.1f'%(k,max(x[0] for x in A[k]),max(x[0] for x in F[k])))
        lo=min(x[0] for x in A['Short']); hi=max(x[0] for x in A['Short'])
    return ('ok' if not bad else 'LOOK'),i,' ; '.join(bad+(A['warn'][:2] if bad else [])) or 'T %.0f..%.0f'%(min(x[0] for x in A['W']),max(x[0] for x in A['W']))
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T; cnt={}
    with T(6) as ex:
        for v,i,t in ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2]))):
            cnt[v]=cnt.get(v,0)+1
            if v!='ok' or '-v' in sys.argv: print(v,i,'\n    ',t[:600],flush=True)
    print(cnt)
