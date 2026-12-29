import sys; sys.path.insert(0,'..'); from fc import *; import math
def build(haunch=True,nz=4,scale=1.0):
    t=math.tan(math.radians(5));cs=math.cos(math.radians(5)); L=30000;m=Mesh()
    dc=(500-16)/2; dr=(450-14.6)/2/cs; ax=lambda x:6000+x*t
    x1=3020.; lin=lambda a,b,n:[a+(b-a)*i/n for i in range(n+1)]
    S=lambda v:max(2,2*round(v/scale/2))
    X=lin(dc,x1,S(36))+lin(x1,L/2,S(150))[1:]
    nw=S(8); nh=S(8)
    hd=(225+503-8.6)/cs-dr  # middle flange to haunch flange, at the column face x=250
    low=lambda x:ax(x)-dr-(hd*(x1-x)/(x1-250) if haunch else 0)
    for side in (0,1):
        sx=lambda x:L-x if side else x
        def flange(line,w,part,n=nz):
            m.grid([[(sx(x),y,z) for z in lin(-w/2,w/2,n)] for x,y in line],part)
        top=[(x,ax(x)+dr) for x in X]; bot=[(x,ax(x)-dr) for x in X]
        m.grid([[(sx(x),y,0) for y in lin(ax(x)-dr,ax(x)+dr,nw)] for x in X],'rweb'); flange(top,190,'topf'); flange(bot,190,'rfl')
        yT=ax(dc)+dr; yB=ax(dc)-dr; ylow=low(dc)
        if haunch:
            Xh=[x for x in X if x<=x1+1e-6]
            m.grid([[(sx(x),y,0) for y in lin(low(x),ax(x)-dr,nh)] for x in Xh],'hweb'); flange([(x,low(x)) for x in Xh],210,'hfl')
        ys=lin(0,ylow,S(60))+(lin(ylow,yB,nh)[1:] if haunch else [])+lin(yB,yT,nw)[1:]
        xs=lin(-dc,dc,S(8))
        m.grid([[(sx(x),y,0) for y in ys] for x in xs],'cweb')
        for x in (-dc,dc): m.grid([[(sx(x),y,z) for z in Z(y,yT,yB,ylow if haunch else -1,nz)] for y in ys],'cfl')
        for y,w in ((yT,190),(yB,190),(ylow,210)): 
            if y==ylow and not haunch: continue
            m.grid([[(sx(x),y,z) for z in lin(-w/2,w/2,nz)] for x in xs],'stiff')
    return m,dict(yT=yT,yB=yB,ylow=ylow,dc=dc,ys=ys)
def Z(y,yT,yB,yl,nz):
    # flange nodes at the plates' widths where they meet
    w=190. if min(abs(y-yT),abs(y-yB))<1e-6 else 210. if abs(y-yl)<1e-6 else 200.
    return [-w/2+w*i/nz for i in range(nz+1)]
TH=dict(rweb=9.4,topf=14.6,rfl=14.6,hweb=11.1,hfl=17.2,cweb=10.2,cfl=16.,stiff=16.)
def cmds(m,g,inp,thick=TH,q=9.591*0+1.35*2.16+1.5*4.45,ehf=600.,load=1):
    m.write(inp); cs=math.cos(math.radians(5)); c=[("deck.read",{"format":"abaqus","path":os.path.abspath(inp),"units":"mm-t-s-N-MPa"})]
    parts=list(dict.fromkeys(p for _,p in m.el))
    c.append(("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":210000,"poisson":.3},"density":7.85e-9}))
    for p in parts:
        c.append(("model.set.create",{"name":"e_"+p,"elements":m.sets[p]}))
        c.append(("model.section.create",{"name":"s_"+p,"set":"e_"+p,"material":"St","kind":{"type":"shell","thickness":thick[p]}}))
    base=[[i+1 for i,p in enumerate(m.xyz) if abs(p[1])<1e-6 and (p[0]<5000)==(k==0)] for k in (0,1)]
    for k,n in enumerate(base):
        c+= [("model.set.create",{"name":"base%d"%k,"nodes":n}),("model.reference_point.create",{"name":"RP%d"%k,"xyz":[30000*k,0,0]}),
             ("model.coupling.create",{"name":"c%d"%k,"reference_point":"RP%d"%k,"set":"base%d"%k,"kind":"kinematic"}),
             ("model.boundary_condition.create",{"name":"pin%d"%k,"type":"displacement","target":{"reference_point":"RP%d"%k},"values":[0,0,0,0,0,None]})]
    c.append(("model.set.create",{"name":"web","nodes":[i+1 for i,p in enumerate(m.xyz) if abs(p[2])<1e-6 and p[1]>1]}))
    c.append(("model.boundary_condition.create",{"name":"pl","type":"displacement","target":{"set":"web"},"values":[None,None,0,None,None,None]}))
    c.append(("model.set.create",{"name":"tf","faces":[{"element":e,"face":1} for e in m.sets['topf']]}))
    eaves=[min(range(len(m.xyz)),key=lambda i:abs(m.xyz[i][0]-x)+abs(m.xyz[i][1]-6000)+abs(m.xyz[i][2]))+1 for x in (0,30000)]
    return c,eaves

if __name__=="__main__":
    for haunch,scale in ((True,1),(True,.6),(False,1)):
        m,g=build(haunch,4 if scale==1 else 6,scale); c,ev=cmds(m,g,'shell.inp')
        cs=math.cos(math.radians(5)); q=1.35*2.16+1.5*4.45
        c+=[("model.load.create",{"name":"q","type":"force","target":{"set":"tf"},"vector":[0,-q*(30000-2*g['dc']),0]}),
            ("model.load.create",{"name":"g","type":"gravity","acceleration":[0,-9810*1.35,0]}),
            ("model.set.create",{"name":"ev","nodes":ev}),
            ("model.load.create",{"name":"ehf","type":"force","target":{"set":"ev"},"vector":[1200,0,0]}),
            ("model.set.create",{"name":"side","nodes":ev[:1]}),
            ("model.load.create",{"name":"sw","type":"force","target":{"set":"ev"},"vector":[1680,0,0]})]
        bc=["pin0","pin1","pl"]
        c+=[("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":bc,"loads":["q","g","ehf"]}),
            ("solve.static",{"step":"U"})]
        n=len(c); ap=m.node((15000,g['yT'],0)) if 0 else min(range(len(m.xyz)),key=lambda i:abs(m.xyz[i][0]-15000)+abs(m.xyz[i][1]-6000-15000*math.tan(math.radians(5)))+abs(m.xyz[i][2]))+1
        c.append(("solve.probe",{"step":"U","nodes":[ap,ev[0]]}))
        r=run(c,'shell.json')
        s=r[n-1]; print(haunch,scale,'nodes',len(m.xyz),'warn',s['warnings'][:3])
        for p in s['reference_points']: print(p['name'],[round(v/1e3,2) for v in p['reaction'][:3]],p['reaction'][5])
        print('apex',r[-1]['nodes'][0]['displacement'],'eaves',r[-1]['nodes'][1]['displacement'])

        d=[x for x in c[:n-2]]
        for k in (0,1): d.append(("model.connector.create",{"name":"b%d"%k,"kind":"bushing","first":{"reference_point":"RP%d"%k},"axis":[0,0,1],"stiffness":[0,0,0,.1*4*210000*482e6/6000,0,0]}))
        d+=[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":bc,"loads":["sw"]}),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","nodes":ev})]
        print('sway',[round(x['displacement'][0],3) for x in run(d,'sway.json')[-1]['nodes']])
