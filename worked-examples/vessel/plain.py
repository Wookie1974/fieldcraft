from section import *
def cyl(nphi,nx,L_=20.,geom='uniform'):
    m=Mesh(tol=1e-6); A=[2*math.pi*i/nphi for i in range(nphi+1)]
    m.grid([[(L_*i/nx,R*math.cos(a),R*math.sin(a)) for a in A] for i in range(nx+1)],'cyl'); m.write('pl.inp')
    c=[("deck.read",{"format":"abaqus","units":"in-lbf-s-psi","path":os.path.abspath('pl.inp')}),("model.units",{"system":"in-lbf-s-psi"}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":30e6,"poisson":.3}}),
       ("model.set.create",{"name":"e","elements":m.sets['cyl']}),("model.section.create",{"name":"s","set":"e","material":"St","kind":{"type":"shell","thickness":T}})]
    S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]})); S('fix',lambda p:p[0]<1e-6); S('end',lambda p:p[0]>L_-1e-6)
    c+=[("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}),("model.reference_point.create",{"name":"RP","xyz":[L_,0,0]}),("model.coupling.create",{"name":"c","reference_point":"RP","set":"end","kind":"kinematic"}),
        ("model.load.create",{"name":"T","type":"moment","target":{"reference_point":"RP"},"vector":[20000,0,0]}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["T"]}),("solve.static",{"step":"S"})]
    el={l:n for els in m.el.values() for l,n in els}; mid=[l for l,n in el.items() if abs(sum(m.xyz[a-1][0] for a in n)/4-L_/2)<L_/nx][:3]
    c.append(("solve.probe",{"step":"S","nodes":[1],"elements":mid})); r=run(c); z=r[-1]['elements'][0]; out={}
    for w in('bottom','middle','top'):
        g=z[w][0]; ax=z['axes']; t=[[g[0],g[3],g[4]],[g[3],g[1],g[5]],[g[4],g[5],g[2]]]; x=[1,0,0]; n=ax[2]; tt=[n[1]*x[2]-n[2]*x[1],n[2]*x[0]-n[0]*x[2],n[0]*x[1]-n[1]*x[0]]
        out[w]=abs(sum(x[i]*t[i][j]*tt[j] for i in range(3) for j in range(3)))
    rot=[p['displacement'][3] for p in r[-2]['reference_points']][0]; J=2*math.pi*R**3*T*(1+(T/R)**2/4)
    a=math.pi/nphi; peri=2*nphi*R*math.sin(a); area=nphi*R*R*math.sin(2*a)/2
    print(nphi,nx,{k:round(v,2) for k,v in out.items()},'circle',round(20000/(2*math.pi*R*R*T),2),'polygon (Bredt)',round(20000/(2*area*T),2),'twist/closed form %.5f'%(rot/(20000*L_*2.6/30e6/J)))
for n in (24,48,96,192): cyl(n,max(8,n//3))
