"""The flange joint by hand: the flange is a ring that turns as a whole (Timoshenko, Strength of Materials II: a ring under an even twisting couple), the pipe is a long thin shell, the gasket a bed of springs, the bolts are bars. mm, N, MPa. One quarter bolt-to-bolt is never looked at: everything is even round the joint."""
import math
from part import RI,RP,RO,RK,DH,DB,T,FACE,RF,GI,GO,TG,HEAD
pi=math.pi; E,NU=210e3,.3; N=8
def solve(F0=50e3,p=0.,Eg=1000.,lb=None,hole=True,trace=False):
    """F0: tightening of one bolt; p: pressure inside. Gives bolt force, gasket pressure at both edges, turn of the flange, stresses"""
    tp=RP-RI; a=(RP+RI)/2; D=E*tp**3/12/(1-NU**2); b=(3*(1-NU**2))**.25/math.sqrt(a*tp)
    de=DH*math.sqrt(DH*N/2/pi/RK) if hole else 0.                                          # the holes as a groove of this width (the same hole area spread; EN 1591-1 uses the root)
    J=E*T**3/12*math.log(RO/RI)-E*T**3/12*math.log((RK+de/2)/(RK-de/2))                     # couple per radian and per radian round the axis, over the turn
    lb=lb or T+TG/2+DB/2; kb=E*pi*DB**2/4/lb*N/2/pi                                         # bolts: half length to the middle of the gasket, and half a diameter into the head; per radian round
    rg=(GI+GO)/2
    # unknowns: s (flange goes down at radius rg, less gasket thickness), th (turn, the outside goes down), P0, M0 (shear and moment the pipe puts on the ring, per length of its middle line), u (bolt end pulled down)
    # gasket pressure q(r) = Eg/(TG/2) (s + th (r-rg)); bolt force per radian = F0' + kb*(change of stretch)
    kg=Eg/(TG/2); I=lambda k: (GO**(k+1)-GI**(k+1))/(k+1)                                    # integral of r^k
    A0,A1,A2=I(1),I(2)-rg*I(1),I(3)-2*rg*I(2)+rg*rg*I(1)
    def state(p,lock):
        """lock None: the bolts pull with F0. Else the bolt end stays at `lock`. Linear: solved by elimination"""
        wp=p*a*a*(1-NU/2)/E/tp                                                              # free growth of the closed pipe
        # the edge of a long pipe (Timoshenko and Woinowsky-Krieger, chapter 15): Q and M are what the ring puts on it, w its way outwards
        X=T/2
        # the outside of the flange goes down: its upper face moves out by X th and the pipe leans out going up, dw/dz = th
        # w = (b M + Q)/(2 b^3 D) = X th - wp; dw/dz = -(2 b M + Q)/(2 b^2 D) = th
        M=lambda th: -(2*b*b*D*th+2*b**3*D*(X*th-wp))/b; Q=lambda th: 2*b**3*D*(X*th-wp)-b*M(th)
        # balance per radian round the axis, couple about the ring's middle plane and the pipe's radius a, positive when it turns the outside down
        HD=p*RI**2/2                                                                        # end force of the pressure in the pipe wall, up, at radius a
        HT=p*(GI**2-RI**2)/2; rT=(GI+RI)/2 if GI>RI else RI                                  # pressure on the flange's face inside the gasket, up
        def eqs(x):
            s,th,F=x; G=kg*(A0*s+A1*th); Gr=kg*(A1*s+A2*th)+rg*G                              # gasket force and its moment about the axis radius 0
            e1=F-G-HD-HT
            e2=F*RK-Gr-HD*a-HT*rT-(J*th-M(th)*a+Q(th)*a*X)                                    # M and Q of the pipe resist
            e3=F-F0*N/2/pi if lock is None else F-kb*(lock-(s+th*(RK-rg)))
            return e1,e2,e3
        z=eqs((0,0,0)); J3=[[eqs([1. if i==j else 0. for i in range(3)])[k]-z[k] for j in range(3)] for k in range(3)]
        A=[r+[-z[k]] for k,r in enumerate(J3)]
        for i in range(3):
            q=max(range(i,3),key=lambda k:abs(A[k][i])); A[i],A[q]=A[q],A[i]
            for k in range(3):
                if k!=i: f=A[k][i]/A[i][i]; A[k]=[x-f*y for x,y in zip(A[k],A[i])]
        s,th,F=[A[i][3]/A[i][i] for i in range(3)]; u=F/kb+s+th*(RK-rg)
        m=M(th); q0=Q(th); q=lambda r:kg*(s+th*(r-rg)); sm=6*abs(m)/tp**2; ax=p*RI**2/2/a/tp
        return dict(bolt=F*2*pi/N,end=u,turn=th,gasket_in=q(GI),gasket_mean=kg*(A0*s+A1*th)/A0,gasket_out=q(GO),ring=E*th*T/2/RI,pipe_bend=sm,pipe_out=ax-6*m/tp**2,pipe_in=ax+6*m/tp**2,s=s,lock=u,bend=lambda z: -6/tp**2*math.exp(-b*z)*(m*(math.cos(b*z)+math.sin(b*z))+q0/b*math.sin(b*z)),axial=ax)
    t=state(0.,None); w=state(p,t['lock']) if p else t; return t,w
if __name__=='__main__':
    A=pi*(GO**2-GI**2); print('gasket %.0f mm2, mean pressure %.1f MPa when tightened with 8 x 50 kN; end force %.1f kN at 4 MPa'%(A,8*50e3/A,4*pi*GI**2/1e3))
    for Eg in (500.,1000.,5000.):
        for p in (0.,4.,6.): 
            t,w=solve(p=p,Eg=Eg); print('Eg %5.0f p %g'%(Eg,p),' '.join('%s %.4g'%(k,v) for k,v in w.items() if k not in('s','lock','end','bend','axial')))
