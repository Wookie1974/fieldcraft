"""The client's lug by hand. S355, 20 mm thick; lengths in mm, forces in kN, stresses in MPa."""
import math
T,HALF,D,D0,FY,FU,E,NU=20.,62.,35.,40.,345.,470.,210e3,.3           # EN 10025-2: 345 and 470 for 16 to 40 mm
REST=10*9.81; SER=REST*1.3; ED=SER*1.5                               # 10 t on the lug; 1.3 for the crane's jerk and 1.5 on the load are ours
def hertz(F,d0,d=D,t=T): Es=E/(2*(1-NU**2)); R=d*d0/(2*(d0-d)); q=F*1e3/t; return math.sqrt(q*Es/(math.pi*R)),math.sqrt(4*q*R/(math.pi*Es))      # largest pressure and half the width of the contact, exact for long round bars
code=lambda F,d0,d=D,t=T:.591*math.sqrt(E*F*1e3*(d0-d)/(d*d*t))      # EN 1993-1-8, 3.13.2
if __name__=='__main__':
    print('load at rest %.0f, in service %.0f, for strength %.0f kN'%(REST,SER,ED))
    print('beside the hole: %.0f of %.0f kN (%.2f)'%(ED,2*(HALF-D0/2)*T*FY/1e3,ED/(2*(HALF-D0/2)*T*FY/1e3)))
    print('bearing: %.0f of %.0f kN (%.2f); in service %.0f of %.0f (%.2f)'%(ED,1.5*T*D*FY/1e3,ED/(1.5*T*D*FY/1e3),SER,.6*T*D*FY/1e3,SER/(.6*T*D*FY/1e3)))
    a,c=ED*1e3/(2*T*FY)+2*D0/3,ED*1e3/(2*T*FY)+D0/3; print('plate left at the end %.0f, needed %.1f; at the side %.0f, needed %.1f mm'%(HALF-D0/2,a,HALF-D0/2,c))
    for d0 in (40.,37.,36.): p,b=hertz(SER,d0); print('hole %.0f: contact pressure in service, code %.0f, Hertz %.0f over %.1f mm; limit 2.5 fy = %.0f (%.2f)'%(d0,code(SER,d0),p,2*b,2.5*FY,code(SER,d0)/2.5/FY))
    net=2*(HALF-D0/2)*T; print('mean stress beside the hole in service %.0f, for strength %.0f MPa'%(SER*1e3/net,ED*1e3/net))
