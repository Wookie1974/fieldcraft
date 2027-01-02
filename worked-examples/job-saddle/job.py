"""The client's vessel: 2 m inside, 8 m long, 12 mm, two saddles, one nozzle DN 300 on top in the middle; 16 bar, its own weight, full of water. `job.py [h]`: h is the element size at the saddle's horn."""
import sys; from model import *
from zick import k6,k7,horn
R,T,L,A,TH,B=1006.,12.,8000.,1200.,120.,250.; HD=503.; PAD=(132.,350.,12.); SAD=dict(height=1400.,t=12.,ribs=3); NZ=dict(r=155.7,t=12.5,h=250.); P=1.6
vmp=lambda a:math.sqrt(a[0]**2-a[0]*a[1]+a[1]**2+3*a[2]**2)
def hand(Q=None):
    half=(math.pi*(R-T/2)**2*(L+4/3*HD))*RHOW*G/2, (2*math.pi*R*T*L+2*1.38*math.pi*R*R*T)*RHOS*G/2; return half
def build(h=12.,**k): return Vessel(R,T,L,A,TH,B,h=h,head=HD,saddle=SAD,pad=PAD,nozzle=NZ,rw=RHOW*((R-T/2)/R)**2,**k)          # the water fills the inside, the shells stand in the middle of the wall
def main(h):
    b=build(h); p=b.pressure(P); r=b.solve({'Full':['water','steel'],'Press':p,'All':['water','steel']+p}); wall=dict((q,(i,j)) for q,i,j in b.cyl); X,S=b.X,b.S
    print('h %g: %d nodes; on one saddle %.1f kN, by hand %.1f'%(h,len(b.m.xyz),2*r['Full'][1]['sets'][0]['force'][2]/1e3,sum(hand())/1e3),[w[:110] for w in r['All'][0]['warnings']])
    TB={n:b.table(r[n][2]) for n in r}
    def at(n,x,p,what=None):                                    # mean of the elements round the grid's nearest node
        i=min(range(len(X)),key=lambda k:abs(X[k]-x)); j=min(range(len(S)),key=lambda k:abs(S[k]/R-math.radians(p))); v=[(a,c) for q,(ii,jj,w) in TB[n].items() for nn,xx,f,a,c in w if abs(xx-X[i])<1e-6 and abs(f-S[j]/R)<1e-6]; m=lambda s,k:sum(z[s][k] for z in v)/len(v); return [m(0,0),m(1,0),m(0,1),m(1,1),X[i],math.degrees(S[j]/R)]
    q=at('Press',900,90); print('pressure, between nozzle and saddle at the side: round %.1f / %.1f (out/in), by hand %.1f; along %.1f / %.1f, by hand %.1f'%(q[0],q[1],P*(R-T/2)/T,q[2],q[3],P*(R-T/2)**2/(2*R*T)))
    Q=2*r['Full'][1]['sets'][0]['force'][2]; w=2*Q/(L+4/3*HD)
    def cut(n,x):                                               # the bending moment that the wall carries in the section at x, from the mean of both faces
        i=min(range(len(X)),key=lambda k:abs(X[k]-x)); o={}; conn=0
        for q_,(ii,jj,v) in TB[n].items():
            if ii in(i-1,i): [o.setdefault(round(f*R,3),[]).append((a[1]+c[1])/2) for nn,xx,f,a,c in v if abs(xx-X[i])<1e-6]
        k=sorted(o); y=[sum(o[z])/len(o[z])*R*math.cos(z/R) for z in k]; return -2*T*sum((y[a]+y[a+1])/2*(k[a+1]-k[a]) for a in range(len(k)-1)),X[i],max((sum(o[z])/len(o[z]),math.degrees(z/R)) for z in k),min((sum(o[z])/len(o[z]),math.degrees(z/R)) for z in k)
    for x in (700,1500,3300):
        m,x,hi,lo=cut('Full',x); W2=w*2/3*HD; lever=L/2+3/8*HD-x; M=Q*max(0,b.xs-x)-w*(L/2-x)**2/2-W2*lever+(0 if 1 else 0); M-=-RHOW*G*math.pi*(R-T/2)**4/4*0; print('full, cut at x %.0f: the wall carries %.1f kN m, by hand %.1f (with the water pushing on the head below the middle %.1f); along: largest %.1f at %.0f deg, least %.1f at %.0f; beam theory %.1f'%(x,m/1e6,M/1e6,(M+RHOW*G*math.pi*(R-T/2)**4/4)/1e6,*hi,*lo,abs(M)/(math.pi*R*R*T)))
    for n in ('Full','All'):
        for nm,lo,hi,on in (('at the horn, on the pad',math.degrees(b.ph)-12,math.degrees(b.ph)+2,'pad'),('wall beside the pad',60,115,'wall'),('wall at the pad\'s long edges',110,180,'wall'),('bottom over the web',170,180,'pad')):
            best=None; lst=dict((l,part) for (k,part),els in b.m.el.items() for l,nn in els)
            for q_,(i,j,v) in TB[n].items():
                if lst[q_]!=on: continue
                for nn,x,f,a,c in v:
                    d=math.degrees(f)
                    if lo-.01<=d<=hi+.01 and x>800:
                        for s,z in (('out',a),('in',c)):
                            t=vmp(z)
                            if best is None or t>best[0]: best=(t,s,z,x-b.xs,d)
            print('  %-5s %-32s highest von Mises %.0f, %s side: round %.0f along %.0f, at x %.0f from the saddle, %.0f deg'%(n,nm,best[0],best[1],best[2][0],best[2][1],best[3],best[4]))
        q=at(n,b.xs,math.degrees(b.ph)); print('  %-5s horn over the web: round out/in %.0f %.0f'%(n,q[0],q[1])); q=at(n,b.xs,114.); print('  %-5s pad end over the web: round out/in %.0f %.0f'%(n,q[0],q[1]))
    print('Zick: K6 %.4f; horn with wall and pad together %.0f, pad end with the wall alone %.0f (angle 132), horn without a pad %.0f; bottom %.0f'%(k6(TH,A/R),horn(Q,R,T,B,L,A,TH,2*T),horn(Q,R,T,B,L,A,132.),horn(Q,R,T,B,L,A,TH),-k7(TH)*Q/(2*T*(B+1.56*math.sqrt(R*T)))))
    conn={l:n for (k,part),els in b.m.el.items() for l,n in els}; top=(0,)
    for nm,els in (('vessel side',[q for a in b.ring[:max(1,len(b.ring)//2)] for q in a]),('nozzle side',[q for a in b.tube for q in a])):
        g=[(c_['von'],c_) for q in els for s in ('top','bottom') for c_ in [dict(von=max(math.sqrt(.5*((v[0]-v[1])**2+(v[1]-v[2])**2+(v[2]-v[0])**2)+3*(v[3]**2+v[4]**2+v[5]**2)) for v in r['Press'][2][q][s]),q=q,s=s)]]; m=max(g,key=lambda t:t[0]); k=[b.m.xyz[i-1] for i in conn[m[1]['q']]]; print('nozzle under pressure, %s: largest von Mises %.0f (%.2f times p D/2T), %s face, near %s'%(nm,m[0],m[0]/(P*R/T),m[1]['s'],[round(sum(z[i] for z in k)/4) for i in range(3)]))
    r_,t_=NZ['r'],NZ['t']; d,D=2*r_,2*R; print('formulas: Money %.2f, Decock %.2f'%(2.5*((r_/t_)**2*T/R)**.2042,(2+2*d/D*math.sqrt(d/D*t_/T)+1.25*d/D*math.sqrt(D/T))/(1+t_/T*math.sqrt(d/D*t_/T))))
if __name__=='__main__': main(float(sys.argv[1]) if sys.argv[1:] else 12.)
