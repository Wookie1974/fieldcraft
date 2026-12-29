"""Statics on the section x = 0 (through the nozzle's axis): the gauges' own forces against the load of the test."""
from v import *
import v as V
d=[.125,.25,.375,.5,.625,1,1.5,2,3,4,6,12.96]; N_=None
# from the page images of ORNL-4553, tables A.8, A.10 and A.12, lines 90 and 270 of the cylinder; starred rosettes (rejected by the report) left out
SH={'I90':[1880,2203,2735,2678,N_,1792,924,310,165,374,551,N_],'O90':[-1038,-988,-1380,-1551,-1671,-1994,-1925,-1583,-924,-595,N_,N_],
    'I270':[2254,2830,2957,2798,2539,1861,867,329,253,443,595,564],'O270':[-722,N_,-1526,-1709,-1830,-2045,-1963,-1564,-924,-627,-608,N_]}
MZ={'I90':[-4511,-4056,-3379,-3097,-2790,-2377,-1678,-1118,-455,-42,452,N_],'O90':[-5578,-4521,-3879,-3169,-2492,-1307,-643,-347,-288,-217,-52,N_],
    'I270':[-4377,-3673,-3363,-3052,-2853,-2555,-1885,-1358,-643,-271,351,1421],'O270':[-5156,N_,-3638,-2872,-2234,-1258,-593,-436,-372,-322,N_,N_]}
FY={'I90':[-20450,-18510,-15750,-14540,-13450,N_,-8132,-5591,-2790,-997,1256,N_],'O90':[-25210,-21070,-17930,-14730,-11940,-6363,-3240,-2181,-1712,-1493,N_,N_],
    'I270':[-20140,-17030,-15550,-14450,-13620,-11170,-8531,-6281,-3116,-1458,1227,5982],'O270':[-23610,N_,-16740,-13280,-10700,-6143,-3257,-2215,-1746,N_,N_,N_]}
def mean(tab,side,sign_in):
    """membrane stress at each gauge distance: outside and inside averaged (inside alone at the bottom)"""
    out=[]
    for i,x in enumerate(d):
        o,n=tab['O'+side][i],tab['I'+side][i]
        if o is None and n is None: continue
        if (o is None or n is None) and x<12: 
            continue
        n=None if n is None else sign_in*n
        out.append((x,(o+n)/2 if o is not None and n is not None else n if o is None else o))
    return out
def integ(p,f,a=0.,b=12.96,n=4000):
    from bisect import bisect
    X=[q[0] for q in p]
    def val(x):
        i=min(max(1,bisect(X,x)),len(p)-1); (x0,y0),(x1,y1)=p[i-1],p[i]; 
        if x<X[0]: return y0+(x-x0)*(y1-y0)/(x1-x0)
        if x>X[-1]: return p[-1][1]
        return y0+(x-x0)*(y1-y0)/(x1-x0)
    h=(b-a)/n; return sum(val(a+(i+.5)*h)*f(a+(i+.5)*h) for i in range(n))*h
