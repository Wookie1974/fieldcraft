"""The hand calculations of the report."""
from model import *
g=G; I=((B)**4-(B-2*T)**4)/12; A=B*B-(B-2*T)**2; steel=A*RHO*(2*LX+4*(2*YR-2*C)); W=(MASS+steel)*g
print('tube: area %.0f mm2, I %.3g mm4; frame %.1f kg; weight with machine %.0f N'%(A,I,steel*1e3,W))
P=MASS*g/4                                                                   # one pad; also one end of a loaded cross member
cr=P*200**2*(3*2*YR-4*200)/(6*E*I)                                           # cross member on two supports, loads 200 mm from the ends
def rail(L,a): return P*a*a*(3*L-4*a)/(6*E*I), P*a**3*(2*L-3*a)/(6*E*I*L)     # two equal loads: ends free to turn, ends held
free,_=rail(FEET[1]-FEET[0],XC[1]-FEET[0]); _,held=rail(FEET[1]-FEET[0]-B,XC[1]-FEET[0]-C)
for n,d in (('feet hold the rails',held),('feet let the rails turn',free)):
    u=cr+d; print('machine sinks %.2f mm (%s): up and down %.1f Hz'%(u,n,math.sqrt(g/u)/2/math.pi))
print('running speed %.1f turns a second; torque %.0f N m, at the stop %.0f N m'%(RPM/60,MT/1e3,MS/1e3))
h=ZM+C                                                                       # from the feet up to the machine
tip=(MS+0)/(2*YR); push=FS*h/600                                             # stop torque onto left and right; push onto the pads' rows 600 mm apart
print('stop, eight feet, only the four under the machine carry: %.0f N weight, %.0f N torque, %.0f N push a foot -> largest %.0f, smallest %.0f N'%(W/4,tip/2,push/2,W/4+tip/2+push/2,W/4-tip/2-push/2))
pad=MASS*g/4+MS/(4*PAD)+FS*(ZM-C)/(2*600); b=57/(2*C); cap=FY*T*T*(2*b+4*math.sqrt(1-b))/(1-b)
print('pad at the stop %.1f kN; the tube wall under it yields (yield lines) at %.0f kN'%(pad/1e3,cap/1e3))
a=FY/(math.sqrt(2)*360/(.8*1.25)); print('fillet weld as strong as the wall, pulled across: throat %.2f mm for a 4 mm wall'%(2*a*T/1))
