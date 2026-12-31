from edge import *
from paper import model,HOLES,d as dp
from chart import chart
D_,L_,dl=110.,60.,.05; p0=lame(60.,D_,dl,210000.)[0]
def curve(h,rel=0.): P=press(60.,D_,L_,(60,60),dl,h,rel)[1]; return [(y,p) for y,p,*_ in P if y<=30]
chart(HERE+'/pressure.svg','Pressure of the fit, from the end of the hub to its middle','distance from the end of the hub, mm','pressure, MPa',(0,30),(0,220),
  [('elements 2 mm at the end','#9ec5e8',curve(2.),'line'),('0.5 mm','#4a90c8',curve(.5),'line'),('0.125 mm','#17507f',curve(.125),'line'),('0.125 mm, shaft 4 mm thinner outside','#2f8f5b',curve(.125,2.),'line'),('exact for a shaft as long as the hub','#c0392b',[(0,p0),(30,p0)],'dash')],range(0,31,5),range(0,221,40))
T={1:[(20,.8),(30,3.74),(40,3.91),(50,9.9),(60,10.82),(80,13.4),(100,17.69),(120,19.77),(27.5,1.27),(37.5,3.76),(57.5,11.75),(40,3.36),(60,9.83),(80,17.69),(100,20.21),(115,20.28)],2:[(40,0),(50,3.1),(60,2.87),(80,4.92),(100,8.16),(120,10.02),(60,4.58),(80,10.23),(100,11.69)],3:[(60,.01),(80,1.26),(100,2.15)]}
m,pick=model(.2,1.); NL=[l for y in HOLES for l in pick[y]]; r=run(m.c+[("solve.nonlinear",{"step":"Fit"}),("solve.nonlinear",{"step":"Pull"})]+[("solve.probe",{"step":"Pull","nodes":NL,"frame":k}) for k in range(13)]); zero=None; C={0:[],1:[],2:[]}
for f in r[-13:]:
    n={q['node']:q['displacement'][1] for q in f['nodes']}; s=[(n[pick[y][0]]-n[pick[y][1]])*1000 for y in HOLES]; zero=zero or s
    for k in C: C[k].append((f['load_factor']*120,s[k]-zero[k]))
col=('#17507f','#2f8f5b','#c07a1f'); chart(HERE+'/slip.svg','Slip in a measured shrink fit that is pulled apart, friction 0.2','pull, kN','slip, thousandths of a mm',(0,120),(0,30),
  [x for k in range(3) for x in (('%d mm deep, FieldCraft'%HOLES[k],col[k],C[k],'line'),('%d mm deep, measured'%HOLES[k],col[k],T[k+1],'dots'))],range(0,121,20),range(0,31,5),left=True)
