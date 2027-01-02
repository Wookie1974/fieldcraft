"""Every number of the course, solved again: FC=path/to/fieldcraft-cli python3 check.py. Prints what differs from the page by more than its last digit; `all` prints every line.
The exercises come from their own steps.json, the same steps as the clicks. About five minutes."""
import sys,os,json,copy; HERE=os.path.dirname(os.path.abspath(__file__)); W=HERE+'/..'; sys.path[:0]=[W,W+'/trust']; os.chdir(W)
from fc import run
BAD=0
def see(what,got,want,tol):
    global BAD; ok=abs(got-want)<=tol; BAD+=not ok
    if not ok or 'all' in sys.argv: print('%-4s %-58s %.5g, on the page %.5g'%('ok' if ok else 'NOT',what,got,want))
def steps(f): return [(c['command'],c['params']) for c in json.load(open(f))]
def put(c,cmd,f,name=None): return [(k,f(copy.deepcopy(p)) if k==cmd and (name is None or p.get('name')==name) else p) for k,p in c]
last=lambda r,k:[x for x in r if isinstance(x,dict) and k in x][-1]
solved=lambda r,k:[x for x in r if isinstance(x,dict) and k in x and 'dofs' in x][-1]
def runway():
    c=steps('runway/steps.json'); r=run(c); d=last(r,'max_displacement')['max_displacement']['value']; see('runway beam sinks, mm',d,4.0,.005)
    q=put(c,'model.section.create',lambda p:{**p,'kind':{**p['kind'],'orientation':[0,0,1] if p['kind']['orientation'][1] else [0,1,0]}}); see('  on its side, times as far',last(run(q),'max_displacement')['max_displacement']['value']/d,17,.7)
def bar():
    c=steps('course/bar.json'); K=lambda kind,div=(20,2,2):put(c,'mesh.block',lambda p:{**p,'kind':kind,'divisions':list(div)})
    im=put(c,'model.section.create',lambda p:{**p,'formulation':{'incompatible_modes':True}})
    for n,q,d,s in (('hex8',c,.836,118),('hex8 incompatible',im,.950,148),('hex8 halved',K('hex8',(40,4,4)),.922,135),('hex20',K('hex20'),.952,153),('tet4',K('tet4'),.494,70),('tet10',K('tet10'),.952,150)):
        r=last(run(q),'max_displacement'); see('bar %s moves, mm'%n,r['max_displacement']['value'],d,.0006); see('bar %s stress, MPa'%n,r['max_von_mises']['value'],s,.6)
    per=lambda q:put(q,'model.load.create',lambda p:{**p,'distribution':'per_node'}); r=run(per(K('hex20'))); see('per node, hex20: reaction, N',last(r,'sets')['sets'][0]['force'][2],21000,1); see('  sinks, mm',last(r,'max_displacement')['max_displacement']['value'],20,.1); see('per node, hex8: reaction, N',last(run(per(c)),'sets')['sets'][0]['force'][2],9000,1)
def corner():
    c=steps('course/corner.json')
    for k,s,a,d in ((1,34.8,12.2,.0664),(2,42.4,10.7,.0677),(4,59.8,11.3,.0683),(8,82.9,11.3,.0685),(16,114,None,None)):
        r=run(put(c,'mesh.block',lambda p:{**p,'divisions':[k*n for n in p['divisions']]})); see('corner, %g mm: largest stress'%(20/k),solved(r,'max_von_mises')['max_von_mises']['value'],s,.6 if k==16 else .06)
        if a: q=r[-1]['nodes']; see('  10 mm beside it',q[1]['von_mises'],a,.06); see('  the arm moves',last(r,'max_displacement')['max_displacement']['value'],d,.00006)
def bracket():
    q=[n for n in run(steps('bracket/steps.json'))[-1]['nodes'] if n['node']==6][0]['displacement']; see('bolted bracket, node 6, x in mm',q[0],.003667,1e-6); see('  y',q[1],-.003833,1e-6)
def heated():
    c=steps('heated-plate/steps-release.json'); q=run(c)[-1]['nodes']; see('heated plate, centre, psi',q[0]['stress'][0],-8762,1); see('  short edge, psi',q[1]['stress'][1],11752,1); see('  gauge, psi',min(q[2]['stress'][:2]),-5104,1)
    a=run(c); b=run(put(c,'model.material.create',lambda p:{**p,'thermal':{k:v for k,v in p['thermal'].items() if k!='reference_temperature'}})); m=lambda r:last(r,'max_displacement')['max_displacement']['value']; see('  without a reference temperature, moves % further',100*(m(b)/m(a)-1),46,.6)
def plate(): r=last(run(steps('plate/steps.json')),'modes'); see('stiffened plate buckles at, MPa',r['modes'][0]['load_factor']/1.,173.5,.06)
def panel(): r=run(steps('panel/steps.json')); see('panel, four times the reaction, lbf',4*abs(max(last(r,'sets')['sets'][0]['force'],key=abs)),89420,6)
if __name__=='__main__':
    for f in (runway,bar,corner,bracket,heated,plate,panel):
        try: f()
        except (SystemExit,Exception) as e: BAD+=1; print('NOT ',f.__name__,'stopped:',' '.join(str(e).split())[-300:])
    print('%d differ'%BAD)
