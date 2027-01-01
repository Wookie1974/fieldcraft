"""The whole pipe, three ways: all beams, beams with a shell elbow, all shells. Anchor loads and the stress in the elbow."""
from pipe import *
from hand import *
# FieldCraft's beams and shells take no thermal strain. Warm the whole pipe evenly and it keeps its shape and only grows, so the same happens when it stays cold and its far anchor is moved back by what it would have grown.
BACK=[-AL*DT*LA,-AL*DT*LB,0,0,0,0]
def finish(c,near,far,extra=(),load=()):
    return c+[("model.boundary_condition.create",{"name":"near","type":"fixed","target":near}),("model.boundary_condition.create",{"name":"far","type":"displacement","target":far,"values":BACK}),*load,
              ("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["near","far"],"loads":[x[1]["name"] for x in load]}),("solve.static",{"step":"S"}),*extra]
BI=4.
PIPE={"type":"pipe","radius":RO,"thickness":T}
def beam(part,mat='Steel',prof=None): return ("model.section.create",{"name":part,"set":part,"material":mat,"kind":{"type":"beam","profile":prof or PIPE,"orientation":[0,0,1]}})
def line(what,q,f,mf,mn): print('%-34s %6d unknowns | far %.0f, %.0f N, %.3f kN m; near %.3f kN m | %s'%(what,q['dofs'],f[0],f[1],mf/1e6,mn/1e6,[w[:110] for w in q['warnings']]),flush=True)
def hoop(r,g,net_c,rings,i,face,what='hoop'):
    "largest stress round the pipe on a face of ring i of the elbow (node averages)"
    Q={x['element']:x for x in r['elements']}; conn={p['label']:p['nodes'] for n,p in net_c if n=='mesh.element.add' and p['label'] in Q}; cx,cy=LA-R,R; best=(0,0,0)
    for n in rings[i]:
        S=[Q[e][face][c.index(n)] for e,c in conn.items() if n in c]; s=[sum(v)/len(S) for v in zip(*S)]; x,y,z=g.xyz[n]; a=math.atan2(x-cx,cy-y); nx,ny=-math.sin(a),math.cos(a); mx,my=cx+R*math.sin(a),cy-R*math.cos(a); th=math.atan2(z,(x-mx)*nx+(y-my)*ny)
        h=(-math.sin(th)*nx,-math.sin(th)*ny,math.cos(th)); v=s[0]*h[0]**2+s[1]*h[1]**2+s[2]*h[2]**2+2*(s[3]*h[0]*h[1]+s[4]*h[0]*h[2]+s[5]*h[1]*h[2]); vm=math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2))
        if abs(v)>abs(best[0]): best=(v,math.degrees(th),vm)
    return best
