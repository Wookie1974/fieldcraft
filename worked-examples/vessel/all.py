from v import *
NOM=dict(p=2475,MXN=624,MYN=1040,MZN=2495,FXN=3339,FYN=386,FZN=1669,MXC=1300,MYC=2600,MZC=2600,FXC=1608,FYC=5464,FZC=3279)
EXP=dict(p=(13.3,10.2),MXN=(35.3,37.2),MYN=(12.5,5.1),MZN=(10.0,10.9),FXN=(10.5,11.4),FYN=(36.3,36.0),FZN=(36.0,32.6),MXC=(10.0,13.0),MYC=(2.3,2.7),MZC=(3.8,5.7),FXC=(4.7,5.6),FYC=(6.0,5.7),FZC=(3.1,3.5))
for nphi,n1 in ((96,6),):
    o,m,so=solve(list(NOM),nphi,n1); print('nodes',len(m.xyz)); json.dump([[list(k),v] for k,v in o.items()],open('shell_%d.json'%nphi,'w'))
    for q,nm in NOM.items():
        best=max(((v[3]/nm,k[1:]) for k,v in o.items() if k[0]==q)); print('%-4s test %5.1f report theory %5.1f | FieldCraft %5.1f at %s'%(q,*EXP[q],*best))
