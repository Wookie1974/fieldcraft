"""The picture stress-curve.svg: the stress over the speed, for plates of 20 and 35 mm, without sideways contraction as by hand. Needs a tool built from claude/harmonic-stress."""
import sys,json,os; sys.path[:0]=[".."]
from more import *
F=h.U*(2*math.pi*50)**2
def go(T,save=None):
    c,bc=model(T=T,nu=0.,n=(15,10,2)); c=[(k,{**p,'vector':[v*F for v in p['vector']]}) if k=='model.load.create' else (k,p) for k,p in c]+sweep('Spin',20,50,121,bc)
    c=[(k,{**p,'procedure':{**p['procedure'],'speed_squared':[{'load':l,'at_hz':50} for l in ('fx','fz')]}}) if k=='model.step.create' else (k,p) for k,p in c]
    q=run(c+[("model.step.create",{"name":"T","procedure":{"type":"static"},"boundary_conditions":bc,"loads":["fz"]}),("solve.static",{"step":"T"}),("solve.probe",{"step":"T","at":[[60,h.B/2,T]]})])[-1]['nodes'][0]['node']
    K=sorted(set(list(range(0,121,5))+list(range(36,47)))) if T<30 else range(0,121,10)
    r=run(c+[("results.harmonic.stress",{"step":"Spin","nodes":[q],"frame":k}) for k in K])[-len(K):]
    return [(x['sweep'][k]['frequency'],x['nodes'][0]['stress_amplitude'][0]) for k,x in zip(K,r)]
fs=[20+2*i for i in range(16)]+[29,29.5,30.08,30.5,31,33]
a=go(20.); b=go(35.)
H=lambda T:[(f,h.response(f,T=T,nu=0.,at=(60,))['top'][0]*h.U*(2*math.pi*f)**2) for f in fs]; hand=H(20.)
from chart import chart
print(max(v for _,v in a),max(v for _,v in hand),b[-1],[x for x in a if 29<x[0]<32],[x for x in hand if 29<x[0]<32])
chart('stress-curve.svg','Fan out of balance: stress in the plate, 60 mm from the wall','Speed, turns per second (Hz)','Stress to either side, MPa',(20,50),(0,30),[('20 mm plate, FieldCraft','#c0392b',a,'line'),('20 mm plate, by hand','#1c2733',hand,'dots'),('35 mm plate, FieldCraft','#2471a3',b,'line'),('35 mm plate, by hand','#7fb3d5',H(35.),'dots')],(20,25,30,35,40,45,50),(0,5,10,15,20,25,30))
