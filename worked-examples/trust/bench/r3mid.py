from c6 import *
for k,n in (('hex8 IM',8),('hex20',4),('hex20',8),('hex20',16),('hex20 R',8)):
    c=R3(k,n,sub=(2,4,2) if k.startswith('hex8') else (1,4,1)); c[-1]=(c[-1][0],{"step":"S","at":[[5,5,0],[5,5,-.389],[2.5,2.5,-.389]]}); a=run(c)[-1]['nodes']; print(k,n,round(a[0]['displacement'][2],4),[round(x) for x in a[1]['stress'][:2]],round(a[2]['stress'][3]),flush=True)
