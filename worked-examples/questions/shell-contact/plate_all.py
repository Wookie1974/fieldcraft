from flat import *
def check(**k):
    L=k.get('L',1.);F=k.get('F',1.)
    try: a=plate(**k)
    except SystemExit as e: return 'ERR '+str(e)[:160].replace('\n',' ')
    c=a[0]['contacts'][0]; q=[x for x in a[2]['nodes']+a[3]['nodes'] if x.get('contact')]; f=lambda v:v*L*L/F
    pr=[f(y['pressure']) for x in q for y in x['contact']]
    R=k.get('R',I3); uz=[back(R,x['displacement'])[2]/L for x in a[2]['nodes']]; w=[w for w in a[0]['warnings'] if 'linear' not in w]
    return 'pressure %.6f..%.6f  uz %.5e..%.5e (exact %.5e) pen %.1e vm %.1e %s'%(min(pr),max(pr),min(uz),max(uz),-100/210000,a[0]['contacts'][0]['penetration']/L,a[2]['max_von_mises']['value']*L*L/F,w)
T=rot([1,2,3],1.1)
for k in [dict(),dict(kind='tri3'),dict(main='under'),dict(kind='tri3',main='under'),dict(up=False),dict(up=False,main='under'),dict(up=False,kind='tri3'),dict(offset=.5),dict(offset=-.5,up=False),dict(offset=.3,kind='tri3',main='under'),dict(offset=.3,kind='tri3',main='under',R=T),dict(offset=.5,R=T,up=False),
          dict(R=T),dict(R=T,kind='tri3',main='under'),dict(L=.001,units='m-kg-s-N-Pa'),dict(F=.001,units='mm-kg-ms-kN-GPa'),dict(n=12,m=9),dict(n=20,m=7,main='under',R=T)]:
    print({a:b if a!='R' else 'turned' for a,b in k.items()},check(**k),flush=True)
