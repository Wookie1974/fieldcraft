"""The tank as a job: `check` (against formulas, and finer meshes), `full` (water), `wind` (stress and buckling, thickness and top ring), `traps`. Each prints its table."""
from model import *
def full_hand(t=T):
    """a long thin cylinder with a clamped foot, full of water (Timoshenko and Woinowsky-Krieger, Theory of Plates and Shells, art. 116-117)"""
    b=(3*(1-NU**2))**.25/math.sqrt(R*t); g=RHOW*G; hoop=lambda x:g*R/t*(H-x-math.exp(-b*x)*(H*math.cos(b*x)+(H-1/b)*math.sin(b*x))); M0=(1-1/(b*H))*g*R*H*t/math.sqrt(12*(1-NU**2)); x=max((i*2. for i in range(1,2000)),key=hoop); return hoop(x),x,6*M0/t**2,1/b
def pcr(C,t=T): w=H/math.sqrt(R*t); return .92*E*C/w*(t/R)*t/R,w               # uniform outside pressure, EN 1993-1-6 (2007), eq. D.21, as quoted by Jaaskelainen, LUT University
def hoop_stress(b,step='Full'):
    r=b.solve([("solve.static",{"step":step}),("solve.probe",{"step":step,"elements":b.col[0]+b.col[b.n//4]})]); return r
def water(label='',**k):
    b=Tank(**k); b.water(); b.step('Full',{"type":"static"}); r=b.solve([("solve.static",{"step":'Full'}),("solve.probe",{"step":'Full',"elements":b.col[0]})]); s,p=r; el=p['elements']; vm=lambda q:math.sqrt(q[0]**2-q[0]*q[1]+q[1]**2+3*q[3]**2+(q[2]*(q[2]-q[0]-q[1])))
    mid=max(vm(n) for e in el for n in (e.get('middle') or e['top'])); foot=el[0]; side=lambda k_:max(vm(n) for e in el[:1] for n in e[k_]); up=max(vm(n) for e in el for k_ in ('top','bottom') for n in e[k_])
    print('%-34s %6d nodes: largest shown %.1f MPa; both faces %.1f; middle surface %.1f; foot outside %.1f, inside %.1f'%(label,len(b.m.xyz),s['max_von_mises']['value'],up,mid,side('top'),side('bottom')),s['warnings'],flush=True); return b,r
def buckle(label='',load='uniform',p=1e-3,modes=3,show=True,q=Q,inner=IN,**k):
    b=Tank(**k); b.uniform(p) if load=='uniform' else b.wind(q,inner); b.step('B',{"type":"buckle","modes":modes}); r=b.solve([("solve.buckle",{"step":'B'}),*[("solve.probe",{"step":'B',"mode":1,"nodes":[i+1 for i,x in enumerate(b.m.xyz) if abs(x[2]-(b.z[len(b.z)//2] if load=='uniform' and k.get('ring') else H))<1e-6 and abs(math.hypot(x[0],x[1])-R)<1e-6]})]]); v=[m['load_factor'] for m in r[0]['modes']]
    z=[(math.atan2(b.m.xyz[n['node']-1][1],b.m.xyz[n['node']-1][0]),sum(a*c for a,c in zip(n['shape'],[b.m.xyz[n['node']-1][0]/R,b.m.xyz[n['node']-1][1]/R]))) for n in r[1]['nodes']]; z.sort(); waves=sum((a[1]>0)!=(c[1]>0) for a,c in zip(z,z[1:]+z[:1]))/2; top=max(z,key=lambda w:abs(w[1]))
    if show: print('%-40s load factors %s; %g waves round, largest at %.0f degrees'%(label,' '.join('%.3f'%x for x in v),waves,math.degrees(abs(top[0]))),r[0]['warnings'],flush=True)
    return v[0]
def check():
    h=full_hand(); print('full, by hand: hoop %.1f MPa at %.0f mm, bending at the foot %.1f MPa, decays over %.0f mm'%h)
    for l,k in (('coarse',dict(n=90,m=18,base=200.)),('as used',{}),('fine',dict(n=360,m=72,base=30.))): water(l,**k)
    for C,ring,l in ((.6,False,'free top'),(1.25,True,'ring at the top')):
        p,w=pcr(C); print('uniform outside pressure, %s, by formula: %.2f kN/m2 (omega %.1f)'%(l,p*1e6/1e3,w))
        for m,k in (('coarse',dict(n=90,m=18)),('as used',{}),('fine',dict(n=360,m=72))): v=buckle('  '+m,ring=ring,**k)
def wind():
    for l,k in (('no ring, 6 mm',{}),('fine mesh',dict(n=360,m=72)),('no ring, 8 mm',dict(t=8.)),('ring, 6 mm',dict(ring=True)),('ring, 5 mm',dict(ring=True,t=5.)),('ring, fine mesh',dict(ring=True,n=360,m=72))): buckle('wind, '+l,'wind',**k)
    buckle('wind, no suction inside, no ring','wind',inner=0.)
def blow():
    """stress and pull at the foot in the wind, 1.0 kN/m2, tank empty, own weight left out"""
    d=2*R/H; C={1:.28+.04*d,2:1.04-.2*d,3:.36-.05*d,4:-(.14-.05*d)}; F=Q*H*R*math.pi*C[1]; n1=F*H/2/(math.pi*R*R); up=Q*H*H/2/R*sum(k*k*c for k,c in C.items())
    print('by hand: push %.1f kN; pull at the foot %.1f N/mm as one stiff tube, %.1f N/mm by membrane theory of the shell; own weight %.1f N/mm'%(F/1e3,n1,up,7.85e-9*G*T*H))
    for l,k in (('no ring',{}),('no ring, fine mesh',dict(n=360,m=72,base=30.)),('ring',dict(ring=True))):
        b=Tank(**k); b.wind(); b.step('Wind',{"type":"static"}); foot=[i+1 for i,x in enumerate(b.m.xyz) if abs(x[2])<1e-6]; rim=[i+1 for i,x in enumerate(b.m.xyz) if abs(x[2]-H)<1e-6 and abs(math.hypot(x[0],x[1])-R)<1e-6]
        r=b.solve([("solve.static",{"step":"Wind"}),("results.reactions",{"step":"Wind","sets":["foot"]}),("solve.probe",{"step":"Wind","nodes":foot}),("solve.probe",{"step":"Wind","nodes":rim})]); w=2*math.pi*R/len(foot); pull=max(-n['reaction'][2]/w for n in r[2]['nodes']); push=max(n['reaction'][2]/w for n in r[2]['nodes'])
        print('%-20s push %.1f kN, pull at the foot %.1f N/mm, press %.1f; rim moves %.1f mm; largest stress shown %.1f MPa'%(l,abs(r[1]['sets'][0]['force'][0])/1e3,pull,push,max(math.hypot(*n['displacement'][:2]) for n in r[3]['nodes']),r[0]['max_von_mises']['value']),r[0]['warnings'],flush=True)
def foot():
    """how fine the lowest elements have to be for the bending at the foot"""
    h=full_hand()[2]; print('by hand: %.1f MPa across the bend, von Mises %.1f'%(h,h*math.sqrt(1-NU+NU*NU)))
    for b in (200.,60.,30.,15.,8.): water('lowest element %g mm'%b,base=b)
def traps():
    buckle('right','wind',n=360,m=72); buckle('elements of about 0.9 m','wind',n=36,m=9,base=900.); buckle('suction inside forgotten','wind',inner=0.)
    for side in (True,False):
        b=Tank(); b.pressure('p',[e for c in b.col for e in c],RHOW*G*H/2,inside=side); b.step('P',{"type":"static"}); r=b.solve([("solve.static",{"step":"P"})])[0]; print('water pressure from the %s: largest stress %.1f MPa'%('inside' if side else 'outside, a wrong side of the shell',r['max_von_mises']['value']),r['warnings'],flush=True)
def other():
    """the same with a published wind distribution"""
    for l,k in (('no ring',{}),('ring',dict(ring=True))):
        v=[]
        for f in (cp,greiner):
            b=Tank(n=360,m=72,**k); b.wind(cp=f); b.step('B',{"type":"buckle","modes":1}); v.append(b.solve([("solve.buckle",{"step":'B'})])[0]['modes'][0]['load_factor'])
        print('%s: load factor %.2f with the annex as we know it, %.2f with Greiner\'s'%(l,*v),flush=True)
    for f,n in ((cp,'annex'),(greiner,'Greiner')):
        b=Tank(); b.wind(cp=f); b.step('W',{"type":"static"}); foot=[i+1 for i,x in enumerate(b.m.xyz) if abs(x[2])<1e-6]; r=b.solve([("solve.static",{"step":"W"}),("solve.probe",{"step":"W","nodes":foot})]); print('%s: pull at the foot %.1f N/mm'%(n,max(-q['reaction'][2] for q in r[1]['nodes'])/(2*math.pi*R/len(foot))))
if __name__=='__main__':
    for a in sys.argv[1:] or ['check','foot','blow','wind']: globals()[a]()
