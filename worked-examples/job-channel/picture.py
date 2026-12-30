"""The picture of the report: von Mises on the 3 mm quad shells, deflection drawn 40 times too large"""
from job import *
c=base(3,'quad4'); n=nodes(c)
c+=[('model.set.create',{'name':'tip','nodes':[k for k,p in n.items() if abs(p[0]-400)<1e-6]}),
    ('model.boundary_condition.create',{'name':'Fix','type':'fixed','target':{'set':'plate'}}),
    ('model.load.create',{'name':'F','type':'force','target':{'set':'tip'},'vector':[0,0,-hand.F]}),
    ('model.step.create',{'name':'Load','procedure':{'type':'static'},'boundary_conditions':['Fix'],'loads':['F']}),('solve.static',{'step':'Load'}),
    ('results.contour',{'step':'Load','field':'von_mises','bands':10,'range':{'min':0,'max':70}}),('results.deformed',{'step':'Load','show':True,'scale':40}),
    ('view.image.save',{'path':S+'/channel.png','size':[1400,800],'camera':{'yaw':-30,'pitch':30,'target':{'center_of':'bbox'},'fit':True}})]
r,e=run(c); print(e or r[-1])
