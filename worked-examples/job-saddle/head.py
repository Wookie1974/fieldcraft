"""The elliptical head under pressure, against the membrane theory of an ellipsoid (Timoshenko and Woinowsky-Krieger, Theory of Plates and Shells, art. 105)."""
from job import *
b=build(10); p=b.pressure(P); part={l:k for (_,k),e in b.m.el.items() for l,n in e}; r=b.solve({'Press':p})['Press'][2]; conn={l:n for (_,k),e in b.m.el.items() for l,n in e}; D={}
for q,e in r.items():
    if part[q]=='head':
        for n,u,w in zip(conn[q],e['top'],e['bottom']):
            x,y,z=b.m.xyz[n-1]; rr=math.hypot(y,z); g=lambda s:(0. if rr<1e-6 else (s[1]*z*z+s[2]*y*y-2*y*z*s[5])/rr/rr); v=lambda s:math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2)); D.setdefault(round(x-L/2,1),[]).append((rr,g(u),g(w),v(u),v(w)))
m=max((max(z[3],z[4]),x,z[0]) for x,w in D.items() for z in w); print('highest von Mises in the head %.0f, %.0f mm from the cylinder, at radius %.0f'%m)
for x in sorted(D)[::max(1,len(D)//10)]:
    w=D[x]; n=len(w); rr=sum(z[0] for z in w)/n
    if rr<30: continue
    f=R**4*x*x+HD**4*rr*rr; r2=math.sqrt(f)/HD**2; r1=f**1.5/(R**4*HD**4); hoop=P*r2/2/T*(2-r2/r1); print('  radius %4.0f: round, middle of the wall %.0f, membrane theory %.0f | outside %.0f inside %.0f'%(rr,sum(z[1]+z[2] for z in w)/2/n,hoop,sum(z[1] for z in w)/n,sum(z[2] for z in w)/n))
