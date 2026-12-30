"""The bracket as a job: `check` (against hand values), `sizes` (four thicknesses), `sweep` (random vibration from a frequency sweep), `traps`. Each prints its table."""
from model import *
import cmath
RP=900001; Z=.03
def asd(f,T=MIL):
    for (a,x),(b,y) in zip(T,T[1:]):
        if a<=f<=b: return x*(f/a)**(math.log(y/x)/math.log(b/a))
    return 0.
def grid(fs,lo=5.,hi=500.,z=Z):
    """frequencies from lo to hi, dense round each natural frequency"""
    F={lo*(hi/lo)**(i/4000) for i in range(4001)}
    for f in fs: F|={f*(1+z*(k/20)) for k in range(-400,401)}
    return sorted(x for x in F if lo<=x<=hi)
def trap(x,y): return sum((b-a)*(p+q)/2 for a,b,p,q in zip(x,x[1:],y,y[1:]))
def modal(M,phi,z=Z):
    """our own modal sum from the reported frequencies, participation factors and the box's part in each mode: rms of its movement (mm) and of its acceleration (g)"""
    F=grid([m['frequency'] for m in M],z=z); d=[]; a=[]
    for f in F:
        w=2*math.pi*f; H=sum(m['participation'][2]*p/complex((2*math.pi*m['frequency'])**2-w*w,2*z*w*2*math.pi*m['frequency']) for m,p in zip(M,phi)); d.append(abs(H*G)**2*asd(f)); a.append(abs(1+w*w*H)**2*asd(f))
    return math.sqrt(trap(F,d)),math.sqrt(trap(F,a))
def half_sine(f,g=20.,T=.011,z=Z):
    """largest acceleration, in g, of a mass on a spring under a half sine of g for T seconds (small steps)"""
    w=2*math.pi*f; n=max(4000,int(4000*max(1,.011*f))); end=T+1.2/f; h=end/n; x=v=0.; top=0.
    acc=lambda t: g*math.sin(math.pi*t/T) if t<T else 0.
    fn=lambda t,x,v:(v,-acc(t)-2*z*w*v-w*w*x)
    for i in range(n):
        t=i*h; k1=fn(t,x,v); k2=fn(t+h/2,x+h/2*k1[0],v+h/2*k1[1]); k3=fn(t+h/2,x+h/2*k2[0],v+h/2*k2[1]); k4=fn(t+h,x+h*k3[0],v+h*k3[1])
        x+=h/6*(k1[0]+2*k2[0]+2*k3[0]+k4[0]); v+=h/6*(k1[1]+2*k2[1]+2*k3[1]+k4[1]); top=max(top,abs(w*w*x+2*z*w*v))
    return top
def life(s,mean,f):
    """cycles to failure: Rayleigh peaks of rms s round a mean, best-fit curve of 6061-T6 (MMPDS-04, Figure 3.6.2.2.8, ksi), one cycle per period; and hours"""
    k=6.894757; F=[i*.005 for i in range(1,1601)]
    dam=trap(F,[x*math.exp(-x*x/2)/10**(20.68-9.84*math.log10(((mean+x*s)/k)*(1-(mean-x*s)/(mean+x*s))**.63)) for x in F]); return 1/dam,1/dam/f/3600
def run1(more=(),modes=20,**k):
    b=Bracket(**k); b.gravity('weight',[0,0,-G]); b.step('Weight',{"type":"static"},['weight']); b.step('Modes',{"type":"frequency","modes":modes})
    P=[[f,'%g G²/Hz'%g] for f,g in MIL]; q={"step":"Modes","direction":[0,0,1],"damping":Z,"psd":P,"nodes":[b.feet[0]]}
    r=b.solve([("solve.static",{"step":"Weight"}),("solve.frequency",{"step":"Modes"}),("solve.psd",q),*[("solve.probe",{"step":"Modes","nodes":[RP],"mode":i+1}) for i in range(modes)],*(more(b,q) if callable(more) else more)])
    M=r[1]['modes']; phi=[x['nodes'][0]['shape'][2] for x in r[3:3+modes]]; return b,r[0],r[1],r[2],M,phi,r[3+modes:]
