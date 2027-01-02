"""The motor bracket in solids: FC=path/to/fieldcraft-cli python3 job.py PART.step SIZE ROUNDING_SIZE [bolts|floor] [rigid|soft]
bolts: only the four seats of the bolt heads hold; floor: the underside cannot move up or down either. rigid, soft: how the motor's flange holds its seat"""
import sys,os,math,time; HERE=os.path.dirname(os.path.abspath(__file__)); W=os.environ.get('WE',HERE+'/..'); sys.path[:0]=[HERE,W,W+'/job-shaft']
from fc import run; from mesh_nodes import deck; from hand import *
F=lambda *i:[{"body":"Bracket","face":"F1:face:%d"%k} for k in i]
# the faces by what they are
ROLE={'bracket':dict(rounding=(0,),seat=(6,),bore=(17,),shoulder=(16,),under=(14,),bolts=(19,22,25,28)),'better':dict(rounding=(6,8,9),seat=(14,),bore=(17,),shoulder=(16,),under=(11,),bolts=(19,22,25,28),rim=(0,))}
vm=lambda s:math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2))
def model(part,size,fine,hold='bolts',motor='rigid'):
    T=12. if part=='bracket' else 20.; r=ROLE[part]; I=MM/1000*(3*(DM/2)**2+LM**2)/12; J=MM/1000*(DM/2)**2/2
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":HERE+'/'+part+'.step'}),("mesh.size.set",{"name":"rounding","size":fine,"faces":F(*r['rounding'])}),("mesh.tet.generate",{"size":size,"order":"quadratic","curvature_angle":float(os.environ.get("CURV","22.5"))})]
    c+=[("model.set.create",{"name":k,"geometry":F(*v)}) for k,v in r.items()]+[("model.set.create",{"name":"b%d"%i,"geometry":F(k)}) for i,k in enumerate(r['bolts'])]+[("model.set.create",{"name":"all","geometry":[{"body":"Bracket"}]})]
    c+=[("model.material.create",{"name":"Al6061-T6","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":RHO}),("model.section.create",{"name":"all","set":"all","material":"Al6061-T6","kind":{"type":"solid"}}),
        ("model.reference_point.create",{"name":"motor","xyz":[0,T+1+CG,ZA]}),("model.coupling.create",{"name":"motor","reference_point":"motor","set":"seat","kind":"kinematic" if motor=='rigid' else "distributing"}),
        ("model.mass.create",{"name":"motor","target":{"reference_point":"motor"},"mass":MM/1000,"inertia":[I,J,I,0,0,0]}),
        ("model.boundary_condition.create",{"name":"bolts","type":"fixed","target":{"set":"bolts"}})]
    bc=["bolts"]
    if hold=='floor': c.append(("model.boundary_condition.create",{"name":"floor","type":"displacement","target":{"set":"under"},"values":[None,None,0,None,None,None]})); bc.append("floor")
    c+=[("model.load.create",{"name":"belt","type":"bearing_load","set":"bore","origin":[0,0,ZA],"axis":[0,1,0],"force":[RAD,0,0]}),("model.load.create",{"name":"thrust","type":"force","target":{"set":"shoulder"},"vector":[0,-THR,0]}),
        ("model.load.create",{"name":"torque","type":"moment","target":{"reference_point":"motor"},"vector":[0,TOR,0]}),("model.load.create",{"name":"weight","type":"gravity","acceleration":[0,0,-G*1000]})]
    return c,bc
