"""The shaft in tet10 solids: bending, torsion, deflection, critical speed, and the keyway"""
import sys,os,math,json; sys.path.insert(0,'..'); from fc import run
from hand import *
from mesh_nodes import deck
POINT=9000001 # labels of the reference points
HERE=os.path.dirname(os.path.abspath(__file__))
face=lambda *i:[{"body":"Shaft","face":"F1:face:%d"%k} for k in i]
def mesh(size,fillet,key):
    # finer in the shoulder fillets and in the keyway's bottom fillet and end walls
    return [("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":HERE+"/shaft.step"}),
      ("mesh.size.set",{"name":"shoulders","size":fillet,"faces":face(13,16)}),("mesh.size.set",{"name":"key","size":key,"faces":face(1,3)}),("mesh.size.set",{"name":"key_side","size":2*key,"faces":face(0,2,4,6)}),
      ("mesh.size.growth",{"rate":.5}),("mesh.tet.generate",{"size":size,"order":"quadratic"}),("model.set.create",{"name":"all","geometry":[{"body":"Shaft"}]}),
      ("model.material.create",{"name":"C45","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":RHO}),("model.material.strength",{"name":"C45","yield":FY,"ultimate":FU}),
      ("model.section.create",{"name":"s","set":"all","material":"C45","kind":{"type":"solid"}})]
def nodes(c):
    p=HERE+"/m.inp"; r=run(c+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":[],"loads":[]}),("deck.write",{"format":"abaqus","path":p,"units":"mm-t-s-N-MPa"})]); n,_=deck(p); os.remove(p); return n
def model(c,n):
    rad=lambda p:math.hypot(p[1],p[2]); S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[k for k,p in n.items() if f(p)]}))
    S('belt',lambda p:p[0]<XP+.01); S('seatA',lambda p:abs(p[0]-XA)<=10 and rad(p)>D1/2-.01); S('seatB',lambda p:abs(p[0]-XB)<=10.01 and rad(p)>D1/2-.01); S('gear',lambda p:abs(p[0]-XG)<=10 and rad(p)>D2/2-.01)
    S('left',lambda p:XL-R-3<p[0]<XL and D1/2-.01<rad(p)<D1/2+R); S('right',lambda p:XR<p[0]<XR+R+3 and D1/2-.01<rad(p)<D1/2+R)
    keyed=lambda p:p[2]>D1/2-4.01 and abs(p[1])<6.01 and rad(p)<D1/2+.01
    S('bottom',lambda p:keyed(p) and -91<p[0]<-19 and p[2]<D1/2-3+.01); S('wall',lambda p:keyed(p) and (p[0]>-26 and p[0]<-19.9 or p[0]<-84 and p[0]>-90.1) and p[2]>D1/2-2.9 and abs(math.hypot(p[0]+(26 if p[0]>-50 else 84),p[1])-6)<.05)
    for i,(name,x) in enumerate((('belt',XP),('seatA',XA),('gear',XG),('seatB',XB))):
        c+=[("model.reference_point.create",{"name":'P'+name,"xyz":[x,0,0],"label":POINT+i}),("model.coupling.create",{"name":name,"reference_point":'P'+name,"set":name,"kind":"distributing"})]
    B=lambda name,p,v:c.append(("model.boundary_condition.create",{"name":name,"type":"displacement","target":{"reference_point":p},"values":v}))
    B('A','PseatA',[0,0,0,None,None,None]); B('B','PseatB',[None,0,0,None,None,None]); B('G','Pgear',[None,None,None,0,None,None])
    L=lambda name,t,p,v:c.append(("model.load.create",{"name":name,"type":t,"target":{"reference_point":p},"vector":v}))
    for d,k in (('z',2),('y',1)):
        v=lambda f:[0,-f,0] if k==1 else [0,0,-f]
        L('belt_'+d,'force','Pbelt',v(P)); L('gear_'+d,'force','Pgear',v(F))
        c.append(("model.step.create",{"name":"Bend_"+d,"procedure":{"type":"static"},"boundary_conditions":["A","B","G"],"loads":["belt_"+d,"gear_"+d]}))
    L('torque','moment','Pbelt',[T,0,0]); c.append(("model.step.create",{"name":"Torque","procedure":{"type":"static"},"boundary_conditions":["A","B","G"],"loads":["torque"]}))
    c+=[("model.mass.create",{"name":"pulley","target":{"reference_point":"Pbelt"},"mass":MP}),("model.mass.create",{"name":"gear","target":{"reference_point":"Pgear"},"mass":MG}),
        ("model.step.create",{"name":"Modes","procedure":{"type":"frequency","modes":4},"boundary_conditions":["A","B","G"]})]
    return c
def principal(s):
    x,y,z,a,b,c=s; m=(x+y+z)/3; q=math.sqrt(((x-m)**2+(y-m)**2+(z-m)**2+2*(a*a+b*b+c*c))/6) or 1e-30
    X,Y,Z=x-m,y-m,z-m; r=(X*(Y*Z-c*c)-a*(a*Z-c*b)+b*(a*c-Y*b))/2/q**3; return m+2*q*math.cos(math.acos(max(-1,min(1,r)))/3)
