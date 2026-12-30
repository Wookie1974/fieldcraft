import sys,json,os,re; sys.path.insert(0,'..'); from fc import run
def deck(path):
    nodes={};sets={};mode=None
    for l in open(path):
        if l.startswith('**'): continue
        if l.startswith('*'):
            k=l.strip().upper(); mode=None
            if k.startswith('*NODE') and 'OUTPUT' not in k and 'PRINT' not in k and 'FILE' not in k: mode='n'
            m=re.match(r'\*NSET,\s*NSET=("?)([^",]+)',l.strip(),re.I)
            if m: mode='s'; cur=sets.setdefault(m[2].strip(),[]); gen='GENERATE' in k
            continue
        v=[x for x in l.replace(',',' ').split()]
        if mode=='n': nodes[int(v[0])]=tuple(map(float,v[1:4]))
        elif mode=='s':
            v=list(map(int,v)); cur+= list(range(v[0],v[1]+1,v[2] if len(v)>2 else 1)) if gen else v
    return nodes,sets
if __name__=='__main__':
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":os.path.abspath("shaft.step")}),("mesh.tet.generate",{"size":8})]
    c+=[("model.set.create",{"name":"f%d"%i,"geometry":[{"body":"Shaft","face":"F1:face:%d"%i}]}) for i in range(18)]
    c+=[("model.set.create",{"name":"all","geometry":[{"body":"Shaft"}]}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":210000,"poisson":.3},"density":7.85e-9}),("model.section.create",{"name":"s","set":"all","material":"St","kind":{"type":"solid"}}),("model.boundary_condition.create",{"name":"b","type":"fixed","target":{"set":"f0"}}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["b"],"loads":[]})]
    c+=[("deck.write",{"format":"abaqus","path":os.path.abspath("m.inp"),"units":"mm-t-s-N-MPa"})]
    run(c); n,s=deck("m.inp"); print(len(n),list(s)[:20])
    for k,v in s.items():
        p=[n[i] for i in v if i in n]; print(k,len(p),[ '%.1f..%.1f'%(min(q[a] for q in p),max(q[a] for q in p)) for a in range(3)])
