"""A plate that hardly bends on a thin soft layer, no anchors, load outside the middle third: the textbook's triangle of pressure"""
from job import *; from hand import footing
def go(q,hs,quad=True):
    N,e=150e3,140.; f=Foot(q,mu=0,N=N,H=0.,M=N*e,tp=T,ep=E*1000,anchors=None,sole=(hs,100.),quad=quad)
    f.c+=[('model.set.create',{'name':'one','nodes':[i+1 for i,p in enumerate(f.m.xyz) if abs(p[0])<1e-3 and abs(p[2]-T)<1e-3 and p[1]<1e-3]}),('model.boundary_condition.create',{'name':'one','type':'displacement','target':{'set':'one'},'values':[0]+[None]*5})]; f.bc.append('one'); f.solve(line_search=True); L,p=footing(N,e); r=f.r[0]
    edge=[(y['pressure'],pt[1]) for pt,y in f.op if abs(pt[0]-B/2)<1e-3]; mid=[y['pressure'] for pt,y in f.op if abs(pt[0]-100)<1e-3]; op=sorted({round(pt[0]) for pt,y in f.op if y['pressure']>1e-6*p})
    print('layer %g mm, q %d: pressure at the pressed edge %.3f to %.3f MPa, by the textbook %.3f; at x = 100: %.3f to %.3f, by the textbook %.3f; touches from x = %d, by the textbook %.0f; force %.1f of %.0f kN; %d iterations'%(hs,q,min(edge)[0],max(edge)[0],p,min(mid),max(mid),p*(L-150)/L,op[0],B/2-L,f.C/1e3,N/1e3,r['iterations']),flush=True)
if __name__=='__main__': go(1,10.); go(1,10.,False)
