"""Reactions of a frictionless support that a coupled face meets. A block on a frictionless bottom, held at a corner, a point coupled to its side and pushed."""
import sys,os; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; from fc import run
from world import turn,mul,I3
def go(R,coupled=True,low='frictionless',n=(2,1,2),kind='hex8',end=None):
    C=[mul(R,p) for p in ([0,0,0],[30,0,0],[30,12,0],[0,12,0],[0,0,8],[30,0,8],[30,12,8],[0,12,8])]
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"A","kind":kind,"corners":C,"divisions":list(n),"faces":{"1":"low","2":"up","5":"side","6":"end"}})]
    for s,f in (('all',None),('low','low'),('side','side'),('end','end')): c.append(("model.set.create",{"name":s,"geometry":[{"body":"A",**({"face":f} if f else {})}]}))
    c+=[("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":1000.,"poisson":.3}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"}})]
    c.append(("model.boundary_condition.create",{"name":"low","type":"frictionless","target":{"set":"low"}} if low=='frictionless' else {"name":"low","type":"symmetry","target":{"set":"low"},"plane":{"normal":mul(R,[0,0,1])}})); c.append(("model.boundary_condition.create",{"name":"end","type":"fixed","target":{"set":"end"}} if not end else {"name":"end","type":"symmetry","target":{"set":"end"},"plane":{"normal":mul(R,[1,0,0])}})); F=mul(R,[20.,30.,-10.])
    if end:
        for i,d in enumerate(I3): c.append(("model.spring.create",{"name":"s%d"%i,"type":"spring","stiffness":50.,"first":{"set":"end"},"direction":{"vector":mul(R,d)}}))
    if coupled: c+=[("model.reference_point.create",{"name":"Q","xyz":mul(R,[15,20,4])}),("model.coupling.create",{"name":"q","reference_point":"Q","set":"side","kind":"kinematic"}),("model.load.create",{"name":"f","type":"force","target":{"reference_point":"Q"},"vector":F})]
    else: c.append(("model.load.create",{"name":"f","type":"force","target":{"set":"side"},"vector":F}))
    c+=[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["low","end"],"loads":["f"]}),("solve.static",{"step":"S"}),("results.reactions",{"step":"S","sets":["low","end"]})]
    try: q=run(c)
    except SystemExit as e: return str(e)[:150]
    T=[[sum(R[j][i]*v[j] for j in range(3)) for i in range(3)] for v in [q[-1]['total']['force']]+[s['force'] for s in q[-1]['sets']]]; return ['%.5f'%q[-2]['max_displacement']['value']]+[[round(x,2) for x in t] for t in T]+[x[:60] for x in q[-2]['warnings'] if 'differ' in x]
if __name__=='__main__':
    for end in (None,'symmetry'):
        for cp in (False,True):
            for low in ('symmetry','frictionless'): 
                for a in (0,30): print('end',end or 'clamped','| coupled',cp,'| bottom',low,'| turned',a,go(turn([1,2,3],a) if a else I3,cp,low,end=end),flush=True)