s0=R*math.asin(r/R); th=lambda x:(s0+x)/R
def fe(nphi=96,n1=6):
    m,J,nrm,yj=mesh(nphi,n1); orient(m); m.write('sec.inp'); c=[("deck.read",{"format":"abaqus","units":"in-lbf-s-psi","path":os.path.abspath('sec.inp')}),("model.units",{"system":"in-lbf-s-psi"}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":30e6,"poisson":.3}})]
    for q,t_ in (('cyl',T),('noz',t)): c+=[("model.set.create",{"name":"e"+q,"elements":m.sets[q]}),("model.section.create",{"name":q,"set":"e"+q,"material":"St","kind":{"type":"shell","thickness":t_}})]
    S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]})); e=1e-6
    S('fix',lambda p:abs(p[0]+19.5)<e); S('cend',lambda p:abs(p[0]-19.5)<e); S('nend',lambda p:abs(p[1]-19.5)<e)
    c+=[("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}),("model.reference_point.create",{"name":"RP","xyz":[21.,0,0]}),("model.coupling.create",{"name":"c","reference_point":"RP","set":"cend","kind":"kinematic"}),("model.reference_point.create",{"name":"RN","xyz":[0,21.,0]}),("model.coupling.create",{"name":"n","reference_point":"RN","set":"nend","kind":"kinematic"})]
    on=[i+1 for i,p in enumerate(m.xyz) if abs(p[0])<1e-5]; el={l:n for els in m.el.values() for l,n in els}; prt={l:part for (k,part),els in m.el.items() for l,n in els}; near={}
    for l,n in el.items():
        for i in n: near.setdefault(i,[]).append(l)
    pe=sorted({l for i in on for l in near[i]}); out={}
    for q,ty,v in (('MXC','moment',[20000,0,0]),('MZC','moment',[0,0,20000]),('FYC','force',[0,2000,0])):
        c+=[("model.load.create",{"name":q,"type":ty,"target":{"reference_point":"RP"},"vector":v}),("model.step.create",{"name":q,"procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":[q]}),("solve.static",{"step":q}),("solve.probe",{"step":q,"nodes":[1],"elements":pe})]
    res=[x for x,(k,_) in zip(run(c,'sec.json'),c) if k=='solve.probe']
    for q,x in zip(('MXC','MZC','FYC'),res):
        E={z['element']:z for z in x['elements']}; C=[];Nz=[]
        for i in on:
            for part,store in (('cyl',C),('noz',Nz)):
                ls=[l for l in near[i] if prt[l]==part]
                if not ls: continue
                g=[sum(E[l]['middle'][el[l].index(i)][k] for l in ls)/len(ls) for k in range(6)]; p=m.xyz[i-1]
                if part=='cyl':
                    a=math.atan2(p[2],p[1]); C.append((a,g[0],g[3]*(-math.sin(a))+g[4]*math.cos(a)))   # sigma_x, tau_x,theta
                else: Nz.append((p[1],p[2],g[0],g[3],g[5]))
        out[q]=(sorted(C),sorted(Nz))
    return out,len(m.xyz)
def total(C,Nz):
    """torque about x, moment about z and axial force of the FE membrane stresses on the section"""
    Tq=Mz=Nx=0
    for sg in (1,-1):
        P=sorted((abs(a),s,ta) for a,s,ta in C if a*sg>1e-9 or abs(a)>math.pi-1e-6)  # the bottom node belongs to both halves
        for (a,s,q),(b,s2,q2) in zip(P,P[1:]): 
            ds=(b-a)*R*T; am=(a+b)/2; Tq+=(q+q2)/2*R*ds; Mz-=(s+s2)/2*R*math.cos(am)*ds; Nx+=(s+s2)/2*ds
        Q=[z for z in Nz if z[1]*sg>0]
        for u,w in zip(Q,Q[1:]):
            dA=(w[0]-u[0])*t; Tq+=-(u[3]+w[3])/2*u[1]*dA; Mz-=(u[2]+w[2])/2*(u[0]+w[0])/2*dA; Nx+=(u[2]+w[2])/2*dA
    return Tq,Mz,Nx
if __name__=="__main__":
    F,n=fe(); print('FE nodes',n)
    for q in F: print(q,'FieldCraft section: torque %.0f, moment about z %.0f, axial %.1f'%total(*F[q]))
    for side in ('90','270'):
        a=integ(mean(SH,side,-1),lambda x:R*T); print('MXC gauges line',side,'torque of both halves if alike %.0f'%(2*abs(a*R)/R))
    A=sum(abs(integ(mean(SH,s,-1),lambda x:R*T)) for s in('90','270')); print('MXC: torque in the cylinder wall from the gauges %.0f of 20000 stated'%A)
    for nm,tab,want in (('MZC',MZ,20000),('FYC',FY,42000)):
        M=0;Nx=0
        for s in ('90','270'):
            p=mean(tab,s,1)
            if s=='90': p.append((12.96,tab['I270'][-1]))
            M-=integ(p,lambda x:R*math.cos(th(x))*T); Nx+=integ(p,lambda x:T)
        print(nm,'moment in the cylinder wall from the gauges %.0f of %d stated; axial %.0f'%(M,want,Nx))
    for q in F:
        C=F[q][0]; P=sorted((abs(a)*R-s0,s,ta) for a,s,ta in C if a>0); k=2 if q=='MXC' else 1
        tb={'MXC':SH,'MZC':MZ,'FYC':FY}[q]; g=mean(tb,'270',-1 if q=='MXC' else 1)
        for x,y in g:
            z=min(P,key=lambda w:abs(w[0]-x)); print(' ',q,x,'gauges %.0f'%y,'FieldCraft at %.2f: %.0f'%(z[0],z[k]),'ratio %.2f'%(abs(y)/max(1,abs(z[k]))))
    FX={'I90':[N_,4755,4041,3774,3483,2897,2226,1825,1521,1475,1520,N_],'O90':[5325,4429,3837,3288,2774,1722,1204,1190,1393,1639,N_,N_],
        'I270':[5753,4924,4515,4106,3868,3911,3308,2867,2392,2243,2276,2082],'O270':[5278,N_,3912,3222,2843,1913,1686,1614,1786,1915,N_,N_]}
    Nx=0
    for s in ('90','270'):
        p=mean(FX,s,1)
        if s=='90': p.append((12.96,FX['I270'][-1]))
        Nx+=integ(p,lambda x:T)
    print('FXC axial force in the cylinder wall from the gauges %.0f of 5000 stated'%Nx)
