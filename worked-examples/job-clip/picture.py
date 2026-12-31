from snap import *
from hand import curve
from chart import chart
P,_,_=guide(); g=push(P,.6); q=snap(.6)[0]; q0=snap(0.)[0]
chart(HERE+'/push.svg','Pushing the hook in: force against travel','travel of the edge, mm','push, N',(0,4.4),(0,120),[('friction 0.6, FieldCraft','#17507f',[(v[0],max(v[1],0)) for v in q],'line'),('the same by hand, stiff hook','#4a90c8',[v[:2] for v in curve(.6)],'dash'),('no friction, FieldCraft','#2f8f5b',[(v[0],max(v[1],0)) for v in q0],'line'),('design guide, friction 0.6','#c0392b',[(0,g),(4.4,g)],'dash')],[0,1,2,3,4],range(0,121,20),left=True)
s=snap(.6,nl=False); print('small movements:',s if isinstance(s,str) else (max(v[1] for v in s[0]),s[0][-1],s[1]))
