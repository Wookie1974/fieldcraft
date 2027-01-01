"""The wall alone against the exact solution: the hoop stress that stays after one overload, and the pressure at which the vessel gives way"""
from overload import *; import model,overload,sys
from fc import run as go_
def stay(p,nu,n=8):
    model.NU=nu; import json
    c=solve(n,p,[[0,0],[.5,1],[1,0]],steps=.025,extra=[("solve.probe",{"step":"Over","at":[[x,180,0] for x in [50+i for i in range(0,21,2)]]})])
    seen={}
    for x in c[-1]['nodes']: seen[round(x['xyz'][0],3)]=x['stress'][2]
    return seen
for nu,geo in ((.3,True),(.49,False),(.3,False)):
    overload.GEO=geo
    for p in (120,130):
        try: s=stay(p,nu)
        except SystemExit as e: print(nu,p,str(e)[:300]); continue
        print('nu %.2f, large displacements %s, after %d MPa: '%(nu,geo,p)+', '.join('r %.1f: %.1f (exact %.1f)'%(r,v,residual(r,p)) for r,v in s.items()))
model.NU=.3
for n,geo in ((4,True),(8,True),(8,False)):
    overload.GEO=geo
    for t in (T,15.,10.):
        try: r=solve(n,160,steps=.02,t=t); print(n,t,'holds',r[-1]['increments'][-1]['load_factor']*160)
        except SystemExit as e: m=str(e); i=m.find('load factor'); print('large displacements %s, n %d, bottom %g thick: gives way at %.1f MPa (wall alone, exact %.1f)'%(geo,n,t,float(m[i+12:].split()[0])*160,2*K*math.log(B/A)))
