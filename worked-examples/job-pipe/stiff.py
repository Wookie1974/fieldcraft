"""A straight pipe, one end held, pushed at the other: how stiff quad4 shells make it, by the length of the elements. By hand: a beam with shear."""
from pipe import *
from hand import *
L=3000.; F=1000.
exact=F*L**3/3/E/(math.pi*RM**3*T)+F*L/(G*2*math.pi*RM*T*KS)
for na in (8,12):
    for n in (4,8,16,32,64):
        g=Net(); (a,b),_=g.tube(straight(0,0,0,L,(n+1)//2,'pipe') ,RM,na,'x')
        c=[UMM,*g.c,*elsets(g),iso('Steel',E,NU),shell('pipe',T),*rigid('A',(0,0,0),a),*rigid('B',(L,0,0),b),fix('fix',{"reference_point":"A"}),("model.load.create",{"name":"F","type":"force","target":{"reference_point":"B"},"vector":[0,F,0]}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["F"]}),("solve.static",{"step":"S"})]
        q=run(c)[-1]; u=[x for x in q['reference_points'] if x['name']=='B'][0]['displacement'][1]; w=2*math.pi*RM/(2*na)
        print('%d round, elements %.0f mm long and %.0f wide: %.3f of %.3f mm (%+.0f %%) | %s'%(2*na,L/n,w,u,exact,100*(u/exact-1),[x[:200] for x in q['warnings']]),flush=True)
