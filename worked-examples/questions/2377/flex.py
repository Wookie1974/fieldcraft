import sys; sys.path[:0]=[__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/../..']; from fc import run
def bar(w,h,nu=.25,nw=12,nh=8):
    L=5*max(w,h); nl=20; c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"B","kind":"hex20","corners":[[0,-w/2,-h/2],[L,-w/2,-h/2],[L,w/2,-h/2],[0,w/2,-h/2],[0,-w/2,h/2],[L,-w/2,h/2],[L,w/2,h/2],[0,w/2,h/2]],"divisions":[nl,nw,nh],"faces":{"6":"root","4":"tip"}}),
      *[("model.set.create",{"name":n,"geometry":[{"body":"B",**({"face":n} if n!='all' else {})}]}) for n in ('all','root','tip')],("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":210000,"poisson":nu}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"}}),
      ("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}),("model.load.create",{"name":"F","type":"traction","set":"tip","vector":[0,0,1.]}),("model.step.create",{"name":"L","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["F"]}),("solve.static",{"step":"L"}),
      ("results.path",{"step":"L","field":"stress_xz","points":[[L/2,-w/2*.9999,0],[L/2,0,0]],"samples":3})]
    v=run(c)[-1]['values']; return [x/1.5 for x in v]     # over 3/2 V/A, V/A = 1
if __name__=='__main__':
    for w,h,b in ((1,2,(1.033,.983)),(1,1,(1.126,.940)),(2,1,(1.396,.856)),(4,1,(1.988,.805))):
        v=bar(w*10.,h*10.); print('width/height %g: over 1.5 V/A: at the edge %.3f, in the middle %.3f; Timoshenko and Goodier, from memory, %s'%(w/h,v[0],v[2],b),'nu 0.3: edge %.3f'%bar(w*10.,h*10.,.3)[0],flush=True)