vm=lambda s:math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2))
if __name__=='__main__':
    for size,fil,key in ((12,1.2,.6),(12,.8,.4),(12,.6,.3))[int(sys.argv[1]):int(sys.argv[2])] if len(sys.argv)>2 else ((12,1.2,.6),(12,.8,.4)):
        c=mesh(size,fil,key); n=nodes(c); c=model(c,n); k=len(c); sets=('left','right','bottom','wall')
        for s in ('Bend_z','Bend_y','Torque'): c.append(("solve.static",{"step":s,"max_factor_entries":1200000000}))
        c.append(("solve.frequency",{"step":"Modes","max_factor_entries":1200000000}))
        for s in ('Bend_z','Bend_y','Torque'): c+=[("solve.probe",{"step":s,"set":x}) for x in sets]+[("solve.probe",{"step":s,"nodes":[POINT+i for i in range(4)]})]
        # FieldCraft's own fatigue, which takes one step: the bending, turning, without the steady torque
        c+=[("model.material.fatigue",{"name":"C45","fatigue":{"curve":{"type":"table","points":[{"cycles":1e3,"amplitude":.9*FU},{"cycles":1e6,"amplitude":SE}]},"endurance_limit":SE}}),
            ("model.fatigue.set",{"step":"Bend_z","loading":{"type":"constant_amplitude","max":1,"min":-1},"measure":"signed_von_mises","mean_stress":"none"}),*[("results.fatigue",{"step":"Bend_z","set":x}) for x in ('left','right')]]
        r=run(c); fa=r[-2:]; st=r[k:k+3]; fr=r[k+3]; pr=r[k+4:]
        if 'KEEP' in os.environ: json.dump(dict(pr=pr,n={k:n[k] for k in n if n[k][0]<-15 or 100<n[k][0]<135 or 270<n[k][0]<295}),open(os.environ['KEEP'],'w'))
        print('sizes',size,fil,key,'|',len(n),'nodes,',st[0]['dofs'],'unknowns | warnings',sum((x['warnings'] for x in st),[]))
        s={(b,x):{q['node']:q['stress'] for q in pr[5*i+j]['nodes']} for i,b in enumerate('zyt') for j,x in enumerate(sets)}
        for x,h in (('left',shoulder(XL-R,True)),('right',shoulder(XR+R,False))):
            best=None; amp=0; mean=0
            for q in s['z',x]:
                a=max(vm([math.cos(t)*u+math.sin(t)*v for u,v in zip(s['z',x][q],s['y',x][q])]) for t in [pi*i/12 for i in range(12)]); m=vm(s['t',x][q]); amp=max(amp,a); mean=max(mean,m)
                best=min(best or (9e9,),(1/(a/SE+m/FU),a,m,n[q]))
            pb=max(principal([w*v for v in s['z',x][q]]) for q in s['z',x] for w in(1,-1))
            print('  %s shoulder: bending, largest principal %.1f (hand %.1f) von Mises %.1f, torsion von Mises %.1f (hand %.1f), safety %.2f (hand %.2f) at x %.1f'%(x,pb,h['sigma_a'],amp,mean,h['vm_mean'],best[0],h['n_fatigue'],best[3][0]))
        t=T/WP(D1)
        P1={q:max(principal(v),principal([-a for a in v])) for q,v in s['t','bottom'].items()}
        for lab,f in (('straight',lambda p:-70<p[0]<-40),('inner end',lambda p:p[0]>-26),('outer end',lambda p:p[0]<-84)):
            q=max((q for q in P1 if f(n[q])),key=P1.get); print('  keyway bottom fillet, %s: %.3f x nominal shear (Fessler %s) at'%(lab,P1[q]/t,KEY['straight' if lab=='straight' else 'end']),[round(v,1) for v in n[q]])
        W1={q:max(principal(v),principal([-a for a in v])) for q,v in s['t','wall'].items()}
        for lab,f in (('inner',lambda p:p[0]>-26),('outer',lambda p:p[0]<-84)): q=max((q for q in W1 if f(n[q])),key=W1.get); print('  keyway wall near the surface, %s end: %.3f (Fessler %.2f) at'%(lab,W1[q]/t,KEY['wall']),[round(v,1) for v in n[q]])
        if fa[0]: print('  Fatigue command, bending only: safety left %.2f, right %.2f'%tuple(x['min_safety_factor']['value'] for x in fa))
        print('  frequencies',[round(m.get('frequency',0),1) for m in fr['modes']])
        u=[q for q in pr[4]['nodes']]
        print('  bend: '+', '.join('%s %.4f mm, slope %.5f'%(a,q['displacement'][2],-q['displacement'][4]) for a,q in zip(('pulley','bearing A','gear','bearing B'),u)))
    print('hand',stiffness())
