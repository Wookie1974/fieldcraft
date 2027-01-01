"""The stress of the harmonic step itself, with the command `results.harmonic.stress` of our branch claude/harmonic-stress, beside the hand calculation and the two static steps of more.py."""
from more import *
if __name__=='__main__':
    print('no sideways contraction, unit forces: swing of the bending stress on top of the plate, by hand from the moment and the force along the plate')
    X=(25,100,200)
    f1=h.peaks(25,35,nu=0.)[0][0]; fs=(10.,20.,30.,f1,40.,50.)
    for f in fs:
        c,bc=model(nu=0.,n=(24,8,4)); c+=sweep('S',f,f,1,bc)
        # the node in the middle of the top face, by its place in the probe of a static step
        q=run(c+[("model.step.create",{"name":"T","procedure":{"type":"static"},"boundary_conditions":bc,"loads":["fz"]}),("solve.static",{"step":"T"}),("solve.probe",{"step":"T","at":[[x,h.B/2,h.T] for x in X]})])[-1]['nodes']; lab=[n['node'] for n in q]
        s=run(c+[("results.harmonic.stress",{"step":"S","nodes":lab,"frame":0})])[-1]; g=h.response(f,nu=0.,at=X)
        print('  %6.2f Hz'%f,' '.join('%d mm: %.5f (hand %.5f)'%(x,n['stress_amplitude'][0],m) for x,n,m in zip(X,sorted(s['nodes'],key=lambda n:lab.index(n['node'])),g['top'])))
    # what the client asked for, in one sweep: the unbalance that grows with the speed, and the stress it makes 60 mm from the wall
    F=h.U*(2*math.pi*50)**2
    for T in (20.,35.):
        c,bc=model(T=T,n=(15,10,2)); c=[(k,{**p,'vector':[v*F for v in p['vector']]}) if k=='model.load.create' else (k,p) for k,p in c]+sweep('S',20,50,121,bc)
        c=[(k,{**p,'procedure':{**p['procedure'],'speed_squared':[{'load':l,'at_hz':50} for l in ('fx','fz')]}}) if k=='model.step.create' else (k,p) for k,p in c]
        q=run(c+[("model.step.create",{"name":"T","procedure":{"type":"static"},"boundary_conditions":bc,"loads":["fz"]}),("solve.static",{"step":"T"}),("solve.probe",{"step":"T","at":[[60,h.B/2,T]]})])[-1]['nodes'][0]['node']
        r=run(c+[("results.harmonic.stress",{"step":"S","nodes":[q]})])[-1]; w=2*math.pi*r['peak']['frequency']; print('  %g mm plate: most at %.2f Hz, %.2f MPa; by hand without the sideways stiffness %.2f'%(T,r['peak']['frequency'],r['nodes'][0]['stress_amplitude'][0],max(h.response(f,T=T,at=(60,))['top'][0]*h.U*(2*math.pi*f)**2 for f in ([x[0] for x in h.peaks(25,35)] if T<30 else [50.]))))
