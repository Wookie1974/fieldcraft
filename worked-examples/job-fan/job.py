"""The console in FieldCraft: plate in hex20, machine as a point mass on a reference point that the plate's end follows."""
import sys,os,math; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/..'); sys.dont_write_bytecode=True
from fc import run
import hand as h
def model(T=h.T,nu=h.NU,n=(12,8,2),kind='hex20',absorber=None,twist=-math.pi/2):
    L,B=h.L,h.B; C=[[x,y,z] for z in (0,T) for x,y in ((0,0),(L,0),(L,B),(0,B))]
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"Plate","kind":kind,"corners":C,"divisions":list(n),"faces":{"6":"wall","4":"end"}}),
       ("model.set.create",{"name":"all","geometry":[{"body":"Plate"}]}),*[("model.set.create",{"name":f,"geometry":[{"body":"Plate","face":f}]}) for f in ("wall","end")],
       ("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":h.E,"poisson":nu},"density":h.RHO}),
       ("model.section.create",{"name":"plate","set":"all","material":"Steel","kind":{"type":"solid"}}),
       ("model.reference_point.create",{"name":"machine","label":99999,"xyz":[L+h.XC,B/2,T/2+h.ZC]}),("model.coupling.create",{"name":"feet","reference_point":"machine","set":"end","kind":"kinematic"}),
       ("model.mass.create",{"name":"machine","target":{"reference_point":"machine"},"mass":h.MM,"inertia":[h.JM]*3+[0,0,0]}),
       ("model.boundary_condition.create",{"name":"wall","type":"fixed","target":{"set":"wall"}}),
       ("model.load.create",{"name":"fx","type":"force","target":{"reference_point":"machine"},"vector":[1,0,0]}),("model.load.create",{"name":"fz","type":"force","target":{"reference_point":"machine"},"vector":[0,0,1]})]
    bc=['wall']
    if absorber:
        m,k,d=absorber; c+=[("model.reference_point.create",{"name":"block","xyz":[L+h.XC,B/2,T/2+h.ZC+100]}),("model.mass.create",{"name":"block","target":{"reference_point":"block"},"mass":m}),
          ("model.boundary_condition.create",{"name":"guide","type":"displacement","target":{"reference_point":"block"},"values":[0,0,None,0,0,0]})]; bc.append('guide')
        for name,kind_ in (("spring",{"type":"spring","stiffness":k}),("damper",{"type":"dashpot","coefficient":d})): c.append(("model.spring.create",{"name":name,**kind_,"first":{"reference_point":"block"},"second":{"reference_point":"machine"},"direction":{"dof":3}}))
    return c,bc
def sweep(name,lo,hi,points,bc,twist=-math.pi/2,eta=h.ETA):
    return [("model.step.create",{"name":name,"procedure":{"type":"harmonic","start_hz":lo,"stop_hz":hi,"points":points,"damping":{"structural":eta},"phases":[{"load":"fz","phase":twist}]},"boundary_conditions":bc,"loads":["fx","fz"]}),("solve.harmonic",{"step":name})]
MACHINE=99999
def at(name,frames): return [("solve.probe",{"step":name,"frame":k,"nodes":[MACHINE]}) for k in frames]
def curve(c,bc,lo,hi,points,**k):
    """[(Hz, movement of the machine's centre along x and z for an unbalance U, mm)] and the largest speed of vibration, mm/s r.m.s."""
    r=run(c+sweep('S',lo,hi,points,bc,**k)+at('S',range(points)))[-points:]; out=[]
    for q in r:
        f=q['frequency']; w=2*math.pi*f; a=[x*h.U*w*w for x in q['nodes'][0]['amplitude'][:3]]; out.append((f,a[0],a[2],w*max(a[0],a[2])/math.sqrt(2)))
    return out
def first(c,bc,modes=1): return [m['frequency'] for m in [x for x in run(c+[("model.step.create",{"name":"Modes","procedure":{"type":"frequency","modes":modes},"boundary_conditions":bc,"loads":[]}),("solve.frequency",{"step":"Modes"})]) if 'modes' in x][-1]['modes']]
def hand_row(f,**k): r=h.response(f,**k); w=2*math.pi*f; s=h.U*w*w; return r['x']*s,r['z']*s
if __name__=='__main__':
    print('1. the check: no sideways contraction (Poisson 0), as the beam has it')
    c,bc=model(nu=0.); print('   first frequency %.3f Hz, by hand %.3f'%(first(c,bc)[0],h.peaks(25,35,nu=0.)[0][0]))
    for f,x,z,v in curve(c,bc,10,50,9): a=hand_row(f,nu=0.); print('   %4.0f Hz: x %.5f (%.5f)  z %.5f (%.5f) mm  ratio %.4f'%(f,x,a[0],z,a[1],z/a[1]))
    print('2. the real plate'); 
    for n,kind in (((6,4,1),'hex20'),((12,8,2),'hex20'),((24,16,2),'hex20'),((12,8,2),'hex8')): c,bc=model(n=n,kind=kind); print('   ',kind,n,'%.3f Hz'%first(c,bc)[0])
    c,bc=model(); f1=first(c,bc)[0]
    for s,name in ((-math.pi/2,'one way round'),(math.pi/2,'the other way')):
        q=curve(c,bc,f1,f1,1,twist=s)[0]; print('   at %.2f Hz, turning %s: x %.3f z %.3f mm, %.1f mm/s'%(f1,name,*q[1:]))
    print('   over the speed range:',[('%.1f'%f,'%.1f mm/s'%v) for f,x,z,v in curve(c,bc,20,50,13)])
    print('3. a thicker plate')
    for T in (25,30,35,40): c,bc=model(T=float(T)); q=curve(c,bc,20,50,31); m=max(q,key=lambda a:a[3]); print('   %d mm: first %.1f Hz (hand, Poisson 0: %.1f), worst %.2f mm/s at %.0f Hz, hand %.2f'%(T,first(c,bc)[0],h.peaks(20,140,T=float(T))[0][0],m[3],m[0],2*math.pi*m[0]*hand_row(m[0],T=float(T))[1]/math.sqrt(2)))
