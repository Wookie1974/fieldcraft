"""The tuned absorber, the stress at the wall, and what goes wrong without a word."""
from job import *
def dynamic(f,T=h.T,**k):
    """complex movement of the machine for the unbalance at f: (x, z, turn)"""
    c,bc=model(T=T,**k); q=run(c+sweep('S',f,f,1,bc)+at('S',[0]))[-1]['nodes'][0]; w=2*math.pi*f; s=h.U*w*w
    return [s*complex(q['displacement'][i],q['displacement_imag'][i]) for i in (0,2,4)],w,s
def stress(f,T=h.T,n=(24,16,4),at_x=(0,20,40,60)):
    """swing of the bending stress on top of the plate: two static steps, in phase and a quarter turn later, each with the machine's force of inertia"""
    (x,z,t),w,s=dynamic(f,T); Fx,Fz,My=s+h.MM*w*w*x,-1j*s+h.MM*w*w*z,h.JM*w*w*t; out=[]
    for part in ('real','imag'):
        c,bc=model(T=T,n=n); v=lambda q:getattr(complex(q),part)
        c=[a for a in c if a[0]!="model.load.create"]+[("model.load.create",{"name":"f","type":"force","target":{"reference_point":"machine"},"vector":[v(Fx),0,v(Fz)]}),("model.load.create",{"name":"m","type":"moment","target":{"reference_point":"machine"},"vector":[0,v(My),0]}),
           ("model.step.create",{"name":"Still","procedure":{"type":"static"},"boundary_conditions":bc,"loads":["f","m"]}),("solve.static",{"step":"Still"}),("solve.probe",{"step":"Still","at":[[a,h.B/2,T] for a in at_x]})]
        out.append([q['stress'][0] for q in run(c)[-1]['nodes']])
    return [math.hypot(a,b) for a,b in zip(*out)]
if __name__=='__main__':
    c,bc=model(); r=run(c+[("model.step.create",{"name":"Modes","procedure":{"type":"frequency","modes":1},"boundary_conditions":bc,"loads":[]}),("solve.frequency",{"step":"Modes"}),("solve.probe",{"step":"Modes","mode":1,"nodes":[MACHINE]})])
    f1=[x for x in r if 'modes' in x][-1]['modes'][0]['frequency']; p=r[-1]['nodes'][0]['shape']; meff=1/p[2]**2; print('first %.3f Hz; the machine swings with %.1f kg up and down (shape %s)'%(f1,meff*1e3,p))
    mu=.1; m=mu*meff; w1=2*math.pi*f1; wa=w1/(1+mu); z=math.sqrt(3*mu/8/(1+mu)**3); a=(m,m*wa*wa,2*z*m*wa); print('Den Hartog: block %.2f kg, %.2f Hz, spring %.2f N/mm, damper %.4f N s/mm, damping %.3f; peak %.2f times the still movement'%(m*1e3,wa/2/math.pi,a[1],a[2],z,math.sqrt((2+mu)/mu)))
    k1=meff*w1*w1
    for eta in (0.,h.ETA):
        c,bc=model(absorber=a); pts=81; c+=sweep('S',20,40,pts,bc,eta=eta)
        c=[(k,{**p,"loads":["fz"]} if k=="model.step.create" else p) for k,p in c]; c=[(k,{**p,"procedure":{**p["procedure"],"phases":[]}} if k=="model.step.create" else p) for k,p in c]
        q=run(c+at('S',range(pts)))[-pts:]; A=[(x['frequency'],x['nodes'][0]['amplitude'][2]*k1) for x in q]; top=sorted([A[i] for i in range(1,pts-1) if A[i][1]>A[i-1][1] and A[i][1]>A[i+1][1]],key=lambda t:-t[1]); print('   damping of the steel %.2f: peaks (Hz, times k1/F)'%eta,[('%.2f'%f,'%.2f'%v) for f,v in top])
    c,bc=model(absorber=a); q=curve(c,bc,20,50,61); m=max(q,key=lambda t:t[3]); near=max((t for t in q if t[0]<40),key=lambda t:t[3]); print('   with the unbalance: worst below 40 Hz %.2f mm/s at %.1f Hz, at 50 Hz %.2f mm/s'%(near[3],near[0],q[-1][3]))
    for T,f in ((20.,f1),(35.,50.)): g=h.response(f if T>20 else h.peaks(25,35)[0][0],T=T); ff=f if T>20 else h.peaks(25,35)[0][0]; M=g['M0']*h.U*(2*math.pi*ff)**2; print('   %g mm at %.1f Hz: stress swing at 0, 20, 40, 60 mm from the wall'%(T,f),['%.2f'%s for s in stress(f,T)],'by hand at the wall %.2f MPa'%(M/(h.B*T*T/6)))
    print('   the peak missed: largest speed found with 4, 7, 13, 31, 301 points from 20 to 50 Hz:',['%.0f'%max(t[3] for t in curve(*model(),20,50,n)) for n in (4,7,13,31,301)])