def shells(na=12,ne=9,full=False,stub=500.,p=0.):
    "a shell elbow with 500 mm of pipe at each end, beams for the rest; or shells from anchor to anchor"
    g=Net(); a=LA-R if full else stub; b=LB-R if full else stub; x0=LA-R-a; n1,n2=full if full else (8,8)
    st=straight(x0,0,0,a,n1,'pipe',1./BI if full else .2)[:-1]+bend(LA-R,R,R,0,ne)+straight(LA,R,math.pi/2,b,n2,'pipe',BI if full else 5.)[1:]
    (ra,rb),rings=g.tube(st,RM,na,'x'); i0,i1=2*n1,2*n1+2*ne
    c=[]; A,Bp=(x0,0,0),(LA,R+b,0); near,far={"reference_point":"A"},{"reference_point":"B"}
    if not full:
        l1=g.beams([(x0*i/8,0,0) for i in range(9)],'legs'); l2=g.beams([(LA,R+b+(LB-R-b)*i/8,0) for i in range(9)],'legs'); ra.append(l1[-1]); rb.append(l2[0]); c+=[beam('legs'),ns('near',[l1[0]]),ns('far',[l2[-1]])]; near,far={"set":"near"},{"set":"far"}
    load=[("model.load.create",{"name":"p","type":"pressure","set":"inside","magnitude":-p})] if p else []
    c=[UMM,*g.c,*elsets(g),iso('Steel',E,NU),shell('pipe',T),shell('elbow',T),*c,*rigid('A',A,ra),*rigid('B',Bp,rb)]
    rx=[("results.reactions",{"step":"S","sets":["near"],"about":[0,0,0]}),("results.reactions",{"step":"S","sets":["far"],"about":[LA,LB,0]})] if not full else []
    r=run(finish(c,near,far,[*rx,("solve.probe",{"step":"S","elements":g.sets['elbow']})],load)); q=r[-2-len(rx)]
    if full: w={x['name']:x['reaction'] for x in q['reference_points']}; f=w['B'][:3]; mf=w['B'][5]; mn=w['A'][5]
    else: f=r[-2]['sets'][0]['force']; mf=r[-2]['sets'][0]['moment'][2]; mn=r[-3]['sets'][0]['moment'][2]
    line(('shells' if full else 'beams, shell elbow')+', %d round, %d along'%(2*na,2*ne),q,f,mf,mn); fx,fy=f[0],f[1]
    M=lambda i:(lambda x,y:-fx*(LB-y)+fy*(LA-x)+mf)(*st[i][:2]); out=[]
    for i in (i0,(i0+i1)//2,i1): 
        m=abs(M(i)); out.append('%.2f kN m, M/Z %.1f: hoop inside %.1f, outside %.1f, von Mises %.1f'%(m/1e6,m/Z,hoop(r[-1],g,g.c,rings,i,'bottom')[0],hoop(r[-1],g,g.c,rings,i,'top')[0],max(hoop(r[-1],g,g.c,rings,i,f_)[2] for f_ in ('top','bottom'))))
    print('     elbow start | middle | end: '+' | '.join(out),flush=True); return r,g
def beams(k=None,ne=8,nl=12):
    "k: the elbow's bending stiffness divided by k (a 'general' section)"
    g=Net(); a=LA-R; pts=[(a*i/nl,0,0) for i in range(nl)]+[(a+R*math.sin(i/ne*math.pi/2),R-R*math.cos(i/ne*math.pi/2),0) for i in range(ne+1)]+[(LA,R+(LB-R)*i/nl,0) for i in range(1,nl+1)]
    n=[g.node(*p) for p in pts]
    for i,(x,y) in enumerate(zip(n,n[1:])): g.el('beam2',[x,y],'elbow' if nl<=i<nl+ne else 'legs')
    gen={"type":"general","area":AR,"iy":I/(k or 1),"iz":I/(k or 1),"torsion":2*I/(k or 1),"shear_y":AR*KS,"shear_z":AR*KS}
    c=[UMM,*g.c,*elsets(g),ns('everything',n),iso('Steel',E,NU),beam('legs'),beam('elbow',prof=gen if k else None),ns('near',[n[0]]),ns('far',[n[-1]])]
    r=run(finish(c,{"set":"near"},{"set":"far"},[("results.reactions",{"step":"S","sets":["near"],"about":[0,0,0]}),("results.reactions",{"step":"S","sets":["far"],"about":[LA,LB,0]}),("solve.probe",{"step":"S","elements":g.sets['elbow']})]))
    f,m=r[-2]['sets'][0]['force'],r[-2]['sets'][0]['moment']; line('beams'+(', elbow %.2f times softer'%k if k else ''),r[-4],f,m[2],r[-3]['sets'][0]['moment'][2])
    return r,g
if __name__=='__main__':
    for k in (1.,K):
        fx,fy,mz,M=expand(k); print('by hand, k %.2f: far %.0f, %.0f N, %.3f kN m; near %.3f'%(k,fx,fy,mz/1e6,-M(0,0)/1e6))
    for k in (None,K): beams(k);
    for n in ((8,6),(12,9),(18,14),(24,18)): shells(*n)
    for l in ((40,30),(80,60),(160,120)): shells(12,9,full=l)
