"""The hanger as a job: `pull` (open and yield), `slip` (sideways), `traps` (results that look finished but are not). Each prints its table."""
import sys,time
from hanger import *
by=lambda q:{c['name']:c for c in q['contacts']}
said=lambda q:[w for w in q['warnings'] if 'expansion' not in w]
def move(g,name,set_,v): g.c.append(("model.boundary_condition.create",{"name":name,"type":"displacement","target":{"set":set_},"values":list(v)+[None]*3})); return name
def why(r): i=r.find('error:'); return ' '.join(r[i:].split())[:420]
def pull(label,U=(.25,.5,.75,1,1.5,2,3,4,6),f=1,mu=.3,dT=-31.9,lower=1.5,geo=False,**k):
    """a quarter; the upper web's top is lifted by U"""
    g=build(f,mu,quarter=True,dT=dT,geo=geo,mi=30,lower=lower,shank=False,holdbolt=mu==0,**k); g.hold('low','topD',(None,0,0)); g.step('Tighten',['tighten'],bc=g.bc+[move(g,'still','topU',(None,None,0))],initial_increment=.5,**g.k); last='Tighten'; N=[]
    for i,u in enumerate(U): g.step('U%d'%i,['tighten'],after=last,bc=g.bc+[move(g,'up%d'%i,'topU',(None,None,u))],**g.k); last='U%d'%i; N.append(last)
    t=time.time(); r=g.solve('Tighten',*N)
    if isinstance(r,str): print(label,len(g.xyz),'nodes, stops after %.0f s:'%(time.time()-t),why(r),flush=True); return
    print(label,len(g.xyz),'nodes, %.0f s'%(time.time()-t)); print('  lifted mm | load kN | one bolt kN | flanges kN | closed nodes | plastic strain | von Mises shown MPa | deepest overlap mm')
    for u,n in zip((0,)+tuple(U),['Tighten']+N):
        q=r[n]; c=by(q); B,C=2*c['head']['normal_force']/1e3,4*c['flanges']['normal_force']/1e3; print('  %.2f | %.1f | %.1f | %.1f | %d | %.3f | %.0f | %.1e'%(u,2*B-C,B,C,c['flanges']['closed_nodes'],q['max_plastic_strain']['value'],q['max_von_mises']['value'],max(x['penetration'] for x in q['contacts'])),said(q),flush=True)
def slip(label,U=(.2,.35,.6,1.),V=None,lift=0.,mu=.3,dT=-31.9):
    """half of the hanger; the upper web's top is moved sideways by U, or pushed by V kN"""
    g=build(1,mu,dT=dT,geo=False,mi=30,shank=False); g.hold('low','topD',(None,0,0)); L=['tighten']; g.step('Tighten',L,bc=g.bc+[move(g,'still','topU',(None,0,0))],initial_increment=.5,**g.k); last='Tighten'; N=[]
    if lift: g.step('Lift',L,after=last,bc=g.bc+[move(g,'lift','topU',(None,0,lift))],**g.k); last='Lift'
    for i,u in enumerate(V or U):
        if V: g.load('v%d'%i,'force','topU',[0,u*500,0]); b=g.bc+[move(g,'up%d'%i,'topU',(None,None,lift))]
        else: b=g.bc+[move(g,'s%d'%i,'topU',(None,u,lift))]
        g.step('S%d'%i,L+(['v%d'%i] if V else []),after=last,bc=b,**g.k); last='S%d'%i; N.append(last)
    t=time.time(); r=g.solve('Tighten',*N)
    if isinstance(r,str): print(label,len(g.xyz),'nodes, stops after %.0f s:'%(time.time()-t),why(r),flush=True); return
    print(label,len(g.xyz),'nodes, %.0f s'%(time.time()-t)); print('  pushed',('kN' if V else 'mm'),'| friction between the flanges, kN per bolt | friction times clamping force | one bolt kN | flange nodes: stick, slip')
    for u,n in zip(V or U,N):
        q=r[n]; c=by(q); w=c['flanges']; print('  %.2f | %.2f | %.2f | %.1f | %d, %d'%(u,abs(w['force'][1])/1e3,mu*w['normal_force']/1e3,c['head']['normal_force']/1e3,w['closed_nodes']-w['slipping_nodes'],w['slipping_nodes']),said(q),flush=True)
if __name__=='__main__':
    a=sys.argv[1:] or ['pull','slip']
    if 'develop' in a: pull('Without friction, large displacements',mu=0,geo=True); pull('With friction',(.25,))
    if 'pull' in a: pull('With friction, small displacements')
    if 'fine' in a: pull('With friction, finer mesh',(.25,.5,.75,1,2,4),f=1.5,lower=1.34)
    if 'slip' in a: slip('Pushed sideways, by displacement'); slip('Pushed sideways, by force',V=(40,80))
    if 'both' in a: slip('Pushed sideways while pulled',U=(.35,.6),lift=.35)
