"""A square steel tube between a hot tank wall (x = 0) and a cold wall (x = L), welded to an end plate at each end, four bolts per plate. mm, t, s, N, MPa; heat in mW (t mm2/s3)."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
B,T,TP,PL=60.,4.,12.,130.; LEN=800.; BOLT,PAD=48.,8.                                      # tube outside, its wall, end plates (thickness, side), bolts at +-BOLT, half a washer
E,NU,AL,K,FY=210e3,.3,12e-6,50.,355.; HOT,COLD,AIR=250.,20.,20.; FILM,EPS=8e-3,.8          # S355; mW/(mm K); film in mW/(mm2 K) = 8 W/(m2 K); painted or rusty steel radiates 0.8
A=B*B-(B-2*T)**2; I=(B**4-(B-2*T)**4)/12; P=4*B; LT=LEN-2*TP                               # tube: area, second moment, outside girth, free length
class Arm:
    def __init__(s,h=12.,nw=1,slide=False,lift=0.,film=FILM,eps=EPS,hot=HOT,insulated=False,back='whole',grow=True,ref=AIR):
        """back: the 'whole' back of the plates rests on the walls, or only the 'bolts' hold; grow: the hot plate's bolts move apart with the hot tank"""
        m=s.m=Mesh(); a,b=B/2-T,B/2; s.H=[]
        def seg(x0,x1,h): n=max(1,round((x1-x0)/h)); return [x0+(x1-x0)*i/n for i in range(n+1)]
        cut=sorted({-PL/2,PL/2,0.,-b,-a,a,b}|{q*BOLT+r*PAD for q in (-1,1) for r in (-1,1)}); Y=[cut[0]]
        for p,q in zip(cut,cut[1:]): Y+=seg(p,q,h)[1:] if q-p>T+1e-6 else [p+(q-p)*(i+1)/nw for i in range(nw)] if abs(q-p-T)<1e-6 else [q]
        # finer near the plates
        X1=seg(TP,TP+48.,6.)+seg(TP+48.,LEN-TP-48.,16.)[1:]+seg(LEN-TP-48.,LEN-TP,6.)[1:]
        def block(X,Ys,Zs,part): s.H+=[(part,q,e) for q,e in m.hexes(lambda u,v,w:(u,v,w),X,Ys,Zs,part)]
        block(seg(0.,TP,TP/2),Y,Y,'plates'); block(seg(LEN-TP,LEN,TP/2),Y,Y,'plates')
        y1=[y for y in Y if -b-1e-9<=y<=-a+1e-9]; y2=[y for y in Y if -a-1e-9<=y<=a+1e-9]; y3=[y for y in Y if a-1e-9<=y<=b+1e-9]
        for Ys,Zs in ((y1,y1),(y2,y1),(y3,y1),(y1,y2),(y3,y2),(y1,y3),(y2,y3),(y3,y3)): block(X1,Ys,Zs,'tube')
        z=m.xyz; f='/tmp/arm_%d.inp'%os.getpid(); m.write(f); s.f=f
        N=lambda n,g:("model.set.create",{"name":n,"nodes":[i+1 for i,q in enumerate(z) if g(*q)]})
        pad=lambda y:abs(abs(y)-BOLT)<PAD+1e-6
        # outside faces of the tube: hexahedron faces, by position
        F={1:(0,1,2,3),2:(4,5,6,7),3:(0,1,5,4),4:(1,2,6,5),5:(2,3,7,6),6:(3,0,4,7)}; con={}; [con.setdefault(l,n) for (k,p),els in m.el.items() for l,n in els]
        out=[{"element":e,"face":k} for part,q,e in s.H if part=='tube' for k,c in F.items() if any(all(abs(sg*z[con[e][i]-1][ax]-b)<1e-6 for i in c) for ax in (1,2) for sg in (-1,1))]
        s.outside=len(out)
        c=s.c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),N('hot',lambda x,y,q:x<1e-6),N('cold',lambda x,y,q:x>LEN-1e-6),N('bolts_hot',lambda x,y,q:x<1e-6 and pad(y) and pad(q)),N('bolts_cold',lambda x,y,q:x>LEN-1e-6 and pad(y) and pad(q)),
          ("model.set.create",{"name":"outside","faces":out}),
          ("model.material.create",{"name":"S355","density":7.85e-9,"elastic":{"type":"isotropic","young":E,"poisson":NU},"thermal":{"conductivity":K,"expansion":AL,**({} if ref is None else {"reference_temperature":ref})}})]
        for part in ('plates','tube'): c.append(("model.section.create",{"name":part,"set":part,"material":"S355","kind":{"type":"solid"}}))
        L=[]
        if not insulated:
            if film: c.append(("model.load.create",{"name":"air","type":"convection","set":"outside","film":film,"sink":AIR})); L.append('air')
            if eps: c.append(("model.load.create",{"name":"glow","type":"radiation","set":"outside","emissivity":eps,"ambient":AIR})); L.append('glow')
        def bc(n,p): c.append(("model.boundary_condition.create",{"name":n,**p})); return n
        s.heat=L; s.bc=[bc('hot',{"type":"temperature","target":{"set":"hot"},"value":hot}),bc('cold',{"type":"temperature","target":{"set":"cold"},"value":COLD}),
             bc('wall',{"type":"displacement","target":{"set":"bolts_cold"},"values":[None,0,0,None,None,None]}),bc('tank_x',{"type":"displacement","target":{"set":'hot' if back=='whole' else 'bolts_hot'},"values":[0]+[None]*5})]
        if not slide: s.bc.append(bc('wall_x',{"type":"displacement","target":{"set":'cold' if back=='whole' else 'bolts_cold'},"values":[0]+[None]*5}))
        g=AL*(hot-AIR) if grow else 0.
        for ax in (1,2):                                                  # every line of bolt nodes moves with the tank's own growth
            for i,v in enumerate(sorted({round(q[ax],6) for q in z if q[0]<1e-6 and pad(q[1]) and pad(q[2])})):
                n='g%d_%d'%(ax,i); c.append(("model.set.create",{"name":n,"nodes":[j+1 for j,q in enumerate(z) if q[0]<1e-6 and pad(q[1]) and pad(q[2]) and abs(q[ax]-v)<1e-6]})); w=[None]*6; w[ax]=g*v+(lift if ax==2 else 0); s.bc.append(bc(n,{"type":"displacement","target":{"set":n},"values":w}))
        c.append(("model.step.create",{"name":"Hot","procedure":{"type":"coupled_temperature_displacement"},"boundary_conditions":s.bc,"loads":L}))
    def solve(s,more=()):
        try: r=run(s.c+[("solve.static",{"step":"Hot"})]+list(more))
        finally: os.remove(s.f)
        return r[len(s.c):]
if __name__=='__main__':
    import json; a=Arm(); r=a.solve([("results.reactions",{"step":"Hot","sets":["hot","cold"]})]); print(len(a.m.xyz),a.m.n,a.outside); [print(json.dumps(x,ensure_ascii=False)[:2500],'\n') for x in r]
