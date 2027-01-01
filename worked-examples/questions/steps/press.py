"""A small block pressed on a larger one, elastic, large movements: which elements and meshes solve?"""
import path,sys,json
from concurrent.futures import ThreadPoolExecutor as T
def one(a):
    kind,d1,d2,joint,w,q=a; c,steps,_,i=path.make(0,joint=joint,plastic='',nl=True); n={'A':d1,'B':d2}
    c=[(k,{**p}) for k,p in c if k!='model.material.plasticity']
    for k,p in c:
        if k=='mesh.block':
            b=p['body']; p['kind']=kind; p['divisions']=[n[b],n[b],2]; z0=0 if b=='A' else 6
            if b=='B': p['corners']=[[x,y,z] for z in (6,12) for x,y in ((w,w),(10-w,w),(10-w,10-w),(w,10-w))]
        if k=='model.load.create' and p['name']=='down': p['vector']=[0,0,-q]
        if k=='model.section.create': p.pop('formulation',None)
    P={"type":"nonlinear_static","nonlinear_geometry":True}
    s=[("model.step.create",{"name":"S","procedure":P,"boundary_conditions":steps[0][1]['boundary_conditions'],"loads":["down"]})]; r=path.solve(c,s,'S',timeout=50); return a,('ok' if not isinstance(r,str) else 'timeout' if r=='timeout' else 'at '+r.split('load factor ')[1][:5] if 'load factor' in r else r[:80])
if __name__=='__main__':
    joint=sys.argv[1]; KS=sys.argv[2:] or ('hex8','hex20','tet10'); J=[(k,a,b,joint,w,7.) for k in KS for w in (1.,0.,2.) for a,b in ((2,3),(3,2),(1,2),(2,1),(2,2))]
    with T(6) as ex: V=dict(ex.map(one,J))
    for k in KS:
        for w in (1.,0.,2.): print(k,'edge in by',w,[(a,b,V[k,a,b,joint,w,7.]) for a,b in ((2,3),(3,2),(1,2),(2,1),(2,2))])