def sizes():
    """stress away from the pads; the life with a notch factor of 3 at the bolt holes, for three dampings"""
    print('t mm | bracket kg | f1, f2 Hz | weight: MPa, box mm | random at 3 %: stress rms MPa, box moves rms mm, box rms g | life in h with notch factor 3, damping 1, 3, 5 % | shock 20 g 11 ms: box g, stress with weight MPa')
    for t in (4.,5.,6.,8.):
        def more(b,q): b.reg=surf(b); n=sum(b.reg,[]); return [("solve.probe",{"step":"Weight","nodes":n}),*[("solve.psd",{**q,"nodes":n,"damping":z}) for z in (.01,.03,.05)]]
        b,s,f,p,M,phi,x=run1(more,t=t); d,a=modal(M,phi); F=[m['frequency'] for m in M]; ms=max(n['von_mises'] for n in x[0]['nodes']); sg=[max(n['von_mises_1sigma'] for n in q['nodes']) for q in x[1:]]; hs=half_sine(F[0])
        print('%g | %.2f | %.1f %.1f | %.1f %.2f | %.1f %.2f %.2f | %s | %.0f %.0f'%(t,(f['total_mass']-MB)*1e3,*F[:2],ms,-s['reference_points'][0]['displacement'][2],sg[1],d,a,' '.join('%.2g'%life(3*v,3*ms,F[0])[1] for v in sg),hs,ms*(hs+1)),flush=True)
def beam(t=5.,E_=E):
    """by hand: the angle as a bent beam held at the lower bolts' lower edge, the box as mass with rotary inertia on its feet; two lowest frequencies in the plane and the weight's stress in the bend"""
    I=W*t**3/12; h=t/2; zc=BOLT_Z[0]-PAD-h; xc=[x-h for x in FOOT_X]; n=2000; L=sum(FOOT_X)/2-h; H=CG+h; a=(FOOT_X[1]-FOOT_X[0])
    # unit loads at the box: along x, along z, about y; the feet get equal shares and a pair of forces
    def M(k,where,s):                                                     # bending moment at s from the corner (shelf) or from the corner upwards (wall leg)
        if where=='shelf':
            q={0:(-H/a,H/a),1:(.5,.5),2:(-1/a,1/a)}[k]; return sum(f*(x-s) for f,x in zip(q,xc) if x>s)
        return M(k,'shelf',0.)+(s if k==0 else 0.)
    def beam_int(i,j): return (sum(M(i,'shelf',(p+.5)*xc[1]/n)*M(j,'shelf',(p+.5)*xc[1]/n) for p in range(n))*xc[1]/n+sum(M(i,'leg',(p+.5)*zc/n)*M(j,'leg',(p+.5)*zc/n) for p in range(n))*zc/n)/E_/I
    F=[[beam_int(i,j) for j in range(3)] for i in range(3)]; bx,by,bz=BOX; m=[MB,MB+RHO*W*t*LS/3,MB*(bx*bx+bz*bz)/12]
    A=[[F[i][j]*m[j] for j in range(3)] for i in range(3)]; v=[.7,1.,.01]; out=[]
    for _ in range(200): u=[sum(A[i][j]*v[j] for j in range(3)) for i in range(3)]; lam=max(map(abs,u)); v=[x/lam for x in u]
    # largest eigenvalue: sign and size from the Rayleigh quotient
    u=[sum(A[i][j]*v[j] for j in range(3)) for i in range(3)]; lam=sum(u[i]*m[i]*v[i] for i in range(3))/sum(v[i]*m[i]*v[i] for i in range(3))
    mo=MB*G*L+RHO*W*t*LS*G*(LS/2-h); r=R+h; A_=t*W; rn=t/math.log((R+t)/R); e=r-rn; ci=rn-R; curved=mo*ci/(A_*e*R)
    return 1/(2*math.pi*math.sqrt(lam)),mo/(W*t*t/6),curved
def surf(b,pads=False):
    """nodes on the two surfaces: in the bend; and everywhere at least one thickness from the pads"""
    t=b.t; a=R+t; bend=[]; rest=[]
    for i,(x,y,z) in enumerate(b.m.xyz):
        r=math.hypot(x-a,z-a); c=x<a-1e-6 and z<a-1e-6
        if c and (abs(r-R)<1e-5 or abs(r-a)<1e-5): bend.append(i+1)
        if not c:
            leg=z>a-1e-6 and x<t+1e-6; d=min((max(abs(y-q)-PAD,abs((z if leg else x)-p)-PAD) for q in BOLT_Y for p in (BOLT_Z if leg else FOOT_X)))
            if d>t and (min(x if leg else z,t-(x if leg else z))<1e-5): rest.append(i+1)
    return bend,rest
