"""The cylinder: bore 100, outside 140, flat bottom 25 thick, a fillet inside between bottom and wall. Axisymmetric, x is the radius, y the axis. mm, N, MPa."""
import sys,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/..'); from fc import run
import math
A,B,T,R,L=50.,70.,25.,8.,300.      # bore, outside, bottom, fillet, length from the outside of the bottom to the flange
P=35.                              # working pressure, 350 bar
E,NU=210e3,.3; FY,FU=355.,510.     # S355, EN 10025-2, the values for up to 16 mm; 335 from 16 to 40 mm
FY=345.                            # over 16 up to 40 mm thick
C0=T+R                             # height of the fillet's centre
def mesh(n=8,kind='quad8',r=R,t=T):
    """n elements along half of the fillet"""
    c=(A-r,t+r); q=r*math.sqrt(.5); M=(c[0]+q,c[1]-q); S=(A-r,t); Q=(A,t+r)
    th=max(4,round(1.0*n)); h=r*math.pi/4/n
    bias=8.                        # the elements grow away from the fillet
    nb=lambda l,h,g: max(2,round(math.log(1+l/h*(g-1))/math.log(g)))
    def blk(cs,div,bi,edges,**k): return ("mesh.block",{"body":"Cyl","kind":kind,"corners":[[x,y,0] for x,y in cs],"divisions":div,"bias":bi,"edges":edges})
    arc=lambda i,j,name: {"corners":[i,j],"arc":{"center":[c[0],c[1],0]},"name":name}
    na=max(4,round(1.6*n)); nw=max(8,round(3*n))
    return [blk([(0,0),(A-r,0),S,(0,t)],[na,th*2],[1/6,1/bias],[{"corners":[4,1],"name":"axis"},{"corners":[3,4],"name":"in_bottom"},{"corners":[1,2],"name":"out_bottom"}]),
            blk([(A-r,0),(B,0),M,S],[n,th*2],[1,1/bias],[arc(3,4,"fillet1"),{"corners":[1,2],"name":"out_bottom2"}]),
            blk([(B,0),(B,t+r),Q,M],[n,th*2],[1,1/bias],[arc(3,4,"fillet2")]),
            blk([Q,(B,t+r),(B,L),(A,L)],[th*2,nw],[bias,10],[{"corners":[4,1],"name":"in_wall"},{"corners":[3,4],"name":"flange"}])]
e=lambda *l: [{"body":"Cyl","edge":x} for x in l]
def base(m,plastic=None,form=None):
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),*m]
    for n,g in (("all",[{"body":"Cyl"}]),("axis",e("axis")),("flange",e("flange")),("inside",e("in_bottom","fillet1","fillet2","in_wall")),("fillet",e("fillet1","fillet2")),("in_wall",e("in_wall")),("bottom",e("in_bottom"))): c.append(("model.set.create",{"name":n,"geometry":g}))
    mat={"name":"S355","elastic":{"type":"isotropic","young":E,"poisson":NU}}
    if plastic: mat["plastic"]={"type":"table","points":[{"stress":s,"strain":x} for x,s in plastic]}
    return c+[("model.material.create",mat),("model.section.create",{"name":"s","set":"all","material":"S355","kind":{"type":"axisymmetric"},**({"formulation":form} if form else {})}),
       ("model.boundary_condition.create",{"name":"axis","type":"displacement","target":{"set":"axis"},"values":[0,None,None,None,None,None]}),
       ("model.boundary_condition.create",{"name":"flange","type":"displacement","target":{"set":"flange"},"values":[None,0,None,None,None,None]})]
