import sys,os,json; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from x import run,S
sys.path.append(S+'/../job-shaft'); from mesh_nodes import deck
import hand
WALLS=[{"a":"F1:face:0","b":"F1:face:11"},{"a":"F1:face:3","b":"F1:face:9"},{"a":"F1:face:5","b":"F1:face:18"},{"a":"F1:face:8","b":"F1:face:16"},{"a":"F1:face:1","b":"F1:face:7"},{"a":"F1:face:2","b":"F1:face:6"}]
M='Bracket/Mid'; g=lambda *f:[{'body':M,'face':x} for x in f]
THIN=['mid:F1:face:3&F1:face:9','mid:F1:face:18&F1:face:5','mid:F1:face:16&F1:face:8','mid:F1:face:1&F1:face:7','mid:F1:face:2&F1:face:6']
def base(size,kind):
    return [("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":S+"/channel.step"}),("geometry.check",{"size":size}),
     ("geometry.midsurface",{"name":"Mid","body":"Bracket","walls":WALLS}),('mesh.shell',{'size':size,'kind':kind}),
     ('model.material.create',{'name':'S235','elastic':{'type':'isotropic','young':hand.E,'poisson':hand.NU},'density':7.85e-9}),
     ('model.set.create',{'name':'thin','geometry':g(*THIN)}),('model.set.create',{'name':'plate','geometry':g('mid:F1:face:0&F1:face:11')}),
     ('model.section.create',{'name':'t3','set':'thin','material':'S235','kind':{'type':'shell','thickness':3}}),
     ('model.section.create',{'name':'t5','set':'plate','material':'S235','kind':{'type':'shell','thickness':5}})]
def nodes(c):
    p=S+'/_m.inp'
    r,e=run(c+[('model.step.create',{'name':'S','procedure':{'type':'static'},'boundary_conditions':[],'loads':[]}),('deck.write',{'format':'abaqus','path':p,'units':'mm-t-s-N-MPa'})],show_from=999)
    if e: raise SystemExit(e)
    n,_=deck(p); os.remove(p); return n
def job(size,kind):
    c=base(size,kind); n=nodes(c)
    S_=lambda name,f:c.append(('model.set.create',{'name':name,'nodes':[k for k,p in n.items() if f(p)]}))
    S_('tip',lambda p:abs(p[0]-400)<1e-6)
    xs=sorted({round(p[0],6) for p in n.values() if abs(p[2]-40)<1e-6})
    at={x:min(xs,key=lambda h:abs(h-x)) for x in (150,250)}
    for x,h in at.items(): S_('top%d'%x,lambda p,h=h:abs(p[0]-h)<1e-6 and abs(p[2]-40)<1e-6)
    c+=[('model.boundary_condition.create',{'name':'Fix','type':'fixed','target':{'set':'plate'}}),
        ('model.load.create',{'name':'F','type':'force','target':{'set':'tip'},'vector':[0,0,-hand.F]}),
        ('model.step.create',{'name':'Load','procedure':{'type':'static'},'boundary_conditions':['Fix'],'loads':['F']}),
        ('model.check',{}),('solve.static',{'step':'Load'})]
    k=len(c)
    c+=[('solve.probe',{'step':'Load','set':'top%d'%x}) for x in at]+[('solve.probe',{'step':'Load','set':'tip'}),('results.reactions',{'step':'Load','about':[-2.5,0,0]})]
    r,e=run(c,show_from=999)
    if e: print('ERROR',e); return
    return r,k,at,n
if __name__=='__main__':
    size=float(sys.argv[1]); kind=sys.argv[2]
    out=job(size,kind)
    if out:
        r,k,at,n=out; st=r[k-1]; ck=r[k-2]
        print('%s %g mm: %s unknowns, check %s errors %s'%(kind,size,st.get('dofs'),ck.get('errors'),[d.get('message','')[:80] for d in ck.get('diagnostics',[])][:3]))
        for i,(x,h) in enumerate(at.items()):
            s=[q['stress'][0] for q in r[k+i]['nodes']]
            print('  x %.2f top edge stress %.2f MPa (%d nodes), hand %.2f'%(h,sum(s)/len(s),len(s),hand.F*(400-h)*(40-hand.ZC)/hand.I))
        u=[q['displacement'][2] for q in r[k+2]['nodes']]
        print('  tip moves %.4f mm (mean of %d nodes), hand clamped at the plate mid-plane %.4f'%(sum(u)/len(u),len(u),hand.F*(402.5)**3/(3*hand.E*hand.I)+hand.F*402.5/(hand.G*hand.AS)))
        t=r[k+3]['total']; print('  support',[round(v,1) for v in t['force']],[round(v) for v in t['moment']])
