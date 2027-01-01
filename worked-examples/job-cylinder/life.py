"""Step 3: life at the fillet under 0 to p bar, again and again, without and after one overload."""
from overload import *
SE=.45*FU                          # endurance limit, amplitude, push and pull, smooth steel (FKM guideline, tension 0.45 Rm)
def vmt(t): x,y,z,xy,yz,zx=t; return math.sqrt(.5*((x-y)**2+(y-z)**2+(z-x)**2)+3*(xy*xy+yz*yz+zx*zx))
def principal1(t):                 # largest pull in the plane of the section, and its direction
    x,y,z,xy=t[:4]; m=(x+y)/2; r=math.hypot((x-y)/2,xy); return m+r,.5*math.atan2(2*xy,x-y)
def along(t,a): c,s=math.cos(a),math.sin(a); return t[0]*c*c+t[1]*s*s+2*t[3]*c*s
def cycle(n,p,over,show=False,**k):
    """work at p after one overload `over` (0: none). At every node of the fillet: amplitude (von Mises stress of the range, halved), mean of the stress along the fillet, use by Goodman"""
    top=max(p,over); f=p/top
    path=[[0,0],[.25,1],[.5,0],[.75,f],[1,0]] if over else [[0,0],[.25,f],[.5,0],[.75,f],[1,0]]
    r=solve(n,top,path,extra=[("solve.probe",{"step":"Over","set":"fillet","frame":i}) for i in (15,20)],**k); s=r[-3]
    fr=[x['load_factor'] for x in s['increments']]
    if show: print(len(fr),fr[14],fr[19])
    assert abs(fr[14]-f)<1e-9 and abs(fr[19])<1e-9,(len(fr),fr)
    best=None
    for a,b in zip(r[-2]['nodes'],r[-1]['nodes']):
        d=[x-y for x,y in zip(a['stress'],b['stress'])]; amp=vmt(d)/2; _,ang=principal1(d); mean=(along(a['stress'],ang)+along(b['stress'],ang))/2
        use=amp/SE+max(mean,-amp)/FU if mean>0 else amp/SE
        if not best or use>best[0]: best=(use,amp,mean,a['node'],vmt(a['stress']),vmt(b['stress']))
    return best+((s.get('max_plastic_strain') or {}).get('value',0.),s['warnings'])
if __name__=='__main__':
    for p in (35,50):
        for over in (0,60,75,90):
            for n in (4,8): 
                x=cycle(n,p,over); print('0 to %d MPa after %2d, n %d: amplitude %.1f mean %.1f use %.2f | node %d, vM at p %.0f, left at 0 %.0f, plastic %.4f %s'%(p,over,n,x[1],x[2],x[0],x[3],x[4],x[5],x[6],[w[:60] for w in x[7]]))
