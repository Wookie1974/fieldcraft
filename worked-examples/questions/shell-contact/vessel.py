"""The vessel of job 20, full of water, on a rigid saddle: welded to it, held only across it (may slide, may not lift), or lying loosely in it. vessel.py h main"""
import sys,os; sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../job-saddle')); from model import *; from zick import horn,k7
R,T,L,A,TH,B=1006.,12.,8000.,1200.,120.,250.; HD=503.; PAD=(132.,350.,12.); e=1e-6
RW=RHOW*((R-T/2)/R)**2; GAP=0.
def case(kind,pad,h,c=0.,main='block',loads=('water','steel'),p=0.,SP=1.):
    v=Vessel(R,T,L,A,TH,B,h=h,head=HD,saddle={'welded':'rigid','held':'loose','loose':'loose'}[kind],pad=PAD if pad else None,rw=RW)
    if kind=='held':                                 # the earlier bilateral saddle: across the wall only
        v.c[v.c.index(next(x for x in v.c if x[0]=='model.set.create' and x[1]['name']=='base'))]
    m=v.m; ph=v.ph; rows=[]; keep=[]
    if kind=='loose':
        xs=v.xs; X=[x for x in v.X if xs-B/2-e<=x<=xs+B/2+e]; S=[q for q in v.S if q>=R*ph-e]; ri=R+T/2+(PAD[2] if pad else 0.)+c; n0=len(m.xyz)
        at=lambda x,q,w:(x,(ri+w)*math.sin(q/R),(ri+w)*math.cos(q/R)-c); blk={}
        for i in range(len(X)-1):
            for j in range(len(S)-1):
                P=[at(X[i],S[j],0),at(X[i],S[j+1],0),at(X[i+1],S[j+1],0),at(X[i+1],S[j],0)]; Q=[at(X[i],S[j],60),at(X[i],S[j+1],60),at(X[i+1],S[j+1],60),at(X[i+1],S[j],60)]
                vol=lambda a,b,d,f:sum((b[k]-a[k])*((d[(k+1)%3]-a[(k+1)%3])*(f[(k+2)%3]-a[(k+2)%3])-(d[(k+2)%3]-a[(k+2)%3])*(f[(k+1)%3]-a[(k+1)%3])) for k in range(3))
                if vol(P[0],P[1],P[3],Q[0])<0: P,Q=P[::-1],Q[::-1]
                blk[i,j]=m.add('C3D8',[m.node(x) for x in P+Q],'block')
        m.write(v.f); nb=list(range(n0+1,len(m.xyz)+1)); i=[k for k,x in enumerate(v.c) if x[0]=='model.boundary_condition.create' and x[1]['name']=='base'][0]; s=[k for k,x in enumerate(v.c) if x[0]=='model.set.create' and x[1]['name']=='base'][0]
        v.c[s][1]['name']='side_out'; v.c[i]=("model.boundary_condition.create",{"name":"base","type":"fixed","target":{"set":"base"}}); v.c.insert(i,("model.set.create",{"name":"base","nodes":nb}))
        bot=next(k+1 for k,q in enumerate(m.xyz) if abs(q[0])<e and abs(q[1])<1e-3 and q[2]<-R+1)
        v.c+=[("model.section.create",{"name":"block","set":"block","material":"Steel","kind":{"type":"solid"}}),("model.set.create",{"name":"seat","faces":[{"element":q,"face":1} for q in blk.values()]}),("model.set.create",{"name":"one","nodes":[bot]}),("model.spring.create",{"name":"k","type":"spring","stiffness":SP,"first":{"set":"one"},"direction":{"dof":3}}),
              ("interaction.contact.pair",{"name":"c","main":"seat" if main=='block' else "side_out","secondary":"side_out" if main=='block' else "seat"})]
    ld=list(loads)+(v.pressure(p) if p else [])
    if kind!='loose': r=v.solve({'F':ld}); return v,r['F']
    els=v.inner; c_=list(v.c)+[("model.step.create",{"name":"F","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"max_iterations":200,"initial_increment":1.,"max_increment":1.},"boundary_conditions":v.bc,"loads":ld}),("solve.nonlinear",{"step":"F","max_factor_entries":1000000000}),("results.reactions",{"step":"F","sets":["base"]}),("solve.probe",{"step":"F","elements":els[:8000]})]; on=sorted({n for k_,l in m.el.items() for lb,n_ in l for n in n_ if lb in set(q for q,i,j in v.cyl)})
    c_.append(("solve.probe",{"step":"F","nodes":[n for n in on if m.xyz[n-1][2]<0 and v.xs-B/2-1<=m.xyz[n-1][0]<=v.xs+B/2+1] if main=='block' else nb})); r=run(c_,timeout=1500); return v,(r[-4],r[-3],{x['element']:x for x in r[-2]['elements']},r[-1])
def tell(nm,v,q):
    TB=v.table(q[2]); X,S=v.X,v.S; w=[x[:130] for x in q[0].get('warnings',[]) if 'linear' not in x]
    def at(x,p):
        i=min(range(len(X)),key=lambda k:abs(X[k]-x)); j=min(range(len(S)),key=lambda k:abs(S[k]/R-p)); g=[(a,c) for _,(ii,jj,z) in TB.items() for nn,xx,f,a,c in z if abs(xx-X[i])<1e-6 and abs(f-S[j]/R)<1e-6]; return [sum(t[s][k] for t in g)/len(g) for s,k in ((0,0),(1,0),(0,1),(1,1))]
    bx=[x for x in X if v.xs-B/2-e<=x<=v.xs+B/2+e]; h=[at(x,v.ph) for x in bx]; W=[(b-a)/2 for a,b in zip([bx[0]]+bx,bx+[bx[-1]])]; mean=sum(a[0]*b for a,b in zip(h,W))/B
    vm=lambda a:math.sqrt(a[0]**2-a[0]*a[1]+a[1]**2+3*a[2]**2); big=max((vm(z),s,round(x-v.xs),round(math.degrees(f))) for _,(i,j,g) in TB.items() for nn,x,f,a,c in g for s,z in (('out',a),('in',c)) if x>500)
    bt=at(v.xs,math.pi); print('%-22s force %.1f kN; horn round, outside: middle %.0f mean %.0f edge %.0f; inside middle %.0f; bottom out %.0f in %.0f; highest von Mises %.0f (%s, x %d, %d deg)'%(nm,2*q[1]['sets'][0]['force'][2]/1e3,at(v.xs,v.ph)[0],mean,h[-1][0],at(v.xs,v.ph)[1],bt[0],bt[1],*big),w,flush=True)
    if len(q)>3:
        C=q[0]['contacts'][0]; a=[(math.degrees(math.atan2(abs(v.m.xyz[z['node']-1][1]),v.m.xyz[z['node']-1][2])),v.m.xyz[z['node']-1][0]-v.xs,y['pressure']) for z in q[3]['nodes'] for y in (z.get('contact') or []) if y['status']=='closed']
        al=sum(1 for z in q[3]['nodes'] for y in (z.get('contact') or [])); print('   %d iterations, %d of %d nodes touch; highest pressure %.1f at %.0f deg, x %.0f; touching angles %s'%(q[0]['iterations'],len(a),al,*max((p,d,x) for d,x,p in a),sorted({round(d) for d,x,p in a})))
if __name__=='__main__':
    h=float(sys.argv[1]) if sys.argv[1:] else 24.; mn=sys.argv[2] if sys.argv[2:] else 'block'; Q=161e3*1.015
    print('Zick without pad: horn %.0f, with: %.0f'%(horn(Q,R,T,B,L,A,TH),horn(Q,R,T,B,L,A,132.)))
    for pad in (False,True):
        for k in ('welded','held','loose'):
            try: v,q=case(k,pad,h,main=mn); tell(k+(', pad' if pad else ''),v,q)
            except SystemExit as x: print(k,pad,'ERR',str(x)[:500])
