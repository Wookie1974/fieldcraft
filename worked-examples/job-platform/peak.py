"""Where the corner of the shell model is highest, and how the stress falls off: the largest von Mises stress of each plate's elements (either face), outside a distance d from the lines where plates meet at the corner."""
import sys; from job import *
def go(h):
    m,c=model('shells',h); S=('Sx','Sy'); c+=[("solve.static",{"step":s}) for s in S]; n=len(c); parts=('column','flange','web','plate','rim','stiff','deck'); parts=[p for p in parts if p in m.sets]; el={e:(p,k) for (k,p),L in m.el.items() for e,k in L}
    ask=[(s,p,m.sets[p][i:i+4000]) for s in S for p in parts for i in range(0,len(m.sets[p]),4000)]; r=run(c+[("solve.probe",{"step":s,"elements":e}) for s,p,e in ask])[n:]
    if '-v' in sys.argv: print(json.dumps(r[0]['elements'][0])[:1500]); return
    vm=lambda s: math.sqrt(s[0]**2+s[1]**2+s[2]**2-s[0]*s[1]-s[1]*s[2]-s[2]*s[0]+3*(s[3]**2+s[4]**2+s[5]**2)); top={}
    for (s,p,_),q in zip(ask,r):
        for e in q['elements']:
            pts=[m.xyz[i-1] for i in el[e['element']][1]]; x,y,z=[sum(a[k] for a in pts)/len(pts) for k in range(3)]; v=value(e,vm)
            d=min(math.hypot(max(0,abs(z-zz)),max(0,min(abs(x),abs(x-LX))-C2-.1,min(abs(y),abs(y-LY))-C2-.1)) for zz in (ZF,0.))
            for D in (0,15,30,60,100):
                if d>=D and v>top.get((p,D),(0,))[0]: top[p,D]=(v,s,[round(k) for k in (x,y,z)])
    print('mesh',h)
    for p in parts: print('  %-7s'%p,'; '.join('beyond %d mm %.0f %s'%(D,top[p,D][0],top[p,D][2]) for D in (0,15,30,60,100) if (p,D) in top))
def value(e,vm): return max(vm(s) for f in ('top','bottom') for s in ([e[f]] if isinstance(e[f][0],(int,float)) else e[f]))
if __name__=='__main__':
    for h in [float(a) for a in sys.argv[1:] if a[0]!='-']: go(h)
