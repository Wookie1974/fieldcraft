"""Small helpers for the bolted joints: parts meshed one by one from blocks, faces found by position, one script per solve."""
import sys,os,math,json; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run
near=lambda a,b:abs(a-b)<1e-4
class Joint:
    def __init__(s): s.key={}; s.xyz=[]; s.el=[]; s.c=[]; s.bc=[]; s.name={}
    def node(s,part,p,q):
        k=(part,)+tuple(round(c*1e4) for c in p)
        if k not in s.key: s.xyz.append(tuple(q)); s.key[k]=len(s.xyz)
        return s.key[k]
    def box(s,part,o,e,d,place=lambda p:p,tag=''):
        """a block from corner o to corner e in d divisions, moved by place; nodes are shared inside a part only"""
        D=len(d); at=lambda t:tuple(o[i]+(e[i]-o[i])*t[i]/d[i] for i in range(D)); off=((0,0,0),(1,0,0),(1,1,0),(0,1,0),(0,0,1),(1,0,1),(1,1,1),(0,1,1))[:8 if D==3 else 4]
        for i in range(d[0]):
            for j in range(d[1]):
                for k in range(d[2] if D==3 else 1):
                    P=[at((i+a,j+b,k+c)[:D]) for a,b,c in off]; s.el.append((part,[s.node(part,p,place(p)) for p in P],tag))
    def faces(s,name,part,f):
        F=((0,1,2,3),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)) if len(s.el[0][1])==8 else ((0,1),(1,2),(2,3),(3,0)); count={}
        for i,(p,n,_) in enumerate(s.el):
            if p==part:
                for a,t in enumerate(F): count.setdefault(tuple(sorted(n[c] for c in t)),[]).append((i+1,a+1))
        q=[v[0] for k,v in count.items() if len(v)==1 and all(f(s.xyz[n-1]) for n in k)]; assert q,name
        w='face' if len(s.el[0][1])==8 else 'edge'; s.c.append(("model.set.create",{"name":name,w+'s':[{"element":e,w:a} for e,a in q]})); return q
    def nodes(s,name,part,f):
        q=[n for k,n in s.key.items() if k[0]==part and f(s.xyz[n-1])]; assert q,name; s.c.append(("model.set.create",{"name":name,"nodes":q})); return q
    def elements(s,name,f): q=[i+1 for i,e in enumerate(s.el) if f(e)]; assert q,name; s.c.append(("model.set.create",{"name":name,"elements":q})); return q
    def material(s,name,E,**k): s.c.append(("model.material.create",{"name":name,"elastic":{"type":"isotropic","young":E,"poisson":.3},**k}))
    def section(s,part,material,kind="solid",**k): s.elements('e_'+part,lambda e:e[0]==part); s.c.append(("model.section.create",{"name":part,"set":'e_'+part,"material":material,"kind":{"type":kind},**k}))
    def hold(s,name,set_,v): s.c.append(("model.boundary_condition.create",{"name":name,"type":"displacement","target":{"set":set_},"values":list(v)+[None]*3})); s.bc.append(name)
    def contact(s,name,main,secondary,mu=0): s.c.append(("interaction.contact.pair",{"name":name,"main":main,"secondary":secondary,**({"friction":{"static":mu}} if mu else {})}))
    def cool(s,set_,dT,name='tighten'): s.c.append(("model.load.create",{"name":name,"type":"temperature","target":{"set":set_},"value":dT}))
    def load(s,name,type_,set_,v): s.c.append(("model.load.create",{"name":name,"type":type_,**({"set":set_} if type_=='traction' else {"target":{"set":set_}}),"vector":v}))
    def step(s,name,loads,after=None,bc=None,**k): s.c.append(("model.step.create",{"name":name,"procedure":{"type":"nonlinear_static",**({"continues_from":after} if after else {}),**k},"boundary_conditions":s.bc if bc is None else bc,"loads":loads}))
    def solve(s,*steps,more=()):
        """runs the script; a dict step -> reply, or the text of the first failure"""
        f='/tmp/bolt_%d.inp'%os.getpid(); kind={8:'C3D8',4:'CAX4'}[len(s.el[0][1])]
        with open(f,'w') as o:
            o.write('*NODE\n'); o.writelines('%d,%s\n'%(i+1,','.join('%.9g'%c for c in p)) for i,p in enumerate(s.xyz)); o.write('*ELEMENT,TYPE=%s,ELSET=ALL\n'%kind); o.writelines('%d,%s\n'%(i+1,','.join(map(str,e[1]))) for i,e in enumerate(s.el))
        c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f})]+s.c; k=len(c); c+=[("solve.nonlinear",{"step":n}) for n in steps]+list(more)
        try: r=run(c)
        except SystemExit as e: return str(e)
        finally: os.remove(f)
        return dict(zip(steps,r[k:])) if not more else (dict(zip(steps,r[k:])),r[k+len(steps):])
# contacts come in the order of their names
force=lambda r,i:r['contacts'][i]['normal_force']
