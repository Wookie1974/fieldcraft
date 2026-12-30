"""The hand calculation of the bracket. Lengths in mm, forces in N, stresses in MPa."""
import math
E,NU=210000.,.3; G=E/2/(1+NU); FY,FU=355.,490.           # S355, t <= 40 mm (EN 1993-1-1, Table 3.1, as corrected: fu 490)
L,H,B,TF,TW=1000.,300.,150.,15.,10.                       # arm, depth, flange width, flange and web thickness
FV,FH,DFV,CYCLES=60e3,6e3,30e3,2e6                        # hoist load, sideways load, repeated part of the hoist load, cycles
GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,1.25,1.35                  # partial factors; GMF: safe life, high consequence
HW=H-2*TF; A=2*B*TF+HW*TW; IY=TW*HW**3/12+2*(B*TF**3/12+B*TF*((H-TF)/2)**2); IZ=2*TF*B**3/12+HW*TW**3/12; WY,WZ=IY/(H/2),IZ/(B/2)
MASS=7.85e-9*A*L; g=9810.; q=MASS*g/L
def member():
    Myd=GQ*FV*L+GG*q*L*L/2; Mzd=GQ*FH*L; Vd=GQ*FV+GG*q*L
    s1,s2=Myd/WY,Myd/WY+Mzd/WZ; tau=Vd/(HW*TW)
    return dict(sigma_LC1=s1,sigma_LC2=s2,tau_web=tau,use_LC1=s1/(FY/GM0),use_LC2=s2/(FY/GM0),use_shear=tau/(FY/math.sqrt(3)/GM0))
def deflection():
    return dict(bending=FV*L**3/3/E/IY,shear=FV*L/(G*HW*TW),total=FV*L**3/3/E/IY+FV*L/(G*HW*TW),limit=L/500)
def weld(a=5.):
    # two fillets along each flange (outside b, inside b - tw) carry the flange force; two along the web carry the shear. LC2 at the flange corner
    Myd=GQ*FV*L+GG*q*L*L/2; Mzd=GQ*FH*L; Vd=GQ*FV+GG*q*L
    f=(Myd/IY*(H-TF)/2+Mzd/WZ)*TF                         # largest force per length of the flange
    s=t=f/(2*a)/math.sqrt(2); eq=math.sqrt(s*s+3*t*t); lim=FU/.9/GM2
    tw=Vd/(2*a*HW); return dict(force_per_mm=f,flange_eq=eq,limit=lim,use_flange=eq/lim,use_normal=s/(.9*FU/GM2),web_tau=tw,use_web=math.sqrt(3)*tw/lim)
def fatigue(a=5.):
    ds=DFV*L/WY; toe=80/GMF; root=36/GMF; dw=ds*(H-TF)/H*TF/(2*a)
    def life(d,c):
        D,Lc=.737*c,.549*.737*c
        return math.inf if d<D else 2e6*(c/d)**3          # one constant range: no damage below the constant amplitude limit
    return dict(range=ds,toe_strength=toe,use_toe=ds/toe,toe_life=life(ds,toe),root_range=dw,root_strength=root,use_root=dw/root,root_life=life(dw,root),throat_needed=ds*(H-TF)/H*TF/2/root)
if __name__=='__main__':
    print('A %.0f mm2, Iy %.4g, Iz %.4g mm4, Wy %.4g, Wz %.4g mm3, mass %.1f kg, self weight %.3f N/mm'%(A,IY,IZ,WY,WZ,MASS*1000,q))
    for n,f in (('member',member),('deflection',deflection),('weld a=5',weld),('fatigue a=5',fatigue)): print(n,{k:round(v,4) if abs(v)<1e4 else '%.3g'%v for k,v in f().items()})
