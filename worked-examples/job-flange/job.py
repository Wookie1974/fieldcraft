"""The flange joint in solids (tet10), a quarter of its upper half. Two linear steps: tightened, then tightened and under pressure. `tie`: gasket and bolt heads stay glued to the flange. `contact`: the gasket can slide and lift off."""
import sys,os,json,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..'); from fc import run
import part,hand
from part import *
E,NU=hand.E,hand.NU; S=HERE+'/flange.step'
def faces():
    """the faces by where their corners are"""
    out={}
    for b in run([("geometry.open",{"path":S}),("geometry.bodies",{})])[-1]:
        F={f['name']:[] for f in b['faces']}
        for v in b['vertices']:
            for f in v['name'].split('|'): F[f].append(v['point'])
        out[b['name']]=F
    near=lambda a,c: abs(a-c)<1e-3
    flat=lambda b,k,c,r=None: [{"body":b,"face":f} for f,P in out[b].items() if P and all(near(p[k],c) for p in P) and (r is None or r([math.hypot(p[0],p[1]) for p in P]))]
    round_=lambda b,r: [{"body":b,"face":f} for f,P in out[b].items() if len(P)>2 and all(near(math.hypot(p[0],p[1]),r) for p in P) and max(p[2] for p in P)-min(p[2] for p in P)>.1]
    z0=TG/2; bolts=['Bolt1','Bolt2']
    s=dict(x0=flat('Flange',0,0)+flat('Gasket',0,0),y0=flat('Flange',1,0)+flat('Gasket',1,0),g0=flat('Gasket',2,0),gtop=flat('Gasket',2,z0),seat=flat('Flange',2,z0),inner=flat('Flange',2,z0+.5),bore=round_('Flange',RI),step=round_('Flange',GI),gin=round_('Gasket',GI),
        back=flat('Flange',2,z0+T),pipe_end=flat('Flange',2,z0+T+LP),ends=[q for b in bolts for q in flat(b,2,0)],heads=[q for b in bolts for q in flat(b,2,z0+T)])
    for k,v in s.items(): assert v,k
    return s
def model(size=6.,gs=3.,Eg=500.,mode='tie',mu=0.):
    s=faces(); steel={"type":"isotropic","young":E,"poisson":NU}; bodies=['Flange','Gasket','Bolt1','Bolt2']
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":S}),("mesh.size.set",{"name":"weld","size":size/2.5,"faces":s['bore'],"growth":.3}),("mesh.tet.generate",{"bodies":["Flange"],"size":size,"order":"quadratic"}),("mesh.tet.generate",{"bodies":["Gasket"],"size":gs,"order":"quadratic"}),("mesh.tet.generate",{"bodies":["Bolt1","Bolt2"],"size":4,"order":"quadratic"})]
    c+=[("model.set.create",{"name":k,"geometry":v}) for k,v in s.items()]+[("model.set.create",{"name":"steel","geometry":[{"body":b} for b in bodies if b!='Gasket']}),("model.set.create",{"name":"gasket","geometry":[{"body":"Gasket"}]})]
    c+=[("model.material.create",{"name":"Steel","elastic":steel}),("model.material.create",{"name":"Fibre","elastic":{"type":"isotropic","young":Eg,"poisson":0.}}),("model.section.create",{"name":"steel","set":"steel","material":"Steel","kind":{"type":"solid"}}),("model.section.create",{"name":"gasket","set":"gasket","material":"Fibre","kind":{"type":"solid"}})]
    c+=[("interaction.tie",{"name":"heads","main":"back","secondary":"heads"})]
    c+=[("interaction.tie",{"name":"seat","main":"seat","secondary":"gtop"})] if mode=='tie' else [("interaction.contact.pair",{"name":"seat","main":"seat","secondary":"gtop",**({"friction":{"static":mu}} if mu else {})})]
    hold=lambda n,v,t=None: ("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":t or n},"values":v+[None]*3})
    c+=[hold('x0',[0,None,None]),hold('y0',[None,0,None]),hold('g0',[None,None,0])]; return c
def pressure(p):
    return [("model.load.create",{"name":n,"type":"pressure","set":n,"magnitude":p}) for n in ('bore','inner','step','gin')]+[("model.load.create",{"name":"thrust","type":"traction","set":"pipe_end","vector":[0,0,p*RI**2/(RP**2-RI**2)]})]
