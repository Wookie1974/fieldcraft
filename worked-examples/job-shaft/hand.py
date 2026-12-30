"""The hand calculation of the shaft. mm, N, MPa, t, s."""
import math
pi=math.pi; E,NU,RHO=210000.,.3,7.85e-9; G=E/2/(1+NU); FY,FU=370.,630.   # C45 +QT, 40 to 100 mm
XP,XA,XG,XB=-100.,0.,200.,400.                       # pulley, bearing A, gear, bearing B
D1,D2,R,XL,XR=48.,58.,2.4,120.,280.                  # diameters, fillet radius, the two shoulders
P,F,T=3000.,12000.,900e3                             # pull of the belt, force of the gear (both down), torque from pulley to gear
MP,MG=.006,.012                                      # masses of pulley and gear, t
RPM=1500.; N_REQ=1.5; U_LIM,S_LIM=.10,.0010          # speed; asked: safety, deflection at the gear, slope at the bearings
W=lambda d:pi*d**3/32; I=lambda d:pi*d**4/64; WP=lambda d:pi*d**3/16
RB=(F*(XG-XA)-P*(XA-XP))/(XB-XA); RA=P+F-RB
def M(x):                                            # bending moment, tension below positive
    return (-P*(x-XP)+(RA*(x-XA) if x>XA else 0)-(F*(x-XG) if x>XG else 0))
def pilkey(mode,h=(D2-D1)/2,r=R,D=D2):                   # Pilkey's fit to Peterson's charts, h/r from 2 to 20 (bending) and 0.25 to 4 (torsion)
    q,s=h/r,math.sqrt(h/r); c={'b':(1.232+.832*s-.008*q,-3.813+.968*s-.26*q,7.423-4.868*s+.869*q,-3.839+3.07*s-.6*q),'t':(.905+.783*s-.075*q,-.437-1.969*s+.553*q,1.557+1.073*s-.578*q,-1.061+.171*s+.086*q)}[mode]
    return sum(a*(2*h/D)**i for i,a in enumerate(c))
# Noda, Takase, Monda 1997, Tables 4 and 5: computed factors for 2h/D = 0.1, 0.2, 0.3 at 2r/D = 0.05 and 0.1. Pilkey's charts are about 10 % too low in bending
NODA=dict(b={.05:(2.304,2.549,2.576),.1:(1.875,2.034,2.067)},t={.05:(1.638,1.746,1.753),.1:(1.420,1.479,1.476)})
def kt(mode,h=(D2-D1)/2,r=R,D=D2):                   # a parabola in 2h/D, straight in the logarithms over 2r/D
    s=(2*h/D-.2)/.1; q=lambda v:v[1]+s*(v[2]-v[0])/2+s*s*(v[2]-2*v[1]+v[0])/2
    a,b=q(NODA[mode][.05]),q(NODA[mode][.1]); return a*(b/a)**(math.log(2*r/D/.05)/math.log(2))
SE=.5*FU*4.51*FU**-.265*1.24*D1**-.107               # endurance limit: machined surface, size (Shigley)
def shoulder(x,torque):
    sb,tt=abs(M(x))/W(D1),(T if torque else 0)/WP(D1); a,m=kt('b')*sb,math.sqrt(3)*kt('t')*tt
    return dict(M=M(x)/1e3,sigma_nom=sb,sigma_a=a,tau_nom=tt,vm_mean=m,n_fatigue=1/(a/SE+m/FU),n_yield=FY/math.hypot(a,m))
