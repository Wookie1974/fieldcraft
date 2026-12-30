"""More small models of silent.md, the less common cases. python3 silent2.py [name ...]"""
from silent import *
from fc import Mesh
def deck(m,*c): f='/tmp/s2_%d.inp'%os.getpid(); m.write(f); return [("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),*c]
def shrink():
    "a hot disc in a cold ring, linear bricks: how much of the matching mesh's force is left"
    def fit(nr,np):
        m=Mesh(tol=1e-7); H={}
        for part,n,(a,b) in (('pin',np,(4.,20.)),('ring',nr,(20.,40.))):
            off=1000*(part=='ring')                                              # own nodes for each part
            H[part]=m.hexes(lambda u,v,w,off=off:((a+(b-a)*u)*math.cos(v*math.pi/2)+off,(a+(b-a)*u)*math.sin(v*math.pi/2),2*w),6,n,1,part,False)
        m.xyz=[(x-1000 if x>500 else x,y,z) for x,y,z in m.xyz]; N=lambda g:[i+1 for i,x in enumerate(m.xyz) if g(x)]
        c=deck(m,nset('x0',N(lambda x:abs(x[0])<1e-5)),nset('y0',N(lambda x:abs(x[1])<1e-5)),nset('z0',N(lambda x:abs(x[2])<1e-5)),("model.set.create",{"name":"in","faces":[{"element":e,"face":6} for (i,j,k),e in H['ring'] if i==0]}),("model.set.create",{"name":"out","faces":[{"element":e,"face":4} for (i,j,k),e in H['pin'] if i==5]}),
            steel(thermal={"expansion":1.2e-5,"reference_temperature":0}),*[solid(p,formulation={"incompatible_modes":True}) for p in ('pin','ring')],("interaction.contact.pair",{"name":"fit","main":"in","secondary":"out"}),hold('x','x0',(0,)),hold('y','y0',(None,0)),hold('z','z0',(None,None,0)),
            ("model.load.create",{"name":"T","type":"temperature","target":{"set":"pin"},"value":100}),*solve(['x','y','z'],['T'],{"type":"nonlinear_static","nonlinear_geometry":False},"solve.nonlinear"))
        r=run(c)[-1]; return r['contacts'][0]['normal_force'],[w[:120] for w in r['warnings']]
    a=fit(12,12)[0]
    for q in ((12,8),(24,16),(8,12)): f,w=fit(*q); print('  ring with %d, disc with %d elements: %.0f %% of the force | %s'%(*q,100*f/a,w or 'no warning'))
def tie():
    "two bars, one on the other, a moment of 100 at the free end of the upper one"
    for x,what in ((4.,'ends in the middle of an element'),(3.,'ends at an element edge')):
        m=Mesh(tol=1e-7); lo=m.hexes(lambda u,v,w:(6*u,v,w),6,2,2,'low'); n1=len(m.xyz); up=m.hexes(lambda u,v,w:(x+6*u,v+50,1+w),4,2,2,'upp'); m.xyz=[(a,b-50 if b>25 else b,c) for a,b,c in m.xyz]
        r=run(deck(m,steel(),solid('low'),solid('upp'),nset('root',[i+1 for i,q in enumerate(m.xyz[:n1]) if abs(q[0])<1e-6]),*[("model.set.create",{"name":n,"faces":[{"element":e,"face":f} for (i,j,k),e in H if g(i,k)]}) for n,H,f,g in (('main',lo,2,lambda i,k:k==1),('under',up,1,lambda i,k:k==0),('end',up,4,lambda i,k:i==3))],
            ("interaction.tie",{"name":"glue","main":"main","secondary":"under"}),fix('fix','root'),("model.load.create",{"name":"M","type":"remote_load","set":"end","point":[x+6,.5,1.5],"force":[0,0,0],"moment":[0,100,0]}),*solve(['fix'],['M']),("results.reactions",{"step":"Step","sets":["root"],"about":[0,.5,.5]}))); print('  the lower bar %s: moment at the root %.1f of 100 | %s'%(what,abs(r[-1]['sets'][0]['moment'][1]),[w[:160] for w in r[-2]['warnings']] or 'no warning'))
def twist():
    "the twisted strip of MacNeal and Harder (1985), one end held, 1 at the other in its plane"
    for nx,ny in ((12,2),(24,4),(48,8),(96,16)):
        P=lambda i,j:(12*i/nx,1.1*(j/ny-.5)*math.cos(math.pi/2*i/nx),1.1*(j/ny-.5)*math.sin(math.pi/2*i/nx)); L=lambda i,j:1+i+(nx+1)*j; w=[(1 if 0<j<ny else .5)/ny for j in range(ny+1)]
        r=run([("model.units",{"system":"in-lbf-s-psi"}),*[("mesh.node.add",{"label":L(i,j),"xyz":list(P(i,j))}) for j in range(ny+1) for i in range(nx+1)],*[("mesh.element.add",{"label":1+i+nx*j,"kind":"quad4","nodes":[L(i,j),L(i+1,j),L(i+1,j+1),L(i,j+1)]}) for j in range(ny) for i in range(nx)],("model.set.create",{"name":"p","elements":list(range(1,nx*ny+1))}),
            ("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":29e6,"poisson":.22}}),shell('p',.32),nset('root',[L(0,j) for j in range(ny+1)]),nset('mid',[L(nx,j) for j in range(1,ny)]),nset('ends',[L(nx,0),L(nx,ny)]),fix('fix','root'),*[force(n,n,[0,0,q],distribution='per_node') for n,q in (('mid',w[1]),('ends',w[0]))],*solve(['fix'],['mid','ends']),("solve.probe",{"step":"Step","nodes":[L(nx,ny//2)]})])
        print('  %d x %d elements: %.0f %% of the published movement%s'%(nx,ny,100*r[-1]['nodes'][0]['displacement'][2]/.005424,said(r[-2])))
def curved():
    "even pressure all round a quarter ring with tet10: every stress should be -1"
    for n in (2,4,8):
        s=math.sqrt(.5); arc={"center":[0,0,0]}; cs=[]
        c=[[10,0,0],[20,0,0],[0,20,0],[0,10,0],[10,0,5],[20,0,5],[0,20,5],[0,10,5]]
        try: r=run(base(("mesh.block",{"body":"R","kind":"tet10","corners":c,"divisions":[2,n,1],"edges":[{"corners":[2,3],"arc":arc},{"corners":[4,1],"arc":arc},{"corners":[6,7],"arc":arc},{"corners":[8,5],"arc":arc}],"faces":{"6":"bore","4":"outside","2":"top","1":"low","3":"y0","5":"x0"}}),steel(),region('all',('R','')),solid('all'),*[region(q,('R',q)) for q in ('bore','outside','top','low','x0','y0')],region('press',('R','bore'),('R','outside'),('R','top')),
            hold('hx','x0',(0,)),hold('hy','y0',(None,0)),hold('hz','low',(None,None,0)),("model.load.create",{"name":"P","type":"pressure","set":"press","magnitude":1}),*solve(['hx','hy','hz'],['P']),("solve.probe",{"step":"Step","set":"all"}))); e=max(abs(v+(1 if k<3 else 0)) for q in r[-1]['nodes'] for k,v in enumerate(q['stress'])); print('  %g degrees per element: stress off by up to %.2f %%%s'%(90/n,100*e,said(r[-2])))
        except SystemExit as x: print('  ',str(x)[:300]); break
def decks():
    c=base(block('B',(0,0,0),(10,10,10),[1,1,1],'hex8',{"6":"root","4":"tip"}),steel(density=7.85e-9,plastic={"type":"table","points":[{"stress":250,"strain":0},{"stress":300,"strain":.1}]}),region('all',('B','')),solid('all'),region('root',('B','root')),fix('fix','root'),region('tip',('B','tip')),force('F','tip',[1,0,0]),("model.step.create",{"name":"Step","procedure":{"type":"nonlinear_static"},"boundary_conditions":["fix"],"loads":["F"]}))
    p='/tmp/s2.k'; r=run(c+[("deck.write",{"format":"lsdyna","path":p})]); t=open(p).read(); i=t.find('*DEFINE_CURVE'); print('  LS-DYNA file, points of the curve:',[l.split() for l in t[i:t.find('\n*',i+5)].split('\n')[1:] if not l.startswith('$') and len(l.split())==2],[w[:100] for w in r[-1].get('warnings',[])])
    P=[(0,0,0),(1,0,0),(1,1,0),(0,1,0),(.5,.5,1)]; c=[("model.units",{"system":"mm-t-s-N-MPa"}),*[("mesh.node.add",{"label":i+1,"xyz":list(q)}) for i,q in enumerate(P)],("mesh.element.add",{"label":1,"kind":"pyramid5","nodes":[1,2,3,4,5]}),("model.set.create",{"name":"all","elements":[1]}),steel(),solid('all'),nset('base',[1,2,3,4]),fix('fix','base')]
    c+=[x for f in (2,3) for x in (("model.set.create",{"name":"f%d"%f,"faces":[{"element":1,"face":f}]}),("model.load.create",{"name":"p%d"%f,"type":"pressure","set":"f%d"%f,"magnitude":f}))]+[("model.step.create",{"name":"Step","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["p2","p3"]})]
    p='/tmp/s2.bdf'; r=run(c+[("deck.write",{"format":"nastran","path":p})]); q=open(p).read().split('\n'); print('  Nastran file, two triangles of one pyramid:',[' '.join((l+n).split()) for l,n in zip(q,q[1:]) if l.startswith('PLOAD4')],[w[:100] for w in r[-1].get('warnings',[])])
def strain():
    r=run(base(block('B',(0,0,0),(100,10,10),[10,1,1],'hex8',{"6":"root","4":"tip"}),steel(plastic={"type":"table","points":[{"stress":250,"strain":0},{"stress":300,"strain":.1}]}),region('all',('B','')),solid('all',formulation={"incompatible_modes":True}),region('root',('B','root')),fix('fix','root'),region('tip',('B','tip')),hold('pull','tip',(1,)),*solve(['fix','pull'],[],{"type":"nonlinear_static"},"solve.nonlinear")))[-1]; print('  largest plastic strain:',r['max_plastic_strain'],'of 44 nodes and 10 elements',said(r))
def direction():
    r=run(base(*FLAT('plate',(0,0,0),100,60,10,6),steel(density=7.85e-9),shell('plate',3.),nset('root',[1+11*j for j in range(7)]),fix('fix','root'),("model.step.create",{"name":"Step","procedure":{"type":"frequency","modes":3},"boundary_conditions":["fix"],"loads":[]}),("solve.frequency",{"step":"Step"}),*[("solve.psd",{"step":"Step","direction":d,"damping":.02,"psd":[[20,"0.04 G²/Hz"],[8000,"0.04 G²/Hz"]]}) for d in ([0,1,0],[0,0,1])]))
    for q,d in zip(r[-2:],('in its plane','across')): print('  strip shaken %s, three modes: %.3g MPa%s'%(d,q['max_von_mises_1sigma']['value'],said(q)))
def octree():
    here=os.path.dirname(os.path.abspath(__file__)); p=os.environ.get('TWO_PARTS',here+'/../job-post/post.step')
    r=run([("geometry.open",{"path":p}),("mesh.hex.octree",{"size":15}),("mesh.check.duplicates",{})]); print('  three touching parts:',str({k:v for k,v in r[-2].items() if k in ('elements','warnings')})[:300],'| open faces:',str(r[-1])[:200])
def stiffener():
    "a strip 20 wide and 5 thick with a rib 5 x 20 under it, 400 long, held at one end: rib drawn as a beam in the strip's middle surface"
    L,n=400.,40; r=run(base(*FLAT('plate',(0,0,0),L,20,n,2),*[("mesh.element.add",{"label":1001+i,"kind":"beam2","nodes":[(n+1)+1+i,(n+1)+2+i]}) for i in range(n)],("model.set.create",{"name":"rib","elements":list(range(1001,1001+n))}),steel(),shell('plate',5.),beamsec('rib','rib',20.,5.),nset('root',[1+(n+1)*j for j in range(3)]),nset('tip',[2*(n+1)]),fix('fix','root'),force('F','tip',[0,0,-10]),*solve(['fix'],['F'])))[-1]
    A1,A2=100.,100.; z=12.5/2; I=20*5**3/12+5*20**3/12+2*100*z*z; print('  stiffened strip, rib without its offset: bends %.1f times too far%s'%(r['max_displacement']['value']/(10*L**3/3/210000/I),said(r)))
def rolled():
    r=run(base(*[("mesh.node.add",{"label":1+i,"xyz":[100*i,0,0]}) for i in range(3)],*[("mesh.element.add",{"label":1+i,"kind":"beam2","nodes":[1+i,2+i]}) for i in range(2)],("model.set.create",{"name":"arm","elements":[1,2]}),steel(),("model.section.create",{"name":"arm","set":"arm","material":"Steel","kind":{"type":"beam","profile":{"type":"i","height":200.,"width":100.,"web":5.6,"flange":8.5},"orientation":[0,0,1]}}),
        nset('root',[1]),nset('tip',[3]),fix('fix','root'),force('F','tip',[1000,0,0]),*solve(['fix'],['F'])))[-1]; A=1000*200/210000/r['max_displacement']['value']; print('  IPE 200 as an I profile: area %.0f of 2848 mm2%s'%(A,said(r)))
ALL=[rolled,shrink,tie,twist,curved,decks,strain,direction,octree,stiffener]
if __name__=='__main__':
    for f in ALL:
        if sys.argv[1:] and f.__name__ not in sys.argv[1:]: continue
        print(f.__name__)
        try: f()
        except (SystemExit,KeyError,IndexError,TypeError,AssertionError) as e: print('  FAILED',type(e).__name__,' '.join(str(e).split())[:400])
