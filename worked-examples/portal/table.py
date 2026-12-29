from beam import *
c,g=model(); r=run(c); rx,p=r[-2:]
els=[e['ends'] for e in p['elements']]; El=g['El']; N=g['N']
def at(col): 
    out=[]
    for a,b in zip(col,col[1:]):
        k=[i for i,e in enumerate(El) if e==(a,b)][0]; out.append((a,els[k][0])); 
    out.append((b,els[k][1])); return out
def show(name,ids,pick):
    for n,f in at(ids):
        x,y=N[n-1]
        if pick(x,y): print(name,(round(x),round(y)),'N %.1f V %.1f M %.1f'%(f[0]/1e3,(abs(f[2])+0)/1e3,max(abs(f[4]),abs(f[5]))/1e6))
show('left col',g['left'],lambda x,y:y in(5275,6000))
show('right col',g['right'],lambda x,y:y in(5275,6000))
for nm,ids in(('left raf',g['rl']),('right raf',g['rr'])):
    A=at(ids); show(nm,ids,lambda x,y:min(x,30000-x) in(0,3020,15000))
    m=[(max(abs(f[4]),abs(f[5])),n,f[4]) for n,f in A]
    z=[(N[a[0]-1][0],N[b[0]-1][0],a[1][4],b[1][4]) for a,b in zip(A,A[1:]) if a[1][4]*b[1][4]<0]
    for x0,x1,a,b in z: x=x0+(x1-x0)*a/(a-b); print(nm,'zero moment at',round(min(x,30000-x)/math.cos(math.radians(5))))
    s=1 if A[-1][1][4]>0 else -1; print(nm,'max sag',max((s*f[4]/1e6,round(N[n-1][0])) for n,f in A))
c,g=model(sway=840.); r=run(c); print('sway',[n['displacement'][0] for n in r[-1]['nodes'][:2]]); print('sway no haunch',run(model(sway=840.,haunch=False)[0])[-1]['nodes'][0]['displacement'][0])
