"""Keyway in a plain shaft in torsion, the proportions Jordaan gives for Fessler's specimen (d 48: b 12, t 4, r 1). Largest principal stress over nominal shear.
Each argument is one case: depth, element size at the edge, bottom radius, Poisson's ratio, for example 4,1,1,.3"""
import sys,os,json,math,subprocess; sys.path.insert(0,'..'); from fc import run; from mesh_nodes import deck
SC=os.environ.get('SC','solidcraft-cli'); H=os.getcwd() # SC: SolidCraft's command line tool, which builds the bar
d=48.
def part(name,depth=4.,L=152.,lk=70.,b=12.,r=1.):
    c=[{"command":"solid.cylinder","params":{"base":[-L/2,0,0],"axis":"X","radius":d/2,"height":L,"body_name":"Shaft"}},
     {"command":"sketch.create","params":{"plane":{"origin":[0,0,d/2-depth],"x_dir":[1,0,0],"y_dir":[0,1,0]},"name":"Key"}},
     {"command":"sketch.slot.center_to_center","params":{"p0":[-(lk-b)/2,0],"p1":[(lk-b)/2,0],"width":b}},{"command":"sketch.finish","params":{}},
     {"command":"solid.extrude","params":{"sketch":"Key","distance":20,"operation":"cut","targets":["Shaft"]}}]
    if r: c.append({"command":"solid.fillet","params":{"edges":[[0,b/2,d/2-depth]],"radius":r,"tangent_chain":True}})
    json.dump({"commands":c},open(name+'.json','w')); x=subprocess.run([SC,'run',name+'.json','--out',name+'.step','--quiet'],capture_output=True,text=True); assert x.returncode==0,x.stderr[-500:]
def principal(s):
    x,y,z,a,b,c=s; m=(x+y+z)/3; q=math.sqrt(((x-m)**2+(y-m)**2+(z-m)**2+2*(a*a+b*b+c*c))/6) or 1e-30
    X,Y,Z=x-m,y-m,z-m; r=(X*(Y*Z-c*c)-a*(a*Z-c*b)+b*(a*c-Y*b))/2/q**3; f=math.acos(max(-1,min(1,r)))/3
    return m+2*q*math.cos(f),m+2*q*math.cos(f+2*math.pi/3)
def solve(name,size,edge,depth=4.,lk=70.,b=12.,L=152.,ball=3.,nu=.3):
    R=(lk-b)/2; C=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":H+'/'+name+'.step'}),("mesh.size.growth",{"rate":.4})]
    if edge: 
        # a ball round the place on the edge at 50 degrees, at the +x end
        a=math.radians(50)
        for i,s in enumerate((1,-1)): y=s*b/2*math.sin(a); C.append(("mesh.size.set",{"name":"edge%d"%i,"size":edge,"sphere":{"center":[R+b/2*math.cos(a),y,math.sqrt(d*d/4-y*y)],"radius":ball}}))
    C+=[("mesh.tet.generate",{"size":size,"order":"quadratic"}),("model.set.create",{"name":"all","geometry":[{"body":"Shaft"}]}),("model.material.create",{"name":"m","elastic":{"type":"isotropic","young":210000,"poisson":nu}}),("model.section.create",{"name":"s","set":"all","material":"m","kind":{"type":"solid"}})]
    p=H+'/%s.inp'%name; run(C+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":[],"loads":[]}),("deck.write",{"format":"abaqus","path":p,"units":"mm-t-s-N-MPa"})]); n,_=deck(p); os.remove(p)
    S=lambda k,f:C.append(("model.set.create",{"name":k,"nodes":[i for i,q in n.items() if f(q)]}))
    S('A',lambda q:q[0]<-L/2+.01); S('B',lambda q:q[0]>L/2-.01); S('far',lambda q:abs(q[0]-R-b/2-20)<4 and math.hypot(q[1],q[2])>d/2-.01); S('near',lambda q:q[0]>R-.01 and q[0]<R+b/2+.4 and q[2]>d/2-depth-.01 and abs(q[1])<b/2+.4)
    T=1e5; t0=16*T/math.pi/d**3
    C+=[("model.boundary_condition.create",{"name":"f","type":"fixed","target":{"set":"A"}}),("model.reference_point.create",{"name":"P","xyz":[L/2,0,0],"label":9000001}),("model.coupling.create",{"name":"k","reference_point":"P","set":"B","kind":"distributing"}),("model.load.create",{"name":"t","type":"moment","target":{"reference_point":"P"},"vector":[T,0,0]}),("model.step.create",{"name":"T","procedure":{"type":"static"},"boundary_conditions":["f"],"loads":["t"]}),("solve.static",{"step":"T","max_factor_entries":1200000000}),("solve.probe",{"step":"T","set":"far"}),("solve.probe",{"step":"T","set":"near"})]
    r=run(C); st={q['node']:q['stress'] for q in r[-1]['nodes']}; out=[]
    for i,s in st.items():
        x,y,z=n[i]; a=math.degrees(math.atan2(y,x-R)); rr=math.hypot(x-R,y); wall=abs(rr-b/2)<.02; top=d/2-math.sqrt(max(0,0)) ; surf=abs(math.hypot(y,z)-d/2)<.01
        p=principal(s); out.append((max(p[0],-p[1])/t0,a,rr,z,wall,surf,p[0]/t0,p[1]/t0))
    v=[principal(q['stress'])[0]/t0 for q in r[-2]['nodes']]; print('  plain shaft 20 mm away: %.3f to %.3f'%(min(v),max(v)))
    return r[-3]['dofs'],out
def report(tag,dofs,o):
    e=sorted((v for v in o if v[4] and v[5]),reverse=True); w=sorted((v for v in o if v[4] and not v[5]),reverse=True); f=sorted((v for v in o if not v[4] and v[2]<5.98),reverse=True)
    g=lambda v:'%.3f at %.0f deg, z %.2f'%(v[0],v[1],v[3])
    print(tag,dofs,'unknowns | edge',' / '.join(map(g,e[:3])),'| wall',g(w[0]) if w else '','| bottom fillet',g(f[0]) if f else '',flush=True)
if __name__=='__main__':
    for a in sys.argv[1:]:
        depth,edge,r,nu=map(float,a.split(',')); nm='k'+a.replace(',','_').replace('.','p'); part(nm,depth=depth,r=r); D,o=solve(nm,10,edge,depth=depth,ball=2.,nu=nu); report('depth %.2f, radius %.1f, edge %.2f, Poisson %.2f:'%(depth,r,edge,nu),D,o)
        print('  wall by depth below the edge (45 to 60 deg)',{k:round(max(v[0] for v in o if v[4] and 45<abs(v[1])<60 and k-.25<=math.sqrt(d*d/4-(b0*math.sin(math.radians(v[1])))**2)-v[3]<k+.25),2) for b0 in (6.,) for k in (0,.5,1,1.5,2,2.5) if any(v[4] and 45<abs(v[1])<60 and k-.25<=math.sqrt(d*d/4-(b0*math.sin(math.radians(v[1])))**2)-v[3]<k+.25 for v in o)})
        e=sorted((v for v in o if v[4] and v[5]),key=lambda v:v[1]); c={}
        for v in e: c.setdefault(round(abs(v[1])/10)*10,[]).append(v[0])
        print('  along the edge',{k:round(sum(x)/len(x),2) for k,x in sorted(c.items())},flush=True)