def check():
    for t in (4.,5.,8.): lo,hi=beam(t),beam(t,E/(1-NU**2)); print('by hand, %g mm: first frequency %.1f (narrow beam) to %.1f Hz (wide plate); weight: bend %.2f MPa as a straight beam, %.2f as a curved one'%(t,lo[0],hi[0],lo[1],lo[2]))
    for h,nt in ((16.,1),(8.,2),(5.,3)):
        def more(b,q):
            b.reg=surf(b); b.mid=[n for n in b.reg[0] if abs(math.hypot(b.m.xyz[n-1][0]-R-b.t,b.m.xyz[n-1][2]-R-b.t)-R)<1e-5]
            return [("solve.probe",{"step":"Weight","nodes":x}) for x in (b.mid,*b.reg)]+[("solve.psd",{**q,"nodes":x}) for x in b.reg]
        b,s,f,p,M,phi,x=run1(more,h=h,nt=nt); d,a=modal(M,phi); top=lambda q:max(q['nodes'],key=lambda n:n.get('von_mises') or 0); tr=lambda q:max(q['nodes'],key=lambda n:n['von_mises_1sigma'])
        half=[n for n in x[0]['nodes'] if abs(b.m.xyz[n['node']-1][2]-(R+b.t))<1e-6 or True]; ang={}
        for n in x[0]['nodes']: X=b.m.xyz[n['node']-1]; ang.setdefault(round(math.degrees(math.atan2(X[0]-R-b.t,X[2]-R-b.t)),1),[]).append((X[1],max(n['principal'],key=abs)))
        mean=[]
        for k,v in ang.items(): v.sort(); mean.append(trap([q[0] for q in v],[q[1] for q in v])/W)
        w=[top(q) for q in x[1:3]]; v=[tr(q) for q in x[3:]]; at=lambda n:'(%.0f %.0f %.0f)'%tuple(b.m.xyz[n['node']-1])
        print('h %g, %d layers, %d nodes: support %.2f N, f %.2f %.2f %.2f Hz, box %.3f mm %.2f g rms, moving mass up/down %.1f %%'%(h,nt,len(b.m.xyz),s['reaction_total'][2],*[m['frequency'] for m in M[:3]],d,a,f['cumulative_mass_fraction'][2]))
        print('   weight, MPa: largest anywhere %.2f %s, bend %.2f, away from the pads %.2f %s; bend inside, mean over the width %.2f'%(s['max_von_mises']['value'],'(%.0f %.0f %.0f)'%tuple(b.m.xyz[s['max_von_mises']['node']-1]),w[0]['von_mises'],w[1]['von_mises'],at(w[1]),max(mean,key=abs)))
        print('   random, MPa rms: largest anywhere %.2f, bend %.2f %s, away from the pads %.2f %s'%(p['max_von_mises_1sigma']['value'],v[0]['von_mises_1sigma'],at(v[0]),v[1]['von_mises_1sigma'],at(v[1])),flush=True)
SIDE={'up and down':(2,MIL),'along the truck':(0,[[5,.0065],[20,.0065],[120,.0002],[121,.003],[200,.003],[240,.0015],[340,.00003],[500,.00015]]),'across the truck':(1,[[5,.00013],[10,.00013],[20,.00065],[30,.00065],[78,.00002],[79,.00019],[120,.00019],[500,.00001]])}
psd=lambda T:[[f,'%g G²/Hz'%g] for f,g in T]
def axes():
    """the three directions of the standard; the bracket's wall leg faces along the truck"""
    def more(b,q): b.reg=surf(b); return [("solve.psd",{**q,"direction":[float(i==ax) for i in range(3)],"psd":psd(T),"nodes":n}) for ax,T in SIDE.values() for n in (b.reg[0]+b.reg[1],)]
    b,s,f,p,M,phi,x=run1(more)
    for (n,(ax,T)),q in zip(SIDE.items(),x):
        F=grid([m['frequency'] for m in M]); inp=math.sqrt(trap(F,[asd(u,T) for u in F])); t=max(q['nodes'],key=lambda n:n['von_mises_1sigma']); print('%s: table %.2f g rms (program %.2f), stress away from the pads %.2f MPa rms at (%.0f %.0f %.0f), bend %.2f, largest movement %.3f mm rms'%(n,inp,q['input_rms_acceleration']/G,t['von_mises_1sigma'],*b.m.xyz[t['node']-1],max(z['von_mises_1sigma'] for z in q['nodes'] if z['node'] in set(b.reg[0])),q['max_displacement_1sigma']['value']),flush=True)
