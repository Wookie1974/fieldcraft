"""A fibre gasket is soft while it is pressed and about six times stiffer when it is let go. Linear steps can be added: the tightening with the soft value (job.py), then what the pressure changes, with the stiff one and the bolt ends held still."""
import os,sys; from job import *
def change(size=8.,E2=3000.,p=4.):
    c=model(size,size/2,E2,'tie'); c+=[("model.boundary_condition.create",{"name":"u","type":"displacement","target":{"set":"ends"},"values":[None,None,0,None,None,None]})]+pressure(p)
    c+=[("model.step.create",{"name":"D","procedure":{"type":"static"},"boundary_conditions":['x0','y0','g0','u'],"loads":LOADS}),("solve.static",{"step":"D"}),("results.reactions",{"step":"D","sets":["ends","g0"]})]
    L=lambda f,r0,z0,r1,z1,a,m: ("results.path",{"step":"D","field":f,"points":[[r0*math.cos(math.radians(a)),r0*math.sin(math.radians(a)),z0],[r1*math.cos(math.radians(a)),r1*math.sin(math.radians(a)),z1]],"samples":m})
    z=TG/2+T; q=run(c+[L("stress_zz",GI+.3,TG/4,GO-.3,TG/4,a,21) for a in (22.5,45.)]+[L("stress_zz",r,z+.5,r,z+30,45.,60) for r in (RP-.02,RI+.02)])
    f=[x['force'][2] for x in q[-5]['sets']]; g=[[-v for v in x['values']] for x in q[-4:-2]]; w=[x['values'] for x in q[-2:]]; k=lambda d: min(range(60),key=lambda k:abs(.5+k*29.5/59-d))
    t,h=hand.solve(30e3,p,E2)
    print('gasket %g when let go, %g MPa inside: bolt %+.2f kN (by hand %+.2f), gasket %+.1f kN'%(E2,p,-f[0]/2e3,(h['bolt']-t['bolt'])/1e3,f[1]*4/1e3))
    print('   gasket pressure changes, inner / middle / outer: at a bolt %.1f %.1f %.1f, between %.1f %.1f %.1f, by hand %.1f %.1f %.1f'%(g[0][0],g[0][10],g[0][-1],g[1][0],g[1][10],g[1][-1],*[h[x]-t[x] for x in ('gasket_in','gasket_mean','gasket_out')]))
    print('   bending in the pipe changes, 2, 4, 8 mm above: %s, by hand %s'%([round((w[0][k(d)]-w[1][k(d)])/2) for d in (2,4,8)],[round(h['bend'](d)-t['bend'](d)) for d in (2,4,8)]))
if __name__=='__main__':
    for e in (500.,3000.): change(E2=e)
