import sys,os,json; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from x import run,S
sys.path.append(S+'/../job-shaft'); from mesh_nodes import deck
import hand
def base(size):
    return [("model.units",{"system":"mm-t-s-N-MPa"}),("geometry.open",{"path":S+"/channel.step"}),("geometry.check",{"size":size}),
     ('mesh.cells',{'default':'auto','size':size,'order':2}),
     ('model.material.create',{'name':'S235','elastic':{'type':'isotropic','young':hand.E,'poisson':hand.NU},'density':7.85e-9}),
     ('model.set.create',{'name':'all','geometry':[{'body':'Bracket'}]}),
     ('model.section.create',{'name':'solid','set':'all','material':'S235','kind':{'type':'solid'}})]
def nodes(c):
    p=S+'/_s.inp'
    r,e=run(c+[('model.step.create',{'name':'S','procedure':{'type':'static'},'boundary_conditions':[],'loads':[]}),('deck.write',{'format':'abaqus','path':p,'units':'mm-t-s-N-MPa'})],show_from=999)
    if e: raise SystemExit(e)
    n,_=deck(p); os.remove(p); return n,r
def job(size):
    c=base(size); n,r0=nodes(c); print('mesh',json.dumps(r0[3])[:400])
    S_=lambda name,f:c.append(('model.set.create',{'name':name,'nodes':[k for k,p in n.items() if f(p)]}))
    S_('plate',lambda p:p[0]<=1e-6)
    S_('end',lambda p:abs(p[0]-403)<1e-6)
    S_('tip',lambda p:abs(p[0]-400)<1e-6 and abs(p[2]-40)<1e-6)
    xs=sorted({round(p[0],6) for p in n.values() if abs(p[2]-40)<1e-6 and abs(abs(p[1])-28.5)<1.6})
    at={x:min(xs,key=lambda h:abs(h-x)) for x in (150,250)}
    for x,h in at.items(): S_('top%d'%x,lambda p,h=h:abs(p[0]-h)<1e-6 and abs(p[2]-40)<1e-6)
    c+=[('model.boundary_condition.create',{'name':'Fix','type':'fixed','target':{'set':'plate'}}),
        ('model.set.create',{'name':'cap','geometry':[{'body':'Bracket','face':FACE}]}),
        ('model.load.create',{'name':'F','type':'force','target':{'set':'cap'},'vector':[0,0,-hand.F]}),
        ('model.step.create',{'name':'Load','procedure':{'type':'static'},'boundary_conditions':['Fix'],'loads':['F']}),
        ('solve.static',{'step':'Load','max_factor_entries':1200000000})]
    k=len(c)
    c+=[('solve.probe',{'step':'Load','set':'top%d'%x}) for x in at]+[('solve.probe',{'step':'Load','set':'tip'})]
    r,e=run(c,show_from=999)
    if e: print('ERROR',e); return
    return r,k,at,n
FACE=os.environ.get('CAPFACE','F1:face:20')
if __name__=='__main__':
    out=job(float(sys.argv[1]))
    if out:
        r,k,at,n=out; st=r[k-1]; print('unknowns',st.get('dofs'))
        for i,(x,h) in enumerate(at.items()):
            s=[q['stress'][0] for q in r[k+i]['nodes']]; print('x %.2f top stress mean %.2f (%d nodes, %.2f..%.2f) hand %.2f'%(h,sum(s)/len(s),len(s),min(s),max(s),hand.F*(403-h)*(40-hand.solid()[1])/hand.solid()[2]))
        u=[q['displacement'][2] for q in r[k+2]['nodes']]; print('tip top edge uz mean %.4f'%(sum(u)/len(u)))
