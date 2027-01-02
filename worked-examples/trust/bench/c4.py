"""LE4, LE8, LE9: shells of revolution; 21, 21H, 21T: thick plate in vibration; R0031/1, R0031/3: laminates as stacks of solids"""
from b import *
# ---------- meridians: x is the radius, y the axis ----------
def meridian(parts,t,press,bcs,ask,kind='beam2',E=210e9,save=None):
    """parts: lists of points, joined where they meet; press: {part: pressure along the normal}; bcs: [(name,point,values)]; ask: [(id,point)]"""
    c=[units()];key={};N=[];el=[];of={}
    def nd(p):
        k=(round(p[0],9),round(p[1],9))
        if k not in key: key[k]=len(key)+1; c.append(("mesh.node.add",{"label":key[k],"xyz":[p[0],p[1],0]}))
        return key[k]
    for i,P in enumerate(parts):
        for a,b in zip(P,P[1:]): el.append((nd(a),nd(b))); of.setdefault(i,[]).append(len(el)); c.append(("mesh.element.add",{"label":len(el),"kind":"beam2","nodes":list(el[-1])}))
    c+=[("model.set.create",{"name":"all","elements":list(range(1,len(el)+1))}),mat(E,.3,7800.),sec({"type":"axisymmetric_shell","thickness":t})]
    for n,p,v in bcs: c+=[("model.set.create",{"name":n,"nodes":[nd(p)]}),("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v})]
    for i,p in press.items(): c+=[("model.set.create",{"name":"w%d"%i,"edges":[{"element":e,"edge":1} for e in of[i]]}),("model.load.create",{"name":"p%d"%i,"type":"pressure","set":"w%d"%i,"magnitude":p})]
    c+=[step({"type":"static"},[b[0] for b in bcs],["p%d"%i for i in press]),("solve.static",{"step":"S"})]
    return c,nd,el,of
def arc(c,r,a,b,n): return [[c[0]+r*math.cos(a+(b-a)*i/n),c[1]+r*math.sin(a+(b-a)*i/n)] for i in range(n+1)]
def line(a,b,n): return [[x+(y-x)*i/n for x,y in zip(a,b)] for i in range(n+1)]
def say(r): return r[-1]
def LE4(n,ask=True):
    "hyperboloid r^2 = 1 + y^2, y 0..1, t 0.01; y = 0 is a plane of symmetry, the upper rim free; inside pressure 1 MPa"
    P=[[math.sqrt(1+y*y),y] for y in (i/n for i in range(n+1))]; c,nd,el,of=meridian([P],.01,{0:-1e6},[("K",P[0],[None,0,None,None,None,0])],None); return c+[("solve.probe",{"step":"S","nodes":[nd(P[0])],"elements":[1]})]
S8,C8=.6,.8
def LE8(n,ask=True):
    "cylinder 0.25, torus 0.0625 to 36.87 degrees past the top, dish 0.25; t 0.01"
    R,q=.25,.0625; th=math.asin(S8); D=[.1875-q*S8,.5+q*C8]; A=line([.25,0],[.25,.5],2*n); B=arc([.1875,.5],q,0,pi/2+th,max(2,round(n*.6))); E=arc([0,.75],R,-pi/2+th,-pi/2,max(2,round(n*.65))); E[-1][0]=0.; E[0]=B[-1]
    c,nd,el,of=meridian([A,B,E],.01,{0:-1e6,1:-1e6,2:-1e6},[("A",A[0],[None,0,None,None,None,0]),("E",E[-1],[0,None,None,None,None,0])],None); return c+[("solve.probe",{"step":"S","nodes":[nd(B[-1])],"elements":[of[1][-1],of[2][0]]})]
def grade(f,L,h0,h1,end=True):
    "points f(s) with the spacing growing from h0 at the junction to h1"
    return [f(x) for x in (fc.graded(0,L,h0,h1) if not end else [L-y for y in fc.graded(0,L,h0,h1)][::-1])]
def LE9g(h0,h1=.02):
    "the same, fine at the junction"
    r=1/math.sqrt(2); q=-pi/4; lo=grade(lambda s:[r,s],1,h0,h1); cap=grade(lambda s:[math.cos(-pi/2+s),1+r+math.sin(-pi/2+s)],pi/4,h0,h1); cap[0]=[0.,r]; up=grade(lambda s:[r,1+s],1,h0,h1,False)
    c,nd,el,of=meridian([lo,cap,up],.01,{1:-1e6,2:-1e6},[("A",lo[0],[0,0,None,None,None,0]),("B",cap[0],[0,None,None,None,None,0])],None); return c+[("solve.probe",{"step":"S","nodes":[nd(up[0])],"elements":[of[2][0],of[0][-1]]})]
def LE9(n,ask=True):
    "cylinder 1/sqrt(2), 2 high, with a dish of radius 1 in its middle; pressure on the dish and the upper half; foot held; t 0.01"
    r=1/math.sqrt(2); lo=line([r,0],[r,1],n); cap=arc([0,1+r],1,-pi/2,-pi/4,max(2,round(n*.8))); cap[0][0]=0.; up=line([r,1],[r,2],n)
    c,nd,el,of=meridian([lo,cap,up],.01,{1:-1e6,2:-1e6},[("A",lo[0],[0,0,None,None,None,0]),("B",cap[0],[0,None,None,None,None,0])],None); return c+[("solve.probe",{"step":"S","nodes":[nd(up[0])],"elements":[of[2][0],of[0][-1]]})]
def val(w,r):
    e=r[-1]['elements']; o=e[0]
    if w=='LE4': return [o['middle'][0][1]/1e6,o['middle'][0][2]/1e6]
    if w=='LE8': return [e[0]['top'][-1][2]/1e6,e[1]['top'][0][2]/1e6,r[-1]['nodes'][0]['stress'][2]/1e6]
    return [o['top'][0][1]/1e6,e[0]['forces'][0][3],r[-1]['nodes'][0]['stress'][1]/1e6]
if __name__=='__main__':
    for h in (.002,.001,.0005,.0002,.0001): r=run(LE9g(h)); print('LE9 graded',h,len(r[-1]),[round(x,2) for x in val('LE9',r)],round(r[-1]['elements'][1]['top'][-1][1]/1e6,2),flush=True)
    for f,t in ((LE4,'-50, 50'),(LE8,'94.55 hoop'),(LE9,'-319.9')):
        for n in (25,50,100,200,400,800): print(f.__name__,t,n,[round(x,2) for x in val(f.__name__,run(f(n)))],flush=True)
