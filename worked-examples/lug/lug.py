import sys,math; sys.path.insert(0,'..'); from fc import *
LAM={'iso':(57890,57890,22090,.310),'0':(146900,10890,6412,.380),'90':(10890,146900,6412,.028),'0/90':(79500,79500,6412,.052),'45':(22250,22250,37770,.735),'0/45':(64200,28210,27320,.699)}
def go(lam,w,nth=90,e=10.,q='CPS4',nr=None,rigid=False):
    m=Mesh(tol=1e-6); R=.5; H=w/2.; s=1/nth
    def outer(th):
        c,sn=math.cos(th),math.sin(th); k=H/max(abs(c),sn); return (k*c,k*sn)
    # element edges on the square at its corners
    A=[math.pi*i/nth for i in range(nth+1)]
    rr=graded(0,1,math.pi*R/nth/max(.3,(H-R))*.6,.12) if H>1.01 else graded(0,1,.04,.12)
    def ring(i,j): # half steps
        th=math.pi*i/(2*nth); u=rr[j//2] if j%2==0 else (rr[j//2]+rr[j//2+1])/2; o=outer(th); return ((1-u)*R*math.cos(th)+u*o[0],(1-u)*R*math.sin(th)+u*o[1],0.)
    def patch(P,nu,nv,part,rev=False):
        out={}
        for a in range(nu):
            for b in range(nv):
                l=[(0,0),(2,0),(2,2),(0,2),(1,0),(2,1),(1,2),(0,1)]
                if rev: l=[(0,0),(0,2),(2,2),(2,0),(0,1),(1,2),(2,1),(1,0)]
                out[a,b]=m.add(q,[m.node(P(2*a+x,2*b+y)) for x,y in l[:8 if q=='CPS8' else 4]],part)
        return out
    pl=patch(ring,nth,len(rr)-1,'plate',True)          # u: angle, v: outward; reversed to be counter-clockwise
    ys=sorted({round(ring(2*i,2*(len(rr)-1))[1],9) for i in range(nth+1) if abs(ring(2*i,2*(len(rr)-1))[0]-H)<1e-9})
    mid=lambda V,i:V[i//2] if i%2==0 else (V[i//2]+V[i//2+1])/2
    for sg,L_ in ((1,e),(-1,10.)):
        if L_<=H+1e-9: continue
        xs=graded(H,L_,.15*max(1,H/2),1.); 
        patch(lambda i,j:(sg*mid(xs,i),mid(ys,j),0.),len(xs)-1,len(ys)-1,'plate',sg<0)
    # pin: a separate body with its own nodes
    n0=len(m.xyz); key,m.key=m.key,{}; pr=graded(.12,.5,.06,.018); pin=patch(lambda i,j:(mid(pr,j)*math.cos(math.pi*i/(2*nth)),mid(pr,j)*math.sin(math.pi*i/(2*nth)),0.),nth,len(pr)-1,'pin',True); keyp,m.key=m.key,key
    m.write('lug.inp'); E1,E2,G,nu=LAM[lam]; c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath('lug.inp')})]
    el={"type":"isotropic","young":E1,"poisson":nu} if lam=='iso' else {"type":"engineering_constants","young":[E1,E2,E2],"poisson":[nu,min(nu,.3)*0+0.,0.],"shear":[G,G,G]}
    c+=[("model.material.create",{"name":"lam","elastic":el}),("model.material.create",{"name":"steel","elastic":{"type":"isotropic","young":2.1e8 if rigid else 2.1e5,"poisson":.3}})]
    for p,mt in (('plate','lam'),('pin','steel')): c+=[("model.set.create",{"name":"e"+p,"elements":m.sets[p]}),("model.section.create",{"name":p,"set":"e"+p,"material":mt,"kind":{"type":"plane_stress","thickness":1.}})]
    # hole edge: v=0 side of the reversed patch is its last edge (nodes 4-1); pin rim: v=end, edge 2 (nodes 2-3)
    c+=[("model.set.create",{"name":"hole","edges":[{"element":pl[a,0],"edge":4} for a in range(nth)]}),("model.set.create",{"name":"rim","edges":[{"element":pin[a,len(pr)-2],"edge":2} for a in range(nth)]})]
    c.append(("interaction.contact.pair",{"name":"fit","main":"rim","secondary":"hole"}))
    S=lambda n,f,v:c.extend([("model.set.create",{"name":n,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(i,p)]}),("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*4})])
    S('sym',lambda i,p:abs(p[1])<1e-7,[None,0]); S('core',lambda i,p:i>=n0 and math.hypot(p[0],p[1])<.12+1e-6,[0,0]); L_=max(10.,H)
    S('end',lambda i,p:abs(p[0]+L_)<1e-6,[-.01,None])
    c+=[("model.step.create",{"name":"P","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"max_iterations":60,"initial_increment":1.},"boundary_conditions":["sym","core","end"],"loads":[]}),("solve.nonlinear",{"step":"P"}),("results.reactions",{"step":"P","sets":["end"]})]
    hole=[m.node((R*math.cos(math.pi*i/nth),R*math.sin(math.pi*i/nth),0.)) for i in range(nth+1)]; c.append(("solve.probe",{"step":"P","nodes":hole})); r=run(c,'lug.json')
    P=2*abs(r[-2]['sets'][0]['force'][0]); by={x['node']:x['stress'] for x in r[-1]['nodes']}; out=[]
    for i,n in enumerate(hole):
        t=math.pi*i/nth; g=by[n]; cc,ss=math.cos(t),math.sin(t); out.append((180*i/nth,(g[0]*ss*ss+g[1]*cc*cc-2*g[3]*ss*cc)/P,(g[0]*cc*cc+g[1]*ss*ss+2*g[3]*ss*cc)/P))
    K=max(out,key=lambda x:x[1]); ca=next((a for a,_,rr_ in out if rr_>-.02),None); return K[1],K[0],ca,min(x[2] for x in out),len(m.xyz),r[-3].get('warnings'),out
if __name__=="__main__":
    T={'iso':{2:2.20,3:1.56,5:1.22,10:1.02,20:.94},'0':{2:4.37,3:3.29,5:2.69,10:2.33},'90':{2:3.45,3:2.67,5:2.24,10:2.03},'0/90':{2:3.33,3:2.49,5:2.05,10:1.78},'45':{2:2.20,3:1.92,5:1.71,10:1.57},'0/45':{2:2.28,3:1.53,5:1.19,10:.97}}
    for nth in (60,120):
        for w in (2,5): K,a,ca,srr,n,wr,_=go('iso',w,nth); print('iso w/d',w,'nth',nth,'Ktb %.3f at %g, contact to %s, bearing %.2f, nodes %d'%(K,a,ca,srr,n),'NASA',T['iso'][w],wr)
