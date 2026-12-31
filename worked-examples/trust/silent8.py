"""Cases 62 and 63 of silent.md: a CAD file changed and opened again. A plate 100 x 40 x 10 mm, held at x = 0, pushed down with 200 N at the
other end. The parts in changed/ were made with FieldCraft. FC=path/to/fieldcraft-cli python3 silent8.py"""
import os, sys; sys.path.insert(0,'..'); from fc import run
D=os.path.join(os.path.dirname(os.path.abspath(__file__)),'changed','')
G=lambda n,*g:("model.set.create",{"name":n,"geometry":[{"body":"Plate",**x} for x in g]})
OPEN=lambda f:("geometry.open",{"path":D+f+'.step'}); MESH=("mesh.tet.generate",{"size":5,"order":"quadratic"}); SOLVE=("solve.static",{"step":"S"})
SET=lambda held,end:[G('all',{}),G('held',{"face":held}),G('end',{"face":end}),
  ("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":210e3,"poisson":.3}}),("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"solid"}}),
  ("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"held"}}),("model.load.create",{"name":"F","type":"force","target":{"set":"end"},"vector":[0,0,-200]}),
  ("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["F"]})]
U=("model.units",{"system":"mm-t-s-N-MPa"}); READ=("results.reactions",{"step":"S","sets":["held"],"about":[0,20,5]}); CHECK=("model.check",{})
def show(name,commands):
    r=run([U,*commands,SOLVE,CHECK,READ]); s,c,f=r[-3:]
    d=c.get('diagnostics',[]); m=f['sets'][0]['moment'][1]
    print('  %-58s end sinks %.3f mm, largest stress %5.1f MPa, moment about x = 0: %7.0f N mm\n      solve says: %s\n      check says: %s'%(name,s['max_displacement']['value'],s['max_von_mises']['value'],m,s['warnings'],[x['subject']+': '+x['message'] for x in d]))
print('62: the plate becomes 120 long')
show('as first drawn',[OPEN('plate'),MESH,*SET('F1:face:2','F1:face:4')])
show('changed file opened, not meshed again',[OPEN('plate'),MESH,*SET('F1:face:2','F1:face:4'),OPEN('plate_longer')])
show('and meshed again: right',[OPEN('plate'),MESH,*SET('F1:face:2','F1:face:4'),OPEN('plate_longer'),MESH])
print('63: a notch of 10 x 10 is cut into the held end')
show('changed file opened and meshed again',[OPEN('plate'),MESH,*SET('F1:face:2','F1:face:4'),OPEN('plate_notch'),MESH])
RIGHT=[("model.set.edit",{"name":"held","geometry":[{"body":"Plate","face":"F1:face:4"},{"body":"Plate","face":"F1:face:5"}]}),("model.set.edit",{"name":"end","geometry":[{"body":"Plate","face":"F1:face:2"}]})]
show('and with the faces picked again: right',[OPEN('plate'),MESH,*SET('F1:face:2','F1:face:4'),OPEN('plate_notch'),MESH,*RIGHT])