def sweep(n=260):
    """the same random vibration without modes: the answer to 1 g at every frequency, squared, times the table, summed; coarse mesh"""
    b=Bracket(h=16.,nt=1); b.gravity('base',[0,0,G]); b.step('Modes',{"type":"frequency","modes":20}); r=b.solve([("solve.frequency",{"step":"Modes"}),("solve.psd",{"step":"Modes","direction":[0,0,1],"damping":Z,"psd":psd(MIL),"nodes":[b.feet[0]]})]); fs=[m['frequency'] for m in r[0]['modes']]; want=r[1]['nodes'][0]['displacement_1sigma']
    F=[]; b=Bracket(h=16.,nt=1); b.gravity('base',[0,0,G]); more=[]; cut=[5.]+[f*(1+k*Z) for f in fs[:1]+fs[2:3] for k in (-6,-2,2,6)]+[500.]; cut=sorted(cut); N=0
    for i,(lo,hi) in enumerate(zip(cut,cut[1:])):
        m=40; b.step('S%d'%i,{"type":"harmonic","start_hz":lo,"stop_hz":hi,"points":m,"damping":{"structural":2*Z}},['base']); more.append(("solve.harmonic",{"step":'S%d'%i})); more+=[("solve.probe",{"step":'S%d'%i,"nodes":[b.feet[0]],"frame":k}) for k in range(m)]
    q=[x for x in b.solve(more) if 'nodes' in x]; f=[x['frequency'] for x in q]
    got=[math.sqrt(trap(f,[x['nodes'][0]['amplitude'][c]**2*asd(u) for x,u in zip(q,f)])) for c in (0,2)]
    print('rms movement of a foot, away from the wall and up/down, mm: modes %.5f %.5f, sweep of %d frequencies %.5f %.5f (%+.2f %%, %+.2f %%)'%(want[0],want[2],len(f),*got,100*(got[0]/want[0]-1),100*(got[1]/want[2]-1)))
def shock(g=20.,T=.011):
    """half sine of g for T: the program takes only a load that is there in full from the start, so its answer to that is folded with the pulse here"""
    b=Bracket(h=16.,nt=1); b.gravity('base',[0,0,-G]); w1,w2=2*math.pi*27.4,2*math.pi*155.; dt=1e-4; al,be=2*Z*w1*w2/(w1+w2),2*Z/(w1+w2)
    b.c.append(("model.set.create",{"name":"look","nodes":[b.feet[0]]})); b.step('Weight',{"type":"static"},['base']); b.step('Push',{"type":"implicit_dynamic","end_time":.05,"increment":dt,"history_interval":dt,"history_nodes":"look","damping":{"alpha":al,"beta":be}},['base'])
    r=b.solve([("solve.static",{"step":"Weight"}),("solve.probe",{"step":"Weight","nodes":[b.feet[0]]}),("solve.implicit_dynamic",{"step":"Push"}),("solve.history",{"step":"Push"})]); h=r[3]; import json
    t=h['time']; k=[k for k in h if 'node' in k or 'disp' in k]; u=[q[2] for q in (h['nodes'][0]['displacement'] if 'nodes' in h else h[k[0]])]; st=r[1]['nodes'][0]['displacement'][2]
    p=lambda x:g*math.sin(math.pi*x/T) if 0<=x<=T else 0.; dp=lambda x:g*math.pi/T*math.cos(math.pi*x/T) if 0<=x<=T else 0.
    x=[sum(dp((i+.5)*dt)*(u[n-i]+u[n-i-1])/2*dt for i in range(n)) for n in range(len(t))]
    # the same from the modes: each a mass on a spring, one after the other, then added in time
    b=Bracket(h=16.,nt=1); b.step('Modes',{"type":"frequency","modes":20}); q=b.solve([("solve.frequency",{"step":"Modes"}),*[("solve.probe",{"step":"Modes","nodes":[b.feet[0]],"mode":i+1}) for i in range(20)]]); y=[0.]*len(t); y1=0.
    for m,c in zip(q[0]['modes'],q[1:]):
        w=2*math.pi*m['frequency']; z=(al/w+be*w)/2; wd=w*math.sqrt(1-min(z,.99)**2); k=m['participation'][2]*c['nodes'][0]['shape'][2]/w/w*G; step=[1-math.exp(-z*w*v)*(math.cos(wd*v)+z*w/wd*math.sin(wd*v)) for v in t]
        x1=[k*sum(dp((i+.5)*dt)*(step[n-i]+step[n-i-1])/2*dt for i in range(n)) for n in range(len(t))]; y=[p_+q_ for p_,q_ in zip(y,x1)]; y1=y1 or k
    print('from 20 modes: foot moves %.3f mm; the first mode alone carries %.0f %% of the movement under weight'%(max(map(abs,y)),100*y1/abs(st)))
    print('load from the start: %.3f times the weight at rest (one mode, by hand %.3f)'%(max(map(abs,u))/abs(st),1+math.exp(-math.pi*Z)),'| half sine %g g %g ms: foot moves %.3f mm = %.1f times the weight at rest; one mode, by hand %.1f g'%(g,T*1e3,max(map(abs,x)),max(map(abs,x))/abs(st),half_sine(27.43,g,T)))
if __name__=='__main__':
    for a in sys.argv[1:] or ['sizes']: globals()[a]()