KEY=dict(straight=2.25,end=2.35,wall=3.39)           # Fessler et al. 1969: largest principal stress / nominal shear, in torsion
def dia(x): return D2 if XL<x<XR else D1
class Beam:
    """Timoshenko beam elements, for deflection and critical speed. Stiffness and mass of a stepped round bar in one plane."""
    def __init__(s,n=510,L0=-100.,L1=410.):
        s.x=[L0+(L1-L0)*i/n for i in range(n+1)]; m=2*(n+1); s.K=[[0.]*8 for _ in range(m)]; s.M=[[0.]*8 for _ in range(m)]; s.m=m
        for e in range(n):
            a,b=s.x[e],s.x[e+1]; l=b-a; d=dia((a+b)/2); A=pi*d*d/4; ks=6*(1+NU)/(7+6*NU); f=12*E*I(d)/(ks*G*A*l*l); k=E*I(d)/l**3/(1+f)
            ke=[[12*k,6*l*k,-12*k,6*l*k],[0,(4+f)*l*l*k,-6*l*k,(2-f)*l*l*k],[0,0,12*k,-6*l*k],[0,0,0,(4+f)*l*l*k]]
            c=RHO*A*l/420; me=[[156*c,22*l*c,54*c,-13*l*c],[0,4*l*l*c,13*l*c,-3*l*l*c],[0,0,156*c,-22*l*c],[0,0,0,4*l*l*c]]
            for i in range(4):
                for j in range(i,4): s.K[2*e+i][j-i]+=ke[i][j]; s.M[2*e+i][j-i]+=me[i][j]
    def at(s,x): return 2*min(range(len(s.x)),key=lambda i:abs(s.x[i]-x))
    def factor(s):
        K=[r[:] for r in s.K]
        for x in (XA,XB): K[s.at(x)][0]+=1e15          # the bearings
        for i in range(s.m):                           # banded LDL
            for j in range(1,8):
                if i+j<s.m:
                    f=K[i][j]/K[i][0]
                    for k in range(j,8): K[i+j][k-j]-=f*K[i][k]
        s.F=K
    def solve(s,b):
        b=b[:]; K=s.F
        for i in range(s.m):
            for j in range(1,8):
                if i+j<s.m: b[i+j]-=K[i][j]/K[i][0]*b[i]
        for i in reversed(range(s.m)): b[i]=(b[i]-sum(K[i][j]*b[i+j] for j in range(1,8) if i+j<s.m))/K[i][0]
        return b
    def mul(s,v):
        o=[0.]*s.m
        for i in range(s.m):
            for j in range(8):
                if i+j<s.m: o[i]+=s.M[i][j]*v[i+j]; o[i+j]+=(s.M[i][j]*v[i] if j else 0)
        for x,m in ((XP,MP),(XG,MG)): o[s.at(x)]+=m*v[s.at(x)]
        return o
def stiffness():
    b=Beam(); b.factor(); f=[0.]*b.m; f[b.at(XP)]=-P; f[b.at(XG)]=-F; u=b.solve(f)
    v=[1.]*b.m
    for _ in range(60): w=b.solve(b.mul(v)); l=1/max(map(abs,w)); v=[x*l for x in w]
    mv=b.mul(v); w=b.solve(mv); l=sum(a*c for a,c in zip(v,mv))/sum(a*c for a,c in zip(w,mv))
    return dict(u_gear=u[b.at(XG)],u_pulley=u[b.at(XP)],slope_A=u[b.at(XA)+1],slope_B=u[b.at(XB)+1],f1=math.sqrt(l)/2/pi,critical_rpm=60*math.sqrt(l)/2/pi)
if __name__=='__main__':
    show=lambda d:{k:round(v,5) if abs(v)<1 else round(v,2) for k,v in d.items()}
    print('RA %.0f RB %.0f N, Se %.1f MPa, Kt bending %.3f torsion %.3f (Pilkey %.3f, %.3f)'%(RA,RB,SE,kt('b'),kt('t'),pilkey('b'),pilkey('t')))
    print('left shoulder',show(shoulder(XL-R,True))); print('right shoulder',show(shoulder(XR+R,False)))
    print('gear seat: bending %.1f MPa'%(M(XG)/W(D2)))
    t=T/WP(D1); print('keyway, torque only: nominal shear %.1f MPa, largest principal stress'%t,{k:round(v*t,1) for k,v in KEY.items()})
    s=stiffness(); print(show(s)); k=max((abs(s['u_gear'])/U_LIM)**.25,(abs(s['slope_B'])/S_LIM)**.25); print('stiff enough with all diameters %.3f times: %.1f and %.1f mm'%(k,k*D1,k*D2))
