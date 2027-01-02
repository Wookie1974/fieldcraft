"""Round clamped plate under pressure with large movements: bricks (axisymmetric quad8) and today's linear shells beside the exact curve of exact.py. R 100, t 1 or 2 mm. FC=... python3 plate.py"""
import sys,os,math; sys.path[:0]=[os.path.dirname(os.path.abspath(__file__))+'/../..',os.path.dirname(os.path.abspath(__file__))]; from fc import run; from exact import plate
E,NU=210000.,.3
def rings(Q,t=1.,R=100.,n=40):
    q=Q*E*t**4/R**4; c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"P","kind":"quad8","corners":[[0,0,0],[R,0,0],[R,t,0],[0,t,0]],"divisions":[n,1],"edges":[{"corners":[1,2],"name":"low"},{"corners":[2,3],"name":"rim"},{"corners":[4,1],"name":"axis"}]})]
    S=lambda n_,e:("model.set.create",{"name":n_,"geometry":[{"body":"P",e[0]:e[1]}]})
    c+=[S('all',('face','area')),S('low',('edge','low')),S('rim',('edge','rim')),S('axis',('edge','axis')),("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":NU}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"axisymmetric"}}),("model.boundary_condition.create",{"name":"rim","type":"fixed","target":{"set":"rim"}}),("model.boundary_condition.create",{"name":"axis","type":"symmetry","target":{"set":"axis"},"plane":"x"}),
        ("model.load.create",{"name":"p","type":"pressure","set":"low","magnitude":q}),("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.05,"max_increment":.2},"boundary_conditions":["rim","axis"],"loads":["p"]}),("solve.nonlinear",{"step":"S"}),("solve.probe",{"step":"S","at":[[0,t/2,0]]})]
    return run(c)[-1]['nodes'][0]['displacement'][1]/t
if __name__=='__main__':
    for Q in (1,2,5,10,20,50): print('Q %g: exact %.4f, bricks t/R 0.01 %.4f, 0.005 %.4f; linear %.4f of the thickness'%(Q,plate(Q)[0],rings(Q),rings(Q,.5),plate(Q)[1]),flush=True)
