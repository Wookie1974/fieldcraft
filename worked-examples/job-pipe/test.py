"""The elbow of a strain gauge test: ORNL/TM-8845 (1984), model ME-1, 10 inch, machined round. Measured: stress round the pipe on the inside at mid-elbow 5.45 M/Z, on the outside at the elbow's end 2.18 M/Z, Z = pi r^2 t."""
from pipe import *
r,t,R=5.163,.390,15.; M=32660.
for na,ne in ((8,6),(12,9),(16,12),(24,18),(36,27)):
    g,c,rings,(i0,i1)=elbow(r,t,R,18.,.365,29e6,.3,M,na,ne,8,UIN); el=g.sets['elbow']; mid=(i0+i1)//2; 
    q=run(c+[("solve.probe",{"step":"S","elements":el})]); E={x['element']:x for x in q[-1]['elements']}
    conn={p['label']:p['nodes'] for n_,p in c if n_=='mesh.element.add'}
    def hoop(ring,face,pick):
        best=None
        for n in [x for x in rings[ring] if x]:
            S=[E[e][face][conn[e].index(n)] for e in el if n in conn[e]]
            s=[sum(v)/len(S) for v in zip(*S)]; x,y,z=g.xyz[n]; cx,cy=18.,R; a=math.atan2(x-cx,cy-y); nx,ny=-math.sin(a),math.cos(a); mx,my=cx+R*math.sin(a),cy-R*math.cos(a); th=math.atan2(z,(x-mx)*nx+(y-my)*ny)
            h=(-math.sin(th)*nx,-math.sin(th)*ny,math.cos(th)); v=s[0]*h[0]**2+s[1]*h[1]**2+s[2]*h[2]**2+2*(s[3]*h[0]*h[1]+s[4]*h[0]*h[2]+s[5]*h[1]*h[2])
            if best is None or abs(v)>abs(best[0]): best=(v,abs(math.degrees(th)))
        return best
    Z=math.pi*r*r*t; f=lambda b:'%.2f at %.0f deg'%(b[0]/(M/Z),b[1]); print('%2d x %2d quads: mid-elbow inside %s, outside %s; elbow end outside %s, inside %s | %s'%(2*na,2*ne,f(hoop(mid,'bottom',0)),f(hoop(mid,'top',0)),f(hoop(i0,'top',0)),f(hoop(i0,'bottom',0)),[w[:80] for w in q[-2]['warnings']]),flush=True)
