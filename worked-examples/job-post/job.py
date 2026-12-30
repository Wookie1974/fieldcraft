"""The post assembly from its STEP file: check, absorb the slivers, mesh the three parts in hex20, join them,
fix the base plate, push the cap sideways, solve, and read stress, deflection and support forces"""
import sys,os,json
HERE=os.path.dirname(os.path.abspath(__file__))
sys.path[:0]=[HERE,HERE+'/..',HERE+'/../job-shaft']
from fc import run
from mesh_nodes import deck
from hand import *
def mesh(size):
    return [("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":HERE+"/post.step"}),
        ("geometry.check",{"size":5}),("geometry.face.absorb",{"from_check":True}),
        ("mesh.cells",{"default":"auto","size":size,"order":ORDER}),
        ("model.material.create",{"name":"S355","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":7.85e-9}),
        ("model.set.create",{"name":"all","geometry":[{"body":b} for b in ("Plate","Post","Cap")]}),
        ("model.section.create",{"name":"steel","set":"all","material":"S355","kind":{"type":"solid"}})]
def nodes(c):
    p=HERE+"/m.inp"
    run(c+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":[],"loads":[]}),("deck.write",{"format":"abaqus","path":p,"units":"mm-t-s-N-MPa"})])
    n,_=deck(p); os.remove(p); return n
ZS=(50,100,150,200)
ORDER=int(os.environ.get("ORDER","2"))  # 1: what the form starts on (hex8)
def model(c,n):
    S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[k for k,p in n.items() if f(p)]}))
    S('floor',lambda p:abs(p[2]+15)<1e-6)
    # the cap's side facing -x, picked as its face (with the rounded top edge absorbed into it): a force on
    # faces is split by area
    c.append(("model.set.create",{"name":"push","geometry":[{"body":"Cap","face":"F1:face:5"}]}))
    S('top',lambda p:abs(p[2]-300)<1e-6 and abs(p[0])<=25+1e-6 and abs(p[1])<=25+1e-6)
    S('root',lambda p:abs(p[2])<1e-6 and abs(abs(p[0])-25)<1e-6 and abs(p[1])<=15+1e-6)   # tube foot, outer faces of the two walls across the load
    # the node layer nearest each height, on the outer face of the wall across the load
    layers=sorted({round(p[2],6) for p in n.values() if abs(p[0]-25)<1e-6 and 0<p[2]<300})
    global AT; AT=[min(layers,key=lambda h:abs(h-z)) for z in ZS]
    for z,h in zip(ZS,AT): S('z%d'%z,lambda p,h=h:abs(p[2]-h)<1e-6 and abs(p[0]-25)<1e-6 and abs(p[1])<=15+1e-6)
    c+=[("model.boundary_condition.create",{"name":"Fix","type":"fixed","target":{"set":"floor"}}),
        ("model.load.create",{"name":"F","type":"force","target":{"set":"push"},"vector":[F,0,0]}),
        ("model.step.create",{"name":"Push","procedure":{"type":"static"},"boundary_conditions":["Fix"],"loads":["F"]}),
        ("model.check",{}),("solve.static",{"step":"Push","max_factor_entries":1200000000})]
    k=len(c)
    c+=[("solve.probe",{"step":"Push","set":'z%d'%z}) for z in ZS]+[("solve.probe",{"step":"Push","set":"top"}),("solve.probe",{"step":"Push","set":"root"}),("results.reactions",{"step":"Push","about":[0,0,-15]})]
    return c,k
if __name__=='__main__':
    sizes=[float(x) for x in sys.argv[1:]] or [5,3.5]
    for size in sizes:
        c=mesh(size); n=nodes(c); c,k=model(c,n); r=run(c)
        cells=r[4]; check=r[k-2]; st=r[k-1]; pr=r[k:k+6]; re=r[k+6]
        print('size %g: %s unknowns, %s | interfaces %s | check: %s | warnings %s'%(size,st.get('dofs'),', '.join('%s %s %s'%(x['body'],x['method'],x['kind']) for x in cells['cells']),
            [(i['cells'],i['joined']) for i in cells['interfaces']],check.get('summary',check.get('errors')),st.get('warnings')))
        for z,p in zip(AT,pr):
            s=[q['stress'][2] for q in p['nodes']]
            print('  stress zz at z %.2f: mean %.2f MPa (min %.2f max %.2f, %d nodes), hand %.2f'%(z,sum(s)/len(s),min(s),max(s),len(s),sigma(z)))
        u=[q['displacement'][0] for q in pr[4]['nodes']]
        print('  top of the tube moves %.4f mm (mean of %d nodes, %.4f..%.4f), hand %.4f'%(sum(u)/len(u),len(u),min(u),max(u),deflection(H)))
        rt=pr[5]['nodes']; mean=lambda v:sum(v)/len(v)
        th=(mean([q['displacement'][2] for q in rt if n[q['node']][0]<0])-mean([q['displacement'][2] for q in rt if n[q['node']][0]>0]))/50
        ux0=sum(q['displacement'][0] for q in rt)/len(rt)
        print('  tube foot: turns %.3e rad, slides %.4f mm: the plate adds %.4f mm at the top; hand with it %.4f'%(th,ux0,th*H+ux0,deflection(H)+th*H+ux0))
        t=re['total']; print('  support force',[round(x,1) for x in t['force']],'moment about the floor',[round(x) for x in t['moment']],'hand',-F,F*(L+15))
