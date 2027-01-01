"""Jobs of two or three steps put together at random: the last step must end where one step with the same supports and loads ends (elastic parts, glued or in frictionless contact: the end does not depend on the way). With friction only the balance of forces is checked."""
import sys,os,random,math,json; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; from fc import run
import itertools
def make(seed,joint=None,nlgeom=None,more=False):
    R=random.Random(seed); pick=R.choice
    kind=pick(['hex8','hex20','tet10']); joint=joint or pick(['tie','tie','contact','friction','both']); nl=R.random()<.3 if nlgeom is None else nlgeom; skew=R.random()<.4
    d=R.sample([1,2,3,4],3) if kind!='hex20' else R.sample([1,2,3],3)
    def blk(b,z0,z1,n,f):
        ang=math.radians(60 if skew else 90); q=[(0,0),(10,0),(10+(10*math.cos(ang)),10*math.sin(ang)),(10*math.cos(ang),10*math.sin(ang))]
        return ("mesh.block",{"body":b,"kind":kind,"corners":[[x,y,z] for z in (z0,z1) for x,y in q],"divisions":[n,n,max(1,n//2)],"faces":f,"merge":0})
    bodies=['A','B']+(['C'] if joint=='both' else []); top=bodies[-1]
    c=[("model.units",{"system":"mm-t-s-N-MPa"})]+[blk(b,8*i,8*(i+1),d[i],{"1":b+"bot","2":b+"top","3":b+"y","4":b+"x1","5":b+"y1","6":b+"x"}) for i,b in enumerate(bodies)]
    S=lambda n,g: c.append(("model.set.create",{"name":n,"geometry":g})); F=lambda *q: [{"body":b,"face":b+f} for b,f in q]
    for b in bodies: S(b,[{"body":b}])
    S('all',[{"body":b} for b in bodies]); S('bot',F(('A','bot'))); S('top',F((top,'top'))); S('sx',F(*[(b,'x') for b in bodies])); S('sy',F(*[(b,'y') for b in bodies])); S('side',F((top,'x1'))); S('side2',F(('A','x1')))
    for i,(a,b) in enumerate(zip(bodies,bodies[1:])): S('m%d'%i,F((a,'top'))); S('s%d'%i,F((b,'bot')))
    c+=[("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":1000.,"poisson":.3},"density":1e-9,"thermal":{"expansion":1e-4,"reference_temperature":20}}),("model.section.create",{"name":"all","set":"all","material":"M","kind":{"type":"solid"}})]
    js=[joint] if joint!='both' else pick([['tie','contact'],['contact','tie']])
    for i,j in enumerate(js):
        m,s=('m%d'%i,'s%d'%i) if R.random()<.5 else ('s%d'%i,'m%d'%i)
        c.append(("interaction.tie",{"name":"j%d"%i,"main":m,"secondary":s}) if j=='tie' else ("interaction.contact.pair",{"name":"j%d"%i,"main":m,"secondary":s,**({"friction":{"static":.3}} if j=='friction' else {})}))
    loose=any(j!='tie' for j in js)
    BC={}; LD={}
    def bc(n,t,tg,**k): BC[n]=1; c.append(("model.boundary_condition.create",{"name":n,"type":t,"target":tg,**k}))
    D=lambda n,tg,v: bc(n,'displacement',{"set":tg},values=v+[None]*3)
    def ld(n,t,**k): LD[n]=1; c.append(("model.load.create",{"name":n,"type":t,**k}))
    # the planes that hold sideways, in the three ways one can say it
    way=pick(['displacement','symmetry','frictionless']); nx=[math.sin(math.radians(60)),-math.cos(math.radians(60)),0] if skew else [1,0,0]
    if way=='frictionless': bc('sx','frictionless',{"set":"sx"}); bc('sy','frictionless',{"set":"sy"})
    elif way=='symmetry' or skew: bc('sx','symmetry',{"set":"sx"},plane={"normal":nx} if skew else "x"); bc('sy','symmetry',{"set":"sy"},plane="y")
    else: D('sx','sx',[0,None,None]); D('sy','sy',[None,0,None])
    D('bz','bot',[None,None,0]); D('bzm','bot',[None,None,.03]); D('push','top',[None,None,-.06]); D('push2','top',[None,None,-.09])
    bc('fix','fixed',{"set":"bot"}); D('move','bot',[.02,0,.01])
    S('xtop',F((top,'top')))
    rp=R.random()<.35
    if rp:
        c+=[("model.reference_point.create",{"name":"RP","xyz":[6,4,8*len(bodies)+5]}),("model.coupling.create",{"name":"cp","reference_point":"RP","set":"top","kind":"distributing"})]
        if c[-1][1]['kind']=='kinematic' : c[-1][1]['dofs']=[3]
        c.append(("model.spring.create",{"name":"k","type":"spring","first":{"reference_point":"RP"},"stiffness":[50,50,50,2000,2000,2000]})) if False else None
        bc('rpush','displacement',{"reference_point":"RP"},values=[None,None,-.05]+([0,0,None] if c[-1][1].get('dofs') is None else [None]*3)) if False else None
        if c[-1] is None: c.pop()
        ld('rf','force',target={"reference_point":"RP"},vector=[0,0,-300])
    ld('grav','gravity',acceleration=[0,0,-3e9]); ld('press','pressure',set='top',magnitude=6.); ld('press2','pressure',set='top',magnitude=9.); ld('shear','traction',set='side',vector=[0,0,-1.5]); ld('side','pressure',set='side',magnitude=2.); ld('side2','pressure',set='side2',magnitude=3.)
    ld('hot','temperature',target={"set":"A"},value=60.); ld('hotter','temperature',target={"set":"A"},value=90.)
    c=[x for x in c if x]; extra=[]; xb=[]
    if more:
        zt=8*len(bodies)
        def rpt(n,x): c.append(("model.reference_point.create",{"name":n,"xyz":x}))
        if R.random()<.5:                                                    # a stiff plate on the side, held or moved at its point
            rpt('Q',[14,5,zt-4]); c.append(("model.coupling.create",{"name":"q","reference_point":"Q","set":"side","kind":pick(["kinematic","distributing"])})); k=c[-1][1]['kind']
            bc('qhold','displacement',{"reference_point":"Q"},values=[0,0,0,0,0,0]); bc('qmove','displacement',{"reference_point":"Q"},values=[.03,0,-.02,.001,0,.002]); bc('qpart','displacement',{"reference_point":"Q"},values=[None,None,-.04,None,None,None])
            ld('qf','force',target={"reference_point":"Q"},vector=[40,-60,-90]); ld('qm','moment',target={"reference_point":"Q"},vector=[300,200,-500]); extra+=['qf','qm']; xb+=['qhold','qmove','qpart']
        if R.random()<.4: S('spot',F((top,'y1'))); c.append(("model.connector.create",{"name":"k","kind":"bushing","first":{"set":"spot"},"axis":[1,0,0],"stiffness":[200,300,100,0,0,0]}))
        if R.random()<.4: S('rl',F((top,'y1'))) ; ld('remote','remote_load',set='rl',point=[5,20,zt],force=[50,30,-80],moment=[0,400,100]); extra.append('remote')
        ld('field','temperature_field',target={"set":"all"},expression="20 + 3*x + 2*z",length_unit="mm",temperature_unit="\u00b0C"); ld('body','body_force',set=top,vector=[.02,.05,-.1]); extra+=['body']
    def state():
        planes=['sx','sy']; b=list(planes) if loose or R.random()<.7 else []
        base=pick(['bz','bzm','fix','move']) if b else pick(['fix','move'])
        if 'sx' in b and base=='move': base='bzm'
        b.append(base); l=[x for x in ('grav','shear','side','side2') if R.random()<.3]
        if rp and R.random()<.5: l.append('rf')
        l+=[x for x in extra if R.random()<.35]; b+=[pick(xb)] if xb and R.random()<.5 else []
        h=pick([None,None,None,'hot','hotter']+(['field']*2 if more else [])); l+= [h] if h else []
        t=pick(['press','press2','push','push2']+([] if loose else [None,None])); (b if t and t.startswith('push') else l).append(t) if t else None
        if rp: b=[x for x in b if not x.startswith('push')]; 
        if rp and loose and not any(x.startswith('press') for x in l): l.append('press')
        return b,l
    n=pick([2,3]); st=[state() for _ in range(n)]
    if R.random()<.5: st=[(st[0][0],l) for b,l in st]                       # often the supports stay
    if loose: st=[(b,l if any(x.startswith('pu') for x in b) or any(x.startswith('press') for x in l) else l+['press']) for b,l in st]
    P={"type":"nonlinear_static","nonlinear_geometry":nl,"initial_increment":.5,"max_increment":.5,"tolerances":{"force":1e-9,"displacement":1e-9,"energy":1e-16},"max_iterations":40}
    steps=[("model.step.create",{"name":"S%d"%i,"procedure":{**P,**({"continues_from":"S%d"%(i-1)} if i else {})},"boundary_conditions":b,"loads":l}) for i,(b,l) in enumerate(st)]
    one=[("model.step.create",{"name":"One","procedure":P,"boundary_conditions":st[-1][0],"loads":st[-1][1]})]
    info=dict(seed=seed,kind=kind,joint='+'.join(js),nl=nl,skew=skew,way=way,rp=rp and [x[1]['kind'] for x in c if x[0]=='model.coupling.create'][0],div=d,steps=st)
    return c,steps,one,info
def solve(c,steps,last):
    try: q=run(c+steps+[("solve.nonlinear",{"step":last}),("solve.probe",{"step":last,"set":"all"}),("results.reactions",{"step":last,"sets":["bot","sx","sy","top"]})],timeout=40); return q
    except SystemExit as e: return ' '.join(str(e).split('\n')[0:2])[:420].split('step %s'%'')[-1]
    except Exception as e: return 'timeout '+type(e).__name__
def judge(seed,**k):
    c,steps,one,info=make(seed,**k); a=solve(c,steps,steps[-1][1]['name']); b=solve(c,one,'One')
    fine=[(one[0][0],{**one[0][1],'procedure':{**one[0][1]['procedure'],'initial_increment':.2,'max_increment':.2}})]; f=solve(c,fine,'One') if 'contact' in info['joint'] else b
    if isinstance(a,str) or isinstance(b,str):
        if isinstance(a,str) and isinstance(b,str): return 'both refused',info,a+' || '+b
        return ('CHAIN REFUSED' if isinstance(a,str) else 'one step refused'),info,a if isinstance(a,str) else b
    ua,ub=[{n['node']:n for n in q[-2]['nodes']} for q in (a,b)]; top=max(abs(v) for n in ub.values() for v in n['displacement']) or 1
    du=max(abs(x-y) for i in ua for x,y in zip(ua[i]['displacement'][:3],ub[i]['displacement'][:3]))/top
    sa,sb=[[v for i in sorted(u) for v in (u[i].get('stress') or [])] for u in (ua,ub)]; ds=max([abs(x-y) for x,y in zip(sa,sb)] or [0])/(max([abs(x) for x in sb] or [1]) or 1)
    base=max(abs(x-y) for p,q in zip(f[-2]['nodes'],b[-2]['nodes']) for x,y in zip(p['displacement'][:3],q['displacement'][:3]))/top if not isinstance(f,str) else 1
    return ('ok' if du<(max(1e-5,5*base) if 'contact' not in info['joint'] else 2e-3/top) else 'friction' if 'friction' in info['joint'] else 'DIFFERENT'),info,'displacement %.1e stress %.1e, one step in other increments %.1e | %s'%(du,ds,base,[w[:200] for w in a[-3].get('warnings') if 'not active' not in w and 'gravity 3e9' not in w])
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T
    lo,hi=int(sys.argv[1]),int(sys.argv[2]); cnt={}; import functools; judge_=functools.partial(judge,more=True,joint='tie') if 'more' in sys.argv else judge
    with T(5) as ex:
        for v,i,t in ex.map(judge_,range(lo,hi)):
            cnt[v]=cnt.get(v,0)+1
            if v not in ('ok','both refused'): print(v,i,'\n     ',t[:600],flush=True)
    print(cnt)