LOADS=['bore','inner','step','gin','thrust']
if __name__=='__main__':
    F0=float(os.environ.get('F0','30e3')); P=float(os.environ.get('P','4')); Eg=float(os.environ.get('EG','500')); size=float(sys.argv[2]) if sys.argv[2:] else 6.; mode=sys.argv[1] if sys.argv[1:] else 'tie'
    c=model(size,size/2,Eg,mode); pull=lambda n,d: ("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":"ends"},"values":[None,None,-d,None,None,None]})
    MFE=int(float(os.environ.get('MFE','4e8'))); bc=['x0','y0','g0']; PROC={"type":"static"} if mode=='tie' else {"type":"nonlinear_static","nonlinear_geometry":False,"max_iterations":40}; SOLVE='solve.static' if mode=='tie' else 'solve.nonlinear'
    one=run(c+[pull('u',.1),("model.step.create",{"name":"A","procedure":PROC,"boundary_conditions":bc+['u'],"loads":[]}),(SOLVE,{"step":"A","max_factor_entries":MFE}),("results.reactions",{"step":"A","sets":["ends"]})])
    k=abs(one[-1]['sets'][0]['force'][2])/2/.1; d=float(os.environ.get('END',0)) or F0/k; print('unknowns %s; the joint gives %.0f N per mm and bolt; end pulled down %.4f mm'%(one[-2].get('dofs'),k,d),one[-2]['warnings'],flush=True)
    steps=[("model.step.create",{"name":"Tight","procedure":PROC,"boundary_conditions":bc+['u'],"loads":[]}),("model.step.create",{"name":"Press","procedure":PROC,"boundary_conditions":bc+['u'],"loads":LOADS})]
    z=TG/2+T; rs=[GI+.3+i*(GO-GI-.6)/20 for i in range(21)]; ang=(22.5,33.75,45.)
    line=lambda n,f,r0,z0,r1,z1,a,m=21: ("results.path",{"step":n,"field":f,"points":[[r0*math.cos(math.radians(a)),r0*math.sin(math.radians(a)),z0],[r1*math.cos(math.radians(a)),r1*math.sin(math.radians(a)),z1]],"samples":m})
    ask=lambda n: [(SOLVE,{"step":n,"max_factor_entries":MFE}),("results.reactions",{"step":n,"sets":["ends","g0"]})]+[line(n,"stress_zz",GI+.3,TG/2*.5,GO-.3,TG/2*.5,a) for a in ang]+[line(n,"stress_zz",r,z+.5,r,z+30,a,60) for r in (RP-.02,RI+.02) for a in ang]+[line(n,"displacement_z",GI+1,z-T/2,RO-1,z-T/2,45.,2),line(n,"max_principal",62.,z-.3,106.,z-.3,45.,5)]
    q=run(c+[pull('u',d)]+pressure(P)+steps+[x for n in ('Tight','Press') for x in ask(n)]); m=len(ask('x')); q=q[-2*m:]
    for n,a,h in zip(('Tight','Press'),(q[:m],q[m:]),hand.solve(F0,P,Eg)):
        f=[x['force'][2] for x in a[1]['sets']]; g=[[-v for v in x['values']] for x in a[2:5]]; w=[x['values'] for x in a[5:11]]; u=a[11]['values']
        print('%s: bolt %.2f kN (by hand %.2f), all on the gasket %.1f kN'%(n,abs(f[0])/2e3,h['bolt']/1e3,abs(f[1])*4/1e3))
        print('   gasket pressure, inner edge / middle / outer edge: at a bolt %.1f %.1f %.1f, between %.1f %.1f %.1f; by hand %.1f %.1f %.1f'%(g[0][0],g[0][10],g[0][-1],g[2][0],g[2][10],g[2][-1],h['gasket_in'],h['gasket_mean'],h['gasket_out']))
        k=lambda dz: min(range(60),key=lambda k:abs(.5+k*29.5/59-dz)); B=lambda i,dz:(w[i][k(dz)]-w[i+3][k(dz)])/2; Z=(2,4,8,12,16,24)
        print('   bending stress in the pipe, %s mm above the flange: at a bolt %s, between %s, by hand %s'%(Z,[round(B(0,x)) for x in Z],[round(B(2,x)) for x in Z],[round(h['bend'](x)) for x in Z]))
        print('   turn of the flange %.5f, by hand %.5f; stress round the flange on its upper face, between the bolts, radius 62 to 106: %s, by hand %s'%((u[0]-u[1])/(RO-GI-2),h['turn'],[round(v) for v in a[12]['values']],[round(E*h['turn']*(T/2-.3)/r) for r in (62,73,84,95,106)]),[w[:150] for w in a[0]['warnings'][:3]],flush=True)
