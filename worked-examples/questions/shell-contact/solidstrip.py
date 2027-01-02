"""the same strip of hex8 elements: does today's contact solve it?"""
from flat import *
def ss(n,m,main='block',k={},Lx=100.,b=5.,t=1.,p=.02,a=40.,nt=2):
    s=M(); H=5.; N,S=s.block(lambda u,v,w:[u,v,H+w],lin(0,Lx,n),lin(0,b,1),lin(0,t,nt),'Strip'); B,E=s.block(lambda u,v,w:[u,v,w],lin(0,Lx,m),lin(0,b,1),lin(0,H,1),'Block')
    s.material(nu=0.); s.section('Strip'); s.section('Block'); s.set('block',nodes=sorted(B.values())); s.fix('block')
    s.set('far',nodes=[v for (i,j,l),v in N.items() if i==n]); s.plane('far',[1,0,0]); s.set('side',nodes=[v for (i,j,l),v in N.items() if j==0]); s.plane('side',[0,1,0]); s.set('tip',nodes=[v for (i,j,l),v in N.items() if i==0])
    s.faces('under',[(S[i,0,0],1) for i in range(n)]); s.faces('press',[(S[i,0,nt-1],2) for i in range(n)]); s.faces('top',[(E[i,0,0],2) for i in range(m)])
    s.pressure('press',p); s.force('tip',[0,0,p*b*a/2]); s.contact('c',*(('top','under') if main=='block' else ('under','top')))
    r=s.solve([("solve.probe",{"step":"S","nodes":[N[i,0,0] for i in range(n+1)]})],**k); return r[1]['nodes'][0]['displacement'][2],r[0]['iterations']
if __name__=="__main__":
  for n,m in ((20,27),(40,27),(80,53),(160,107)):
      for main in ('block','under'):
          for k in ({},{"max_iterations":100}):
              try: print(n,m,main,k,ss(n,m,main,k),flush=True)
              except SystemExit as e: print(n,m,main,k,'ERR',str(e)[130:420].replace('\n',' '),flush=True)
