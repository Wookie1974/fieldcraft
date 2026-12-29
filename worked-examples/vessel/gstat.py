import re,json,math
from v import GD
NOM=dict(p=2475,MXN=624,MYN=1040,MZN=2495,FXN=3339,FYN=386,FZN=1669,MXC=1300,MYC=2600,MZC=2600,FXC=1608,FYC=5464,FZC=3279)
ST=dict(p=7438,MXN=7832,MYN=8194,MZN=8557,FXN=8918,FYN=9281,FZN=9818,MXC=10181,MYC=10541,MZC=10991,FXC=11373,FYC=11821,FZC=12181)
L=open('../src/ornl4553.txt').read().split('\n'); q=list(ST.items())+[('end',len(L))]
fe={tuple(k):v for k,v in json.load(open('shell_96.json'))}; let=dict(zip('ABCDEFGH',GD[1:]))
def rows(a,b):
    for l in L[a:b]:
        s=l.strip(); m=re.match(r'^\W?([I1WODQ0L])\W*-?\W*([0-9OQ]{1,3})\s*-?\W?([CN])\W*([A-LO0])\W*\s+(.*)$',s)
        if not m: continue
        g=re.findall(r'-?\d+',m[5])
        if len(g)<5: continue
        e1,e2,e3,tr,lo=[int(x) for x in g[:5]]; f=30/.91; eT=(2*(e2+e3)-e1)/3; T,Lg=f*(eT+.3*e1),f*(e1+.3*eT)
        if abs(T-tr)>60+.02*abs(T) or abs(Lg-lo)>60+.02*abs(Lg): continue # the scan's text and the strains disagree
        if '*' in s.split()[0]: continue # the report itself rejects these
        a_=int(m[2].replace('O','0').replace('Q','0')); k='D' if m[4] in 'O0' else m[4]
        if k in let: yield ('I' if m[1] in 'I1WL' else 'O','cyl' if m[3]=='C' else 'noz',a_,let[k]),(tr,lo)
for (c,a),(_,b) in zip(q,q[1:]):
    P=[]
    for k,(tr,lo) in rows(a-1,b-1):
        j=(c,k[0],k[1],(360-k[2])%360,k[3])
        if j in fe: v=fe[j]; P+=[(v[0],tr,k),(v[1],lo,k)]
    x=[p[0] for p in P]; y=[p[1] for p in P]; n=len(P); sxy=sum(u*w for u,w in zip(x,y)); sl=sxy/sum(u*u for u in x); r=sxy/math.sqrt(sum(u*u for u in x)*sum(w*w for w in y)); 
    big=[(abs(w)-0,u,w,k) for u,w,k in P]; big.sort(reverse=True); top=big[:20]; ratio=sorted(u/w for _,u,w,k in top)
    print('%-4s %3d stresses  measured = %.2f x FieldCraft, correlation %.3f, rms diff %.1f%% of the largest; median FieldCraft/measured of the 20 largest %.2f'%(c,n,sl,r,100*math.sqrt(sum((u-w)**2 for u,w in zip(x,y))/n)/big[0][0],ratio[len(ratio)//2]))
import sys
for c in sys.argv[1:]:
    a=ST[c]; b=min(v for v in list(ST.values())+[len(L)] if v>a); print('==',c)
    for k,(tr,lo) in sorted(rows(a-1,b-1),key=lambda z:(z[0][2],z[0][1],z[0][0],z[0][3])):
        v=fe[(c,k[0],k[1],(360-k[2])%360,k[3])]; print(k,'measured',tr,lo,' FieldCraft',round(v[0]),round(v[1]))
