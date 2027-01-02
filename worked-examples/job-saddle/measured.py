"""Our shells against stresses measured on three saddle vessels full of water (Nash 1999, sections 6.5 and table 6.8). The gauge's place on the horn is not given, so the mean over the saddle's width and the edge are printed."""
from model import *; from zick import horn
def horn2(name,R,t,L,A,th,b_,h,fix,rigid,flexible,bs):
    b=Vessel(R,t,L,A,th,b_,h=h,saddle=fix); r=b.solve({'Full':['water','steel']})['Full']; T=b.table(r[2]); S=b.S; j=min(range(len(S)),key=lambda k:abs(S[k]-R*b.ph)); d={}
    for q,(i,jj,v) in T.items():
        for n,x,f,a,c in v:
            if jj==j-1 and abs(f-S[j]/R)<1e-6 and abs(x-b.xs)<=b_/2+1e-6: d.setdefault(round(x-b.xs,2),[]).append(a[0])
    x=sorted(d); y=[sum(d[z])/len(d[z]) for z in x]; Q=2*r[1]['sets'][0]['force'][2]
    print('%-7s %-5s elements %g mm at the horn, %d nodes: mean over the width %.0f, edge %.0f MPa | measured: stiff saddle %.1f, soft saddle %.1f | BS 5500 %.1f, Zick here %.1f'%(name,fix,h,len(b.m.xyz),sum((y[k]+y[k+1])/2*(x[k+1]-x[k]) for k in range(len(x)-1))/b_,min(y),rigid,flexible,bs,horn(Q,R,t,b_,L,A,th)),flush=True)
if __name__=='__main__':
    for fix in ('loose','rigid'):
        horn2('case 1',458.,3.33,7315.,1410.,150.,102.,3,fix,-290.5,-120.,-120.7); horn2('case 2',458.,4.67,7315.,1410.,150.,102.,3,fix,-174.7,-70.4,-63.1); horn2('case 3',1829.,26.6,54858.,6858.,162.,762.,40,fix,-310.2,-186.2,-194.7)
