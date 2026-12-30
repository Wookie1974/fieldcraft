"""All load combinations as steps of their own, the frequencies, and the checks. Usage: job.py [elements across a wall] [plate under the pads]; TUBE and WALL choose another tube."""
from model import *; import json
def vm(q): return math.sqrt(max(0,q[0]**2+q[1]**2+q[2]**2-q[0]*q[1]-q[1]*q[2]-q[2]*q[0]+3*(q[3]**2+q[4]**2+q[5]**2)))
def go(n=8,plate=0.,cases=None,modes=True,slide=False):
    f=Frame(n,plate,slide); tab=[x for x in table() if cases is None or x[0] in cases]
    for nm,_,g,F,m in tab: f.case(nm,g,F,m)
    els=[list(range(a,min(a+10000,f.m.n+1))) for a in range(1,f.m.n+1,10000)]; k=2+len(els); more=[]   # a probe takes 10,000 elements at most
    for nm in f.steps: more+=[("solve.static",{"step":nm}),("results.reactions",{"step":nm,"sets":list(f.feet)}),*[("solve.probe",{"step":nm,"elements":e}) for e in els]]
    if modes: f.c.append(("model.step.create",{"name":"Modes","procedure":{"type":"frequency","modes":6},"boundary_conditions":list(f.feet)})); more.append(("solve.frequency",{"step":"Modes"}))
    r=f.solve(more); part={e:p for (_,p),v in f.m.el.items() for e,_ in v}; xyz=f.m.xyz; con={e:c for v in f.m.el.values() for e,c in v}
    out={'nodes':len(xyz),'cases':{}}
    for i,(nm,text,*_) in enumerate(tab):
        s,re,*pp=r[k*i:k*i+k]; best={}
        for e in (e for p in pp for e in p['elements']):
            pt=part[e['element']]
            c=[sum(xyz[j-1][a] for j in con[e['element']])/len(con[e['element']]) for a in range(3)]
            far=not any(abs(c[0]-x)<C+T and c[2]<-C+T for x in FEET)                       # the edge of a held foot is left out: its peak grows with every finer mesh
            for face in ('top','bottom') if far else ():
                v=max(map(vm,e[face])); m=vm([sum(q[j] for q in e[face])/len(e[face]) for j in range(6)])
                b=best.setdefault(pt,{'corner':(0,),'centre':(0,)})
                if v>b['corner'][0]: b['corner']=(v,face,c)
                if m>b['centre'][0]: b['centre']=(m,face,c)
        out['cases'][nm]={'text':text,'stress':best,'shown':s['max_von_mises']['value'],'machine':s['reference_points'][0]['displacement'],'max_u':s['max_displacement']['value'],'feet':{q['set']:q['force'] for q in re['sets']},'applied':re['applied'],'total':re['total']['force']}
    if modes: out['hz']=[(q['frequency'],[round(x) for x in q['effective_mass_fraction'][:3]]) for q in r[-1]['modes']]
    return out
def show(o):
    print(o['nodes'],'nodes'); at=lambda b:'%4.0f %-6s at %s'%(b[0],b[1],' '.join('%.0f'%x for x in b[2]))
    for n,c in o['cases'].items():
        print('%-7s shown %4.0f | '%(n,c['shown'])+' | '.join('%s %s / centre %s'%(p,at(b['corner']),at(b['centre'])) for p,b in c['stress'].items()))
        print('        machine %s, largest %.2f mm; feet '%(' '.join('%.2f'%x for x in c['machine'][:3]),c['max_u'])+'; '.join(k+' '+' '.join('%.0f'%x for x in v) for k,v in c['feet'].items()),'| balance %.1g N'%max(abs(a+b) for a,b in zip(c['applied'],c['total'])))
    if 'hz' in o: print('Hz',o['hz'])
if __name__=='__main__':
    a=sys.argv[1:]; o=go(int(a[0]) if a else 8,float(a[1]) if len(a)>1 else 0.); show(o)
    json.dump(o,open('/tmp/frame_%s_%s_%s.json'%(os.environ.get('TUBE','80'),os.environ.get('WALL','4'),'_'.join(a) or '8'),'w'))
