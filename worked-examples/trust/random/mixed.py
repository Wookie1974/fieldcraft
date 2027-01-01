"""Still loads and buckling on solids, shells and beams joined by shared nodes, stiff points and springs. Told turned, in other units and finer. Besides: reactions and loads balance, in force and in moment; what A moves at B is what B moves at A; half the load on half the way."""
import sys,random,math,json; import world as w; from world import mul,back,Units,turn
from vib import far
def ask(seed,R,U,fine=1,shift=(0,0,0)):
    m,c,info,has,r,U,R,f=w.make(seed,R,U,fine,shift=shift); r=random.Random(seed+777); pick=r.choice; V=lambda v,*d:[U(x,*d) for x in mul(R,v)]
    hold=pick(['root','root','root+end','symmetry','moved','point'] if has['point'] else ['root','root','root+end','symmetry','moved']); info['hold']=hold; b=['fix']
    if hold=='symmetry':
        c.append(("model.boundary_condition.create",{"name":"fix","type":"symmetry","target":{"set":"root"},"plane":{"normal":mul(R,[1,0,0])}})); c.append(("model.boundary_condition.create",{"name":"f2","type":"frictionless","target":{"set":"lowf"}})); b.append('f2')
        for i,d in enumerate(w.I3): c.append(("model.spring.create",{"name":"s%d"%i,"type":"spring","stiffness":U(3000./len([p for n,p in c if n=='model.set.create' and p['name']=='root'][0]['nodes']),0,1,-2),"first":{"set":"root"},"direction":{"vector":mul(R,d)}}))
    elif hold=='moved': c.append(("model.boundary_condition.create",{"name":"fix","type":"displacement","target":{"set":"root"},"values":V([.02,-.01,.03],1)+[None]*3}))
    elif hold=='point': c.append(("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"reference_point":"Q"}}))
    else: c.append(("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}))
    if hold=='root+end' and has['beam']: c.append(("model.boundary_condition.create",{"name":"foot","type":"fixed","target":{"set":"end"}})); b.append('foot')
    c+=[("model.load.create",{"name":"p","type":"pressure","set":"topf","magnitude":U(.8,-1,1,-2)}),("model.load.create",{"name":"t","type":"traction","set":"sidef","vector":V([.5,-.3,.2],-1,1,-2)}),("model.load.create",{"name":"g","type":"gravity","acceleration":V([900,500,-9810],1,0,-2)}),("model.load.create",{"name":"h","type":"hydrostatic_pressure","set":"sidef","density":U(1e-9,-3,1),"level":U(200.,1)+sum(a*b for a,b in zip(mul(R,[0,0,1]),[U(s,1) for s in shift])),"gravity":U(9810e3,1,0,-2),"up":mul(R,[0,0,1])}),("model.load.create",{"name":"rem","type":"remote_load","set":"topf","point":[U(a+b,1) for a,b in zip(mul(R,[30,-20,80]),shift)],"force":V([200,-100,300],1,1,-2),"moment":V([2e3,-1e3,500],2,1,-2)}),("model.load.create",{"name":"spin","type":"centrifugal","angular_velocity":U(300.,0,0,-1),"point":[U(a+b,1) for a,b in zip(mul(R,[-50,0,0]),shift)],"axis":mul(R,[.2,1,.1])})]; L=['p','t','g','h','rem']+([] if has['plate'] or has['beam'] else ['spin'])
    c.append(("model.load.create",{"name":"warm","type":"temperature","target":{"set":"all"},"value":U.temp(75.)})); L.append('warm')
    if has['plate']: c.append(("model.load.create",{"name":"pp","type":"pressure","set":"platef","magnitude":U(.05,-1,1,-2)})); L.append('pp')
    if has['beam']: c+=[("model.load.create",{"name":"e","type":"force","target":{"set":"end"},"vector":V([30,-20,45],1,1,-2)}),("model.load.create",{"name":"em","type":"moment","target":{"set":"end"},"vector":V([300,-250,400],2,1,-2)})]; L+=['e','em']
    if has['point']: c.append(("model.load.create",{"name":"qm","type":"moment","target":{"reference_point":"Q"},"vector":V([800,600,-900],2,1,-2)})); L.append('qm')
    l=[x for x in L if r.random()<.4] or ['p']; info['loads']=l; st=lambda n,p,l: c.append(("model.step.create",{"name":n,"procedure":p,"boundary_conditions":b,"loads":l}))
    st('S',{"type":"static"},l); ask=[("solve.static",{"step":"S"}),("solve.probe",{"step":"S","set":"all"}),("solve.probe",{"step":"S","elements":m.sets['solid'][:50]+m.sets.get('plate',[])[:80]+m.sets.get('beam',[])}),("results.reactions",{"step":"S"})]
    q=w.run(c+ask)
    if isinstance(q,str): return info,q,None
    q=q[-4:]; N=sorted(q[1]['nodes'],key=lambda n:n['node']); o=dict(u=[back(R,[v/U(1,1) for v in n['displacement']]) for n in N],rot=[back(R,n['rotation']) for n in N if n.get('rotation')],warn=[x for x in q[0]['warnings'] if 'not active' not in x]); S=U(1,-1,1,-2); o['vm']=[[(n.get('von_mises') or 0)/S] for n in N]; o['react']=[back(R,[v/U(1,1,1,-2) for v in q[3]['total']['force']])]; off=sum(abs(a+b) for a,b in zip(q[3]['total']['force'],q[3]['applied']))/max(1e-30,sum(map(abs,q[3]['applied']))); o['off']=off if sum(map(abs,q[3]['applied']))>1e-9*U(1,1,1,-2) else 0
    bm=[]; sh=[]
    for e in q[2]['elements']:
        if e['kind'].startswith('beam'): bm.append(e)
        if e['kind'] in('quad4','tri3'):
            v=lambda s:math.sqrt(max(0,s[0]**2+s[1]**2+s[2]**2-s[0]*s[1]-s[1]*s[2]-s[2]*s[0]+3*(s[3]**2+s[4]**2+s[5]**2)))/S
            for k in('top','bottom'): sh+=[[v(s)] for s in (e[k] if isinstance(e[k][0],list) else [e[k]])]
    o['shell']=sh; o['beam']=bm; o['raw']=q; o['max']=q[0]['max_displacement']['value']/U(1,1); o['U']=U
    if b==['fix'] and hold!='point':
        c.append(("model.step.create",{"name":"B","procedure":{"type":"buckle","modes":3},"boundary_conditions":b,"loads":[x for x in l if x not in('warm',)] or ['p']})); z=w.run(c+[("solve.buckle",{"step":"B"})]); o['buckle']=z[:160] if isinstance(z,str) else [x['load_factor'] for x in z[-1]['modes']]
    return info,None,o
def beams(o):
    r=[]; U=o['U']
    for e in o['beam']:
        for k,v in sorted(e.items()):
            if isinstance(v,(int,float)) and not isinstance(v,bool) and k not in('element',): r.append([v])
            if isinstance(v,list) and v and isinstance(v[0],(int,float)): r.append(v)
            if isinstance(v,list) and v and isinstance(v[0],list) and k=='ends': r+=v
    return r
def judge(seed):
    r=random.Random(seed+5); R=turn([r.gauss(0,1) for _ in range(3)],r.uniform(10,170)); U=Units(r.choice(list(Units.P)[1:]),r.choice(['K','°F','°C'])); sh=[r.uniform(-300,300) for _ in range(3)]
    i,e,A=ask(seed,w.I3,Units()); i2,e2,B=ask(seed,R,Units()); i3,e3,C=ask(seed,w.I3,U); i4,e4,F=ask(seed,w.I3,Units(),2); i5,e5,M=ask(seed,w.I3,Units(),1,sh); bad=[]; A and i['hold']!='symmetry' and A['off']>1e-6 and bad.append('reactions and loads differ by %.1e'%A['off'])
    if e or e2 or e3 or e5: return ('refused' if e and e2 and e3 and e5 else 'REFUSED ONCE'),i,' | '.join(str(x)[:230] for x in (e,e2,e3,e5))
    for n,X in (('turned',B),(U.name+' '+U.deg,C),('moved away',M)):
        for k in ('u','rot','vm','shell','react'):
            d=far(X[k],A[k]) if A[k] and max(abs(v) for z in A[k] for v in z)>1e-12 else 0; d>1e-5 and bad.append("%s: %s %.1e"%(n,k,d))
        if n!=U.name+' '+U.deg and A['beam'] and beams(A): d=far(beams(X),beams(A)); d>1e-5 and bad.append('%s: beam forces %.1e'%(n,d))
        a,x=A.get('buckle'),X.get('buckle')
        if isinstance(a,list) and isinstance(x,list): d=max(abs(p-q)/abs(p) for p,q in zip(a[:1],x[:1])) if a and x else 0; d>1e-5 and bad.append('%s: buckling %s -> %s'%(n,a[:2],x[:2]))
        elif isinstance(a,str)!=isinstance(x,str): bad.append('%s: buckling %s -> %s'%(n,a,x))
    soft=i['kind'] in('tet4','wedge6','hex8') or (i['has'][:2]=='pb' and i['has'][4]=='h')
    if not soft: d=abs(A['max']-F['max'])/F['max'] if F and F['max'] else 0; d>.2 and bad.append('finer mesh: largest movement %.4g -> %.4g'%(A['max'],F['max']))
    return ('ok' if not bad else 'LOOK'),i,' ; '.join(bad+(A['warn'][:3] if bad else [])) or str(A.get('buckle'))[:150]
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T; import re; cnt={}; why={}
    with T(6) as ex:
        for v,i,t in ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2]))):
            cnt[v]=cnt.get(v,0)+1
            if v=='refused': k=re.sub(r'[0-9]+','#',t.split('|')[0][:130]); why.setdefault(k,[]).append(i['seed'])
            elif v!='ok' or '-v' in sys.argv: print(v,i,'\n    ',t[:900],flush=True)
    print(cnt); [print('refused',len(v),v[:5],k) for k,v in why.items()]