MFE=int(float(os.environ.get('MFE','4e8')))
LOADS=('belt','thrust','torque','weight')
def solve(part,size,fine,hold='bolts',motor='rigid',extra=()):
    c,bc=model(part,size,fine,hold,motor); t=time.time(); p='/tmp/_mb%d.inp'%os.getpid()
    f=os.environ.get('SAVE_MESH'); run(c+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":bc,"loads":[]}),("deck.write",{"format":"abaqus","path":p,"units":"mm-t-s-N-MPa"})]); n,s=deck(p); os.remove(p)
    L=sorted(k for k in n if k in set(s['all'])); parts=[L[i:i+9000] for i in range(0,len(L),9000)]
    for l in LOADS: c+=[("model.step.create",{"name":l,"procedure":{"type":"static"},"boundary_conditions":bc,"loads":[l]}),("solve.static",{"step":l,"max_factor_entries":MFE}),("results.reactions",{"step":l,"sets":["bolts","b0","b1","b2","b3"],"about":[0,0,0]})]+[("solve.probe",{"step":l,"nodes":q}) for q in parts]
    c+=[("model.step.create",{"name":"own","procedure":{"type":"frequency","modes":4},"boundary_conditions":bc,"loads":[]}),("solve.frequency",{"step":"own","max_factor_entries":MFE})]; t1=time.time(); r=run(c,threads=8); t2=time.time(); m=len(parts)+3; b=len(c)-2-4*m; out={}
    for i,l in enumerate(LOADS):
        q=r[b+i*m:b+(i+1)*m]; out[l]=dict(st=q[1],re=q[2],S={x['node']:x['stress'] for y in q[3:] for x in y['nodes']},U={x['node']:x['displacement'] for y in q[3:] for x in y['nodes']})
    return n,s,out,[x['frequency'] for x in r[-1]['modes']],(t1-t,t2-t1),r
def mix(o,w,key='S'): ks=list(w); return {k:[sum(w[l]*o[l][key][k][i] for l in ks) for i in range(len(v))] for k,v in o[ks[0]][key].items()}
FWD={'belt':1,'thrust':1,'torque':1,'weight':1}; REV={'belt':1,'thrust':-1,'torque':-1,'weight':1}
if __name__=='__main__':
    part=sys.argv[1].replace('.step',''); size,fine=map(float,sys.argv[2:4]); hold=(sys.argv[4:]+['bolts'])[0]; motor=(sys.argv[5:]+['rigid'])[0]
    n,s,o,f,t,r=solve(part,size,fine,hold,motor); R=set(s['rounding']); near=lambda k:min(math.hypot(n[k][0]-x,n[k][1]-y) for x in (-65,65) for y in (40,110))<12
    import resource; print('memory %.1f GB'%(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss/1e6)); print('%s %g/%g %s %s: %d nodes; meshing %.0f s, solving %.0f s; frequencies %s Hz'%(part,size,fine,hold,motor,len(s['all']),*t,[round(x,1) for x in f])); print('  warnings',set(w[:200] for l in LOADS for w in o[l]['st']['warnings']))
    for l in LOADS: print('  %-7s reaction %s, moment about the corner %s; moves %.4f mm'%(l,[round(x,1) for x in o[l]['re']['total']['force']],[round(x) for x in o[l]['re']['total']['moment']],o[l]['st']['max_displacement']['value']))
    for nm,w in (('forward',FWD),('reverse',REV)):
        S=mix(o,w); a=max((k for k in S if k in R),key=lambda k:vm(S[k])); b=max((k for k in S if not near(k)),key=lambda k:vm(S[k])); c=max(S,key=lambda k:vm(S[k])); g=lambda k:'%.1f MPa at %s'%(vm(S[k]),[round(x,1) for x in n[k]])
        U=mix(o,w,'U'); u=max(U,key=lambda k:math.hypot(*U[k])); print('  %s: rounding %s; away from bolts %s; anywhere %s; moves %.3f mm'%(nm,g(a),g(b),g(c),math.hypot(*U[u])))
        print('     bolts, force of the part on each seat (x, y, z):',[[round(-sum(w[l]*o[l]['re']['sets'][i]['force'][j] for l in w)) for j in range(3)] for i in (1,2,3,4)])
    A=mix(o,{'thrust':1,'torque':1}); M=mix(o,{'belt':1,'weight':1}); best=lambda P:max((k for k in A if P(k)),key=lambda k:vm(A[k]))
    for nm,P in (('rounding',lambda k:k in R),('edge of the seat',lambda k:abs(math.hypot(n[k][0],n[k][2]-ZA)-55.5)<1.1),('further up, away from the seat',lambda k:k not in R and not near(k) and math.hypot(n[k][0],n[k][2]-ZA)>58 and n[k][2]>16.1),('elsewhere, away from bolts',lambda k:k not in R and not near(k))): k=best(P); print('  swing %s: amplitude %.1f MPa at %s, steady %.1f MPa; stress %s'%(nm,vm(A[k]),[round(x,1) for x in n[k]],vm(M[k]),[round(x,1) for x in A[k]]))
    th=o['thrust']['S']; mid=[k for k in R if abs(n[k][0])<6]; print('  thrust alone, rounding in the middle: largest principal about %.1f MPa'%max(max(th[k][:3]) for k in mid))
    # bending stress in the plate above the rounding, as the hand calculation has it
    for z in (28.,40.): q=[k for k in s['all'] if abs(n[k][0])<30 and abs(n[k][2]-z)<1.5 and abs(n[k][1]-(12 if part=='bracket' else 20))<1e-3]; T=12. if part=='bracket' else 20.; q and print('  thrust alone, face at z %g: %.1f MPa; by hand %.1f'%(z,sum(th[k][2] for k in q)/len(q),THR*(ZA-sum(n[k][2] for k in q)/len(q))/(B*T*T/6)))
