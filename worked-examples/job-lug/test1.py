"""The tested joint: Conde, Simoes da Silva, Tankova, Simoes and Abecasis, J. Constr. Steel Res. 201 (2023) 107752, prototype 1 (measured sizes, Tables 2 and 3; Figures 5, 10 and 12)."""
from model import *
import time
W1,T1,H1,W2,T2,H2,DP=120.5,10.1,36.8,120.6,15.,36.7,35.8; END,BACK,CUT=70.,130.,25.; ZI,ZO=10.,29.      # inner face of the 15 mm plates and of the 10 mm plates from the middle: 20 mm bar between, 78 mm over the outer ones
def true(E,fy,plateau,pts):
    """engineering stress over strain to true stress over plastic strain"""
    o=[(0.,fy)]+([(plateau,fy*(1+plateau))] if plateau else [])
    for e,q in pts: t=q*(1+e); o.append((math.log(1+e)-t/E,t))
    return [(round(a,5),round(b,2)) for a,b in o]
PIN=true(213400.,321.,0,[(.01,390),(.02,470),(.03,530),(.04,575),(.05,600),(.06,622),(.08,647),(.10,660),(.138,671)])        # read from Figure 8
SHAPE=[(.02,.34),(.03,.56),(.04,.72),(.05,.81),(.06,.88),(.08,.947),(.10,1.),(.135,1.)]                                     # the plates' curve is not printed: measured yield and strength, the way between as in the other steel of Figure 8
PLATE=true(210700.,395.,.008,[(e,395+f*309) for e,f in SHAPE]); PLATE2=true(215200.,427.,.008,[(e,427+f*280) for e,f in SHAPE])
def tested(n=36,nz=(2,2),elastic=False,mu=0.,shift=0.,**k):
    j=Joint(); j.plate('outer',1,ZO-.1,ZO-.1+T1,H1,W1/2,END,BACK,CUT,n=(max(4,n//4),n),nz=nz[0]); j.plate('inner',-1,ZI,ZI+T2,H2,W2/2,END,BACK,CUT,n=(max(4,n//4),n),nz=nz[1])
    hole=dict(j.hole); Z=sorted({0.,5.,ZI,ZI+T2/2,ZI+T2,ZO-.1,ZO-.1+T1/2,ZO-.1+T1,ZO-.1+T1+4}); a=(H1-DP)/2; b=(H2-DP)/2; j.pin(DP,None,(a-b)/2,Z,n=(max(3,n//8),n)); j.finish()
    # the pin touches the outer plate at +x and the inner one at -x: the plates are moved onto it, and a hair further, so that not only one line of nodes touches
    bite=.5*(math.pi/n)**2; a+=bite; b+=bite
    j.m.xyz=[(x+((a-b)/2-a if p=='outer' else (a-b)/2+b if p=='inner' else 0.),y,z) for (x,y,z),p in zip(j.m.xyz,j.owner)]; j.m.write(j.f)
    x0=(a-b)/2; j.nodes('y0',lambda x,y,z:abs(y)<1e-5); j.nodes('z0',lambda x,y,z:abs(z)<1e-5,'pin'); j.nodes('weld',lambda x,y,z:x<x0-a-BACK+1e-4,'outer'); j.nodes('bar',lambda x,y,z:x>x0+b+BACK-1e-4,'inner')
    skin=[f for f,i,q,kk in j.skin]; mid=lambda kk:(Z[kk]+Z[kk+1])/2
    j.faces('h_outer',hole['outer']); j.faces('h_inner',hole['inner']); j.faces('p_outer',[f for f,i,q,kk in j.skin if ZO-1<mid(kk)<ZO+T1]); j.faces('p_inner',[f for f,i,q,kk in j.skin if ZI<mid(kk)<ZI+T2])
    j.steel('Plate10',210700.,None if elastic else PLATE); j.steel('Plate15',215200.,None if elastic else PLATE2); j.steel('Pin',213400.,None if elastic else PIN)
    for p,m in (('outer','Plate10'),('inner','Plate15'),('pin','Pin')): j.section(p,m)
    j.contact('outer','h_outer','p_outer',mu); j.contact('inner','h_inner','p_inner',mu); j.bc=[j.hold('y0',(None,0,None)),j.hold('z0',(None,None,0)),j.hold('weld',(0,0,0)),j.hold('bar_yz',(None,0,0),'bar')]
    j.x0=(x0-a,x0+b); return j
GAUGE={'CH009':(0,25.5),'CH008':(0,39.5),'CH007':(0,53.5),'CH013':(34,0),'CH014':(49,0)}                                         # middle of each gauge, from the hole's centre
def pull(U=(.2,.4,.6,.8,1.,1.3,1.6,2.,2.5,3.,4.,5.,6.,8.,10.),geo=True,show=True,mi=30,**k):
    j=tested(**k); at=[]; top=ZO-.1+T1-1e-4
    for x,y in GAUGE.values(): at+=[[j.x0[0]+x-2.5,y+1e-3,top],[j.x0[0]+x+2.5,y+1e-3,top]]
    at+=[[-DP/2*0+DP/2-.02,.01,0.3],[-DP/2+.02,.01,.3]]; last=None; n=[]
    for i,u in enumerate(U): b=j.hold('u%d'%i,(u,None,None),'bar'); j.step('S%d'%i,j.bc+[b],after=last,nonlinear_geometry=geo,max_iterations=mi,initial_increment=.25 if i==0 else .5); last='S%d'%i; n.append(last)
    t=time.time(); done=[]; more=[]
    for q in n: more+=[("solve.nonlinear",{"step":q})]
    for q in n: more+=[("results.reactions",{"step":q,"sets":["bar"]}),*[("results.path",{"step":q,"field":"displacement_x","points":[at[2*g],at[2*g+1]],"samples":2}) for g in range(5)]]
    r=j.solve(more)
    if isinstance(r,str): print('stops:',r); return None
    for i,u in enumerate(U):
        q,re=r[i],r[len(U)+6*i]; F=4*re['sets'][0]['force'][0]/1e3; d=[x['values'] for x in r[len(U)+6*i+1:len(U)+6*i+6]]; e=[(v[1]-v[0])/5*1e6 if None not in v else float('nan') for v in d]
        done.append((u,F,e,q['max_plastic_strain']['value'] if q.get('max_plastic_strain') else 0.,sum(len(z['increments']) for z in [q]),q['warnings']))
        if show: print('%.2f mm  %.0f kN |'%(u,F),' '.join('%s %.0f'%(g,v) for g,v in zip(GAUGE,e)),'| plastic %.3f, %d increments'%done[-1][3:5],[w[:90] for w in q['warnings'] if 'overclosure' not in w][:2],flush=True)
    print('%d nodes, %.0f s'%(len(j.m.xyz),time.time()-t)); return done
if __name__=='__main__': print(PLATE,PIN); print(volume(tested())); pull(n=int(sys.argv[1]) if sys.argv[1:] else 36)
