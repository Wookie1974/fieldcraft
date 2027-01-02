from zeros import *
U=Units()
def one(name,ld=None,bc=None,proc=None,ask=(),show=lambda x:None,mat=None,solve="solve.heat",B=None,LL=None,U=U,pre=()):
    m,c=base(U,'hex8'); mm=[p for a,p in c if a=='model.material.create'][0]
    if mat: mat(mm)
    c+=[("model.set.create",{"name":"n","nodes":list(range(1,len(m.xyz)+1))})]+list(pre)
    for l in ld or []: c.append(("model.load.create",l))
    for b in bc or []: c.append(("model.boundary_condition.create",b))
    c+=[("model.step.create",{"name":"S","procedure":proc or {"type":"heat_transfer"},"boundary_conditions":[b['name'] for b in bc or []],"loads":[l['name'] for l in ld or []]}),("model.check",{}),(solve,{"step":"S"})]+list(ask)
    x=w.run(c); print('##',name); print('   ',x[:300] if isinstance(x,str) else (show(x),W_(x)[:4]))
pr=("solve.probe",{"step":"S","set":"nx1"}); T=lambda x: round(mean(x[-1]),3)
src={"name":"s","type":"heat_source","set":"e","power":.1}
one('air without its temperature',[src,{"name":"f","type":"convection","set":"fy0","film":.1}],ask=[pr],show=T)
one('radiation without surroundings',[src,{"name":"f","type":"radiation","set":"fy0","emissivity":.9}],ask=[pr],show=T)
one('transient without start',[src],proc={"type":"heat_transfer","transient":{"end_time":1,"increment":.1}},ask=[pr],show=T)
h=lambda n,s:{"name":n,"type":"displacement","target":{"set":s},"values":[0,0,0,None,None,None]}
noref=lambda m:m['thermal'].pop('reference_temperature')
R=("results.reactions",{"step":"S","sets":["nx1"]}); F=lambda x:round(x[-1]['sets'][0]['force'][0])
one('no stress-free temperature',[{"name":"t","type":"temperature","target":{"set":"n"},"value":20}],[h('a','nx0'),h('b','nx1')],{"type":"static"},[R],F,noref,"solve.static")
one('half the nodes have a temperature',[{"name":"t","type":"temperature","target":{"set":"nx0"},"value":120}],[h('a','nx0'),h('b','nx1')],{"type":"static"},[R],F,None,"solve.static")
for U2 in ('mm-t-s-N-MPa','m-kg-s-N-Pa','mm-kg-ms-kN-GPa'):
  V=Units(U2)
  for s in ('3000 rpm','3000 1/min','50 Hz','314.159 rad/s','18000 deg/s',V(314.159,0,0,-1)):
    one('spin %s %s'%(U2,s),[{"name":"c","type":"centrifugal","angular_velocity":s,"point":[0,0,0],"axis":[0,0,1]}],[h('a','nx0')],{"type":"static"},[("results.reactions",{"step":"S","sets":["nx0"]})],lambda x:round(x[-1]['sets'][0]['force'][0]/V(1,1,1,-2),4),None,"solve.static",U=V)
print('want',-314.159**2*8e-9*4000*20)
open('/tmp/claude-1000/a.csv','w').write('t;a\n0;0\n500;1\n1000;0\n')
for tu in (None,'ms','s','min'):
    one('csv '+str(tu),[{**src,"amplitude":"a"}],proc={"type":"heat_transfer","transient":{"end_time":1,"increment":.01,"initial_temperature":20}},ask=[pr],show=T,pre=[("model.amplitude.import_csv",{"path":"/tmp/claude-1000/a.csv",**({"time_unit":tu} if tu else {})})])
print('want ms',20+.1*.5/(8e-9*5e8))
one('prescribed jump',[],[{"name":"b","type":"temperature","target":{"set":"n"},"value":100}],{"type":"heat_transfer","transient":{"end_time":1,"increment":.1,"initial_temperature":20}},[pr],T)
one('no unit prefix: 20 K text in °C model',[{"name":"f","type":"convection","set":"fy0","film":.1,"sink":"293.15 K"}],ask=[pr],show=T)
