"""curve.svg: how fast the machine's centre shakes over the speed range"""
from job import *
from chart import chart
if __name__=='__main__':
    P=[]
    for T,col in ((20,'#c0392b'),(35,'#1f6fb2')):
        q=curve(*model(T=float(T)),15,50,141); P.append(('%d mm plate'%T,col,[(f,v) for f,x,z,v in q],'line'))
    P.append(('limit 4.5 mm/s','#8a95a1',[(15,4.5),(50,4.5)],'dash'))
    chart('curve.svg','Shaking of the fan, mm/s r.m.s.','Speed, turns per second','mm/s r.m.s.',(15,50),(0,30),P,(15,20,25,30,35,40,45,50),(0,5,10,15,20,25,30))
