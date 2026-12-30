"""Why does the hanger carry less than the test? One change at a time: its load at 1, 3 and 6 mm (measured 110, 131 and 145 kN). About 100 s each."""
import hanger as h, job, bolt, math, time
from job import by,move
F0=h.flow; H0=h.HEAD; X0=h.square
def curve(fy,A,N,kind,n=8):
    K=A/N**N; f=lambda e:K*e**N
    if kind=='plateau15': e0=.015; g=lambda e: fy+(A-fy)*((e-e0)/(N-e0))**.5 if e>e0 else fy   # plateau to 1.5 %, then a steeper rise to the same end
    elif kind=='none': e0=fy/210e3; g=lambda e: max(fy,fy+(A-fy)*((e-e0)/(N-e0))**.5)              # no plateau
    P=[(0.,fy)]; es=[e0+(N-e0)*(i/n)**2 for i in range(1,n+1)]
    return P+([(e0-fy/210e3,fy+.01)] if kind=='plateau15' else [])+[(e-g(e)/210e3,g(e)) for e in es]
def run(label,U=(1,3,6),f=1,mu=.3,dT=-31.9,lower=1.5,geo=False,flow=None,head=None,web=None,boltcurve=None,scale=1.,thick=None,washer=False,area=None,**k):
    h.flow=(lambda *a,**q:[(a,b*scale) for a,b in (flow or F0())]); h.HEAD=head or H0; tf=h.TF; h.TF=thick or tf; db=h.DB; h.DB=area or db
    try: g=h.build(f,mu,quarter=True,dT=dT,geo=geo,mi=40,lower=lower,shank=False,**k)
    finally: h.TF=tf; h.DB=db
    if boltcurve:
        for i,(c,p) in enumerate(g.c):
            if c=='model.material.create' and p['name']=='Bolt': p['plastic']=boltcurve
    if web:                                                                  # web and weld of their own steel
        for c,p in list(g.c):
            if c=='model.set.create' and p['name'] in ('e_upper','e_lower'):
                part=p['name'][2:]; el=[j+1 for j,e in enumerate(g.el) if e[0]==part and e[2] in ('web','weld')]; p['elements']=[x for x in p['elements'] if x not in set(el)]
                n='e_web_'+part; g.c.append(("model.set.create",{"name":n,"elements":el}))
        g.material('Web',210000,plastic={"type":"table","points":[{"stress":round(b,3),"strain":round(a,6)} for a,b in web]})
        for part in ('upper','lower'): g.c.append(("model.section.create",{"name":'web_'+part,"set":'e_web_'+part,"material":'Web',"kind":{"type":"solid"},"formulation":{"incompatible_modes":True}}))
    g.hold('low','topD',(None,0,0)); g.step('Tighten',['tighten'],bc=g.bc+[move(g,'still','topU',(None,None,0))],initial_increment=.5,**g.k); last='Tighten'; N=[]
    for i,u in enumerate(U): g.step('U%d'%i,['tighten'],after=last,bc=g.bc+[move(g,'up%d'%i,'topU',(None,None,u))],**g.k); last='U%d'%i; N.append(last)
    t=time.time(); r=g.solve('Tighten',*N)
    if isinstance(r,str): print('%-44s'%label,'STOPS',job.why(r)[:260],flush=True); return
    o=[]
    for n in ['Tighten']+N: c=by(r[n]); B,C=2*c['head']['normal_force']/1e3,4*c['flanges']['normal_force']/1e3; o.append((2*B-C,B,r[n]['max_plastic_strain']['value']))
    print('%-44s'%label,'preload %.0f |'%o[0][1],' '.join('%6.1f'%x[0] for x in o[1:]),'| bolt',' '.join('%.0f'%x[1] for x in o[1:]),'| strain',' '.join('%.3f'%x[2] for x in o[1:]),'| %.0f s'%(time.time()-t),flush=True)
if __name__=='__main__':
    A,N=517.54,.2328; web=h.flow(400.,678.47,.187)                                 # the paper's web steel; its yield stress is not given, 400 is ours
    bolt_={"type":"table","points":[{"stress":940,"strain":0},{"stress":1100,"strain":.002},{"stress":1148.23,"strain":.0112}]}
    run('as in the report')
    for m in (.2,.5): run('friction %g'%m,mu=m)
    run('tightened 20 % less',dT=-25.5); run('bolt steel of the paper',boltcurve=bolt_); run('web and weld of the web steel',web=web)
    run('washers, 30 mm wide',head=15.); run('flange 10.0 mm thick',thick=10.); run('flange steel 10 % stronger',scale=1.1)
    run('flange without a yield plateau',flow=curve(310.,A,N,'none'))
    k=dict(head=15.,web=web,boltcurve=bolt_); run('washers, web steel, bolt steel',**k); run('the same, finer mesh',f=1.5,lower=1.34,**k)
