"""One 10 mm plate of the tested joint alone, held flat: half of the measured load goes into each. Strains on its surface against the measured ones (Figure 12)."""
from test1 import *
MEASURED={'CH009':[(203,1140),(303,1360),(373,1575),(392,2440),(440,4825),(476,9800),(516,19800),(544,41000)],'CH008':[(203,710),(303,710),(372,925),(440,1140),(489,1575),(516,4825),(544,18900),(580,27400)],'CH007':[(303,490),(440,490)]}   # total load kN: microstrain, read from the markers of Figure 12, one step of the drawing is 217
def alone(n=36,nz=1,elastic=False,U=(.1,.2,.3,.4,.5,.6,.8,1.,1.5,2.,3.,4.,6.,8.),mi=30,geo=True,mu=0.,fy=395.):
    j=Joint(); t=T1/2; a=(H1-DP)/2+.5*(math.pi/n)**2; j.plate('plate',1,0.,t,H1,W1/2,END,BACK,CUT,n=(max(4,n//3),n),nz=nz); hole=j.hole['plate']; j.pin(DP,None,a,[0.]+[t*(i+1)/nz for i in range(nz)]+[t+2.],n=(max(3,n//8),n)); j.finish()
    j.nodes('y0',lambda x,y,z:abs(y)<1e-5); j.nodes('z0',lambda x,y,z:abs(z)<1e-5); j.nodes('weld',lambda x,y,z:x<-BACK+1e-4,'plate'); j.nodes('core',lambda x,y,z:max(abs(x-a),abs(y))<DP/4+1e-4,'pin')
    j.faces('hole',hole); j.faces('skin',[f for f,i,q,k in j.skin if k<nz]); j.steel('Plate10',210700.,None if elastic else true(210700.,fy,.008,[(e,fy+f*(704-fy)) for e,f in SHAPE])); j.steel('Pin',213400.,None if elastic else PIN); j.section('plate','Plate10'); j.section('pin','Pin'); j.contact('c','hole','skin',mu)
    bc=[j.hold('y0',(None,0,None)),j.hold('z0',(None,None,0)),j.hold('weld',(0,None,None))]; last=None; N=[]
    for i,u in enumerate(U): j.step('S%d'%i,bc+[j.hold('u%d'%i,(u,None,None),'core')],after=last,nonlinear_geometry=geo,max_iterations=mi,initial_increment=.25 if i==0 else .5); last='S%d'%i; N.append(last)
    more=[("solve.nonlinear",{"step":q}) for q in N]
    for q in N: more+=[("results.reactions",{"step":q,"sets":["weld"]})]+[("results.path",{"step":q,"field":"displacement_x","points":[[x-2.5,y+1e-3,t-1e-4],[x+2.5,y+1e-3,t-1e-4]],"samples":2}) for x,y in GAUGE.values()]
    t0=time.time(); r=j.solve(more)
    if isinstance(r,str): print('stops:',r); return
    out=[]
    for i,u in enumerate(U):
        k=len(U)+6*i; F=-8*r[k]['sets'][0]['force'][0]/1e3; d=[x['values'] for x in r[k+1:k+6]]; e=[(v[1]-v[0])/5*1e6 if None not in v else float('nan') for v in d]; out.append((F,e)); print('%.2f mm | %.0f kN |'%(u,F),' '.join('%s %.0f'%(g,v) for g,v in zip(GAUGE,e)),'| plastic %.3f'%(r[i].get('max_plastic_strain') or {'value':0})['value'],flush=True)
    print(len(j.m.xyz),'nodes, %.0f s'%(time.time()-t0)); return out
if __name__=='__main__':
    net=2*(W1-H1)*T1; fy=float(sys.argv[2]) if sys.argv[2:] else 395.; print('both plates beside the hole %.0f mm2: 510 kN is %.0f MPa'%(net,510e3/net)); o=alone(int(sys.argv[1]) if sys.argv[1:] else 36,fy=fy)
    if o:
        o=[(0.,[0.]*5)]+o
        for g,M in MEASURED.items():
            m=list(GAUGE).index(g)
            for F,e in M:
                for (a,p),(b,q) in zip(o,o[1:]):
                    if a<=F<=b: print(g,'%d kN: measured %d, model %.0f'%(F,e,p[m]+(q[m]-p[m])*(F-a)/(b-a)))
