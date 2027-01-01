"""Jobs whose end depends on the way: yielding, friction, large movements. The same way is walked twice: in two or three steps, and in one step where each load has its own path (`load_paths`), with the same increments. Both must end alike."""
import sys,os,random,math,json; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; from fc import run
def make(seed,joint=None,plastic=None,nl=None,sub=2):
    R=random.Random(seed); pick=R.choice; kind=pick(['hex8','hex20','tet10']); joint=joint or pick(['none','tie','contact','friction','friction']); nl=(R.random()<.5) if nl is None else nl; plastic=pick([None,'iso','kin','table']) if plastic is None else plastic
    d=R.sample([1,2,3],2); c=[("model.units",{"system":"mm-t-s-N-MPa"})]; bodies=['A'] if joint=='none' else ['A','B']; top=bodies[-1]
    for i,b in enumerate(bodies):
        n=d[i]; w=(0,10) if b=='A' else (1,9)                                     # the upper block is smaller, so that it can slide
        c.append(("mesh.block",{"body":b,"kind":kind,"corners":[[x,y,z] for z in (6*i,6*i+6) for x,y in ((w[0],w[0]),(w[1],w[0]),(w[1],w[1]),(w[0],w[1]))],"divisions":[n,n,max(1,n-1)],"faces":{"1":b+"bot","2":b+"top","4":b+"x1","5":b+"y1"},"merge":0}))
    S=lambda n,g: c.append(("model.set.create",{"name":n,"geometry":g}))
    S('all',[{"body":b} for b in bodies])
    for b in bodies: S(b,[{"body":b}])
    for b,f in (('A','bot'),(top,'top'),(top,'x1'),(top,'y1'))+((('A','x1'),) if top!='A' else ()): S(('b' if b=='A' and top!='A' else '')+f if f!='bot' else 'bot',[{"body":b,"face":b+f}])
    mat={"name":"M","elastic":{"type":"isotropic","young":1000.,"poisson":.3}}; c.append(("model.material.create",mat))
    if plastic: c.append(("model.material.plasticity",{"name":"M","plastic":{'iso':{"type":"bilinear","yield_stress":8.,"hardening_modulus":100.,"hardening":"isotropic"},'kin':{"type":"bilinear","yield_stress":8.,"hardening_modulus":100.,"hardening":"kinematic"},'table':{"type":"table","points":[{"strain":0,"stress":8.},{"strain":.01,"stress":11.},{"strain":.05,"stress":14.}]}}[plastic]}))
    c.append(("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"},**({"formulation":{"incompatible_modes":True}} if kind=='hex8' and not nl else {})}))
    if joint!='none':
        S('m',[{"body":"A","face":"Atop"}]); S('s',[{"body":"B","face":"Bbot"}])
        c.append(("interaction.tie",{"name":"j","main":"m","secondary":"s"}) if joint=='tie' else ("interaction.contact.pair",{"name":"j","main":"m","secondary":"s",**({"friction":{"static":.3}} if joint=='friction' else {})}))
    c.append(("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"bot"}})); bcs=['fix']
    loose=joint in ('contact','friction')
    if joint=='contact': c.append(("model.boundary_condition.create",{"name":"guide","type":"displacement","target":{"set":"top"},"values":[0,0,None,None,None,None]})); bcs.append('guide')
    q=pick([4.,7.,10.]) if plastic else 7.
    T={'down':('top',[0,0,-q]),'more':('top',[0,0,-.4*q]),'x':('top',[.2*q if loose else .35*q,0,0]),'y':('top',[0,-.15*q if loose else -.3*q,0]),'back':('top',[-.3*q if loose else -.5*q,0,0]),'side':('x1',[-.25*q,0,.1*q]),'low':('bx1' if top!='A' else 'x1',[-.3*q,0,0])}
    for n,(s,v) in T.items(): c.append(("model.load.create",{"name":n,"type":"traction","set":s,"vector":v}))
    k=pick([2,3]); st=[]
    for i in range(k): st.append((['down'] if loose or R.random()<.6 else [])+[x for x in T if x!='down' and R.random()<(.4 if i else .15)])
    if not st[0]: st[0]=['down']
    P={"type":"nonlinear_static","nonlinear_geometry":nl,"max_iterations":30,"tolerances":{"force":1e-8,"displacement":1e-8,"energy":1e-14}}
    steps=[("model.step.create",{"name":"S%d"%i,"procedure":{**P,"initial_increment":1/sub,"max_increment":1/sub,**({"continues_from":"S%d"%(i-1)} if i else {})},"boundary_conditions":bcs,"loads":l}) for i,l in enumerate(st)]
    used=sorted({x for l in st for x in l}); path={x:[[0,0]]+[[(i+1)/k,1. if x in l else 0.] for i,l in enumerate(st)] for x in used}
    one=[("model.step.create",{"name":"One","procedure":{**P,"initial_increment":1/sub/k,"max_increment":1/sub/k,"load_paths":path},"boundary_conditions":bcs,"loads":used})]
    return c,steps,one,dict(seed=seed,kind=kind,joint=joint,nl=nl,plastic=plastic,div=d,q=q,steps=st,grip=grip(T,st,loose,joint))
def grip(T,st,loose,joint):
    """the largest share of the friction that the loads on the upper block ask for, in any step (over 1 it slides away); loads at other times lie between"""
    if not loose: return None
    A={'top':64.,'x1':48.,'bx1':0.}; g=0.
    for l in st:
        F=[sum(T[x][1][k]*A[T[x][0]] for x in l) for k in range(3)]; g=max(g,math.hypot(F[0],F[1])/(.3*max(-F[2],1e-9)))
    return round(g,2)
def solve(c,steps,last,timeout=60):
    try: return run(c+steps+[("solve.nonlinear",{"step":last}),("solve.probe",{"step":last,"set":"all"})],timeout=timeout)
    except SystemExit as e: return ' '.join(str(e).split('error: ')[-1].split())[:330]
    except Exception as e: return 'timeout'
def judge(seed,**k):
    c,steps,one,info=make(seed,**k); a=solve(c,steps,steps[-1][1]['name']); b=solve(c,one,'One')
    if isinstance(a,str) or isinstance(b,str): return ('both refused' if isinstance(a,str) and isinstance(b,str) else 'STEPS REFUSED' if isinstance(a,str) else 'ONE REFUSED'),info,(a if isinstance(a,str) else '')+' || '+(b if isinstance(b,str) else '')
    u=[[v for n in q[-1]['nodes'] for v in n['displacement'][:3]] for q in (a,b)]; s=[[v for n in q[-1]['nodes'] for v in n['stress']] for q in (a,b)]; top=max(map(abs,u[1])) or 1; st=max(map(abs,s[1])) or 1
    du=max(abs(x-y) for x,y in zip(*u))/top; ds=max(abs(x-y) for x,y in zip(*s))/st; pl=(a[-2].get('max_plastic_strain') or {}).get('value',0); cut=[len(q[-2]['increments']) for q in (a,b)]
    return ('ok' if du<1e-3 and ds<5e-3 else 'DIFFERENT'),info,'movement %.1e stress %.1e, largest %.3f mm, plastic strain %.4f, increments %s %s'%(du,ds,top,pl,cut,[w[:140] for w in a[-2]['warnings'] if 'not active' not in w][:2])
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T; import functools
    lo,hi=int(sys.argv[1]),int(sys.argv[2]); kw=json.loads(sys.argv[3]) if sys.argv[3:] else {}; cnt={}
    with T(5) as ex:
        for v,i,t in ex.map(functools.partial(judge,**kw),range(lo,hi)):
            key=(v,i['joint'],'large' if i['nl'] else 'small','yields' if i['plastic'] else ''); cnt[key]=cnt.get(key,0)+1
            if v!='ok' or '-v' in sys.argv: print(v,i,'\n     ',t[:560],flush=True)
    for k in sorted(cnt): print(cnt[k],k)
