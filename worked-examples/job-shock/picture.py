from sdof import *
from chart import chart
F=[i/40+.0013 for i in range(2,121)]; line=lambda z:[(x,factor(x/.011,.011,z,3000)) for x in F]
chart(HERE+'/factor.svg','How much more than the still load a half-sine shock does to one mass on a spring','natural frequency times length of the shock (1 at 91 Hz for 11 ms)','times the still load',(0,3),(0,2.4),[('no damping','#17507f',line(0.),'line'),('2 % of critical','#4a90c8',line(.02),'line'),('10 % of critical','#9ec5e8',line(.1),'line'),('stress in our shelf, 5 and 8 mm','#c0392b',[(.72,1.687),(1.396,1.522)],'dots'),('force at its clamp','#c07a1f',[(.72,1.245),(1.396,1.286)],'dots')],[0,.5,1,1.5,2,2.5,3],[0,.5,1,1.5,2])
print('largest %.3f at %.3f'%max((b,a) for a,b in line(0.)))
