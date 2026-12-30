"""The hot arm as a job: `check` (against the hand calculation and finer meshes), `cases` (what changes the force), `traps`. Each prints its table."""
from hand import *
LIFT=AL*(HOT-AIR)*1000.                                                   # the tank wall grows upwards: the arm sits 1 m above its foot
def look(label,X=None,show=True,**k):
    a=Arm(**k); z=a.m.xyz; line=lambda x0,f:min((i+1 for i,q in enumerate(z) if f(*q)),key=lambda i:abs(z[i-1][0]-x0)); b=B/2
    top=lambda x,y,q:abs(q-b)<1e-6 and abs(y)<1e-6; bot=lambda x,y,q:abs(q+b)<1e-6 and abs(y)<1e-6
    away=[i+1 for i,(x,y,q) in enumerate(z) if TP+T*3<=x<=LEN-TP-T*3 and max(abs(y),abs(q))>b-T-1e-6]
    r=a.solve([("results.reactions",{"step":"Hot","sets":["hot","cold"],"about":[LEN/2,0,0]}),("solve.probe",{"step":"Hot","nodes":[line(100,top),line(400,top),line(400,bot)]}),*[("solve.probe",{"step":"Hot","nodes":away[i:i+4000]}) for i in range(0,len(away),4000)]])
    s,re,p=r[:3]; q=[n for x in r[3:] for n in x['nodes']]; w=max(q,key=lambda n:n['von_mises']); t=[n['temperature'] for n in p['nodes']]; f=re['sets'][1]['force']; d=max(q,key=lambda n:n['displacement'][0])
    o=dict(N=-f[0]/1e3,V=f[2]/1e3,T100=t[0],T400=t[1],mid=p['nodes'][1]['stress'][0],away=w['von_mises'],at=z[w['node']-1],top=s['max_von_mises']['value'],top_at=z[s['max_von_mises']['node']-1],nodes=len(z),warn=s['warnings'],grow=max(n['displacement'][0] for n in q),low=min(n['displacement'][0] for n in q))
    if show: print('%-46s'%label,'force %.1f kN, sideways %.2f kN | 100 mm %.1f C, middle %.1f C | stress in the middle %.1f, away from the plates %.1f (%.0f %.0f %.0f), largest %.0f (%.0f %.0f %.0f)'%(o['N'],o['V'],o['T100'],o['T400'],o['mid'],o['away'],*o['at'],o['top'],*o['top_at']),o['warn'],flush=True)
    return o
def check():
    for n,k in (('air and radiation',{}),('air only',dict(eps=0.)),('insulated',dict(eps=0.,film=0.))):
        X,t=profile(**k); N,u=force(X,t); at=lambda x:t[min(range(len(X)),key=lambda i:abs(X[i]-x))]; print('by hand, %s: 100 mm %.1f C, middle %.1f C, force %.1f kN, stress %.1f MPa'%(n,at(100),at(400),N/1e3,N/A)); look('program, '+n,**k)
    look('finer mesh, two layers in the wall',h=7.,nw=2)
    e=6*E*I/LT**2/(I/(B/2)); print('by hand, ends 1 mm apart sideways: %.1f MPa, shear force %.2f kN'%(e,12*E*I/LT**3/1e3)); look('program, no heat, 1 mm sideways',lift=1.,hot=AIR+1e-9)
def cases():
    look('as asked'); look('insulated',insulated=True); look('tank also grows up, %.2f mm'%LIFT,lift=LIFT); look('insulated, tank grows up',insulated=True,lift=LIFT)
    look('one end slides',slide=True); look('insulated, one end slides',insulated=True,slide=True); look('insulated, slides, tank grows up',insulated=True,slide=True,lift=LIFT)
    look('only the bolts hold the plates',back='bolts')
def traps():
    look('right'); look("hot plate's bolts held in place",back='bolts',grow=False); look('no radiation',eps=0.)
    look('reference temperature left out',ref=None); look('film typed as 8, without its unit',film=8.); look('film typed as 0.008 W/(m2 K), a slip of 1000',film=8e-6,eps=0.)
if __name__=='__main__':
    for a in sys.argv[1:] or ['check','cases','traps']: globals()[a]()
