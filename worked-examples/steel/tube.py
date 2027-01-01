"""One hollow-section member to EN 1993-1-1 (2005): tension, compression with buckling, bending about both axes, shear, torsion, and all together. Square, rectangular and round tubes of class 1 and 2, hot finished or cold formed. A section with thinner walls is refused.
Forces and moments come from FieldCraft or from statics; compression is positive. N, mm, MPa.
The rules are taken from free books that print them: SCI P374 (worked examples for hollow sections), SCI P363 (tables and the formulas behind them), SCI P385 (torsion) and the design manual of Ferpinta, a tube maker. check_tube.py goes through their examples and tables. The standard itself and your National Annex have the last word.
y is the strong axis of a rectangular tube: My bends it over its height h, Vz goes along h. G, E as in member.py."""
import math
from member import E,G,CURVE,chi,C1
class Tube:
    """Tube(h, b, t) rectangular, Tube(d, None, t) round. cold=True for cold formed (EN 10219), else hot finished (EN 10210): their corners differ, and their buckling curve. Or with the numbers of a section table (keys A Iy Iz Wy Wz It Wt)."""
    def __init__(s,h,b,t,cold=False,**table):
        s.h,s.b,s.t,s.cold=h,b,t,cold; s.round=b is None; assert t<h/2,'the wall is thicker than the tube'
        if s.round:
            d,i=h,h-2*t; s.A=math.pi*(d*d-i*i)/4; s.Iy=s.Iz=math.pi*(d**4-i**4)/64; s.Wy=s.Wz=(d**3-i**3)/6; s.It=2*s.Iy; s.Wt=4*s.Iy/d
        else:
            assert h>=b,'h is the larger side'
            ro,ri=(1.5*t,t) if not cold else (2*t,t) if t<=6 else (2.5*t,1.5*t) if t<=10 else (3*t,2*t)         # corners outside and inside, P363, 3.3.1
            def box(h,b,r): q=(1-math.pi/4)*r*r; c=.2234*r; return [h*b-4*q,b*h**3/12-4*(.0075*r**4+q*(h/2-c)**2),h*b**3/12-4*(.0075*r**4+q*(b/2-c)**2),b*h*h/4-4*q*(h/2-c),h*b*b/4-4*q*(b/2-c)]
            s.A,s.Iy,s.Iz,s.Wy,s.Wz=[o-i for o,i in zip(box(h,b,ro),box(h-2*t,b-2*t,ri))]; rc=(ro+ri)/2; p=2*(h+b-2*t)-2*rc*(4-math.pi); Ap=(h-t)*(b-t)-rc*rc*(4-math.pi); s.It=4*Ap*Ap*t/p+p*t**3/3; s.Wt=s.It/(t+2*Ap/p)
        s.__dict__.update(table); s.iy,s.iz=math.sqrt(s.Iy/s.A),math.sqrt(s.Iz/s.A)
        s.Avz,s.Avy=(2*s.A/math.pi,)*2 if s.round else (s.A*h/(h+b),s.A*b/(h+b))                                   # 6.2.6(3)
    def klass(s,fy,N=0.,My=0.,Mz=0.):
        """Table 5.2; 3 stands for 3 or worse. A wall that bending alone stresses may be thinner than one pressed all over; with moments about both axes every wall is taken as pressed."""
        e=math.sqrt(235/fy)
        if s.round: q=s.h/s.t/e**2; return 1 if q<=50 else 2 if q<=70 else 3
        def wall(c,over):                                                       # over: what stresses it: 'pressed', or a share of it in compression
            k=c/s.t-3
            if over=='pressed': return 1 if k<=33*e else 2 if k<=38*e else 3
            a=min(1.,.5+max(N,0)/(4*(c-3*s.t)*s.t*fy)); return 1 if k<=396*e/(13*a-1) else 2 if k<=456*e/(13*a-1) else 3
        if not My and not Mz: return max(wall(s.h,'pressed'),wall(s.b,'pressed')) if N>0 else 1
        if My and Mz: return max(wall(s.h,'pressed'),wall(s.b,'pressed'))
        return max(wall(s.h,'bent'),wall(s.b,'pressed')) if My else max(wall(s.b,'bent'),wall(s.h,'pressed'))
def check(s,fy,N=0.,My=0.,Mz=0.,Vz=0.,Vy=0.,T=0.,Ly=0.,Lz=0.,psi=1.,psiz=1.,Cmy=None,Cmz=None,sway=False,g0=1.,g1=1.,ncry=None,ncrz=None,curve=None,tip=None):
    """N, My, Mz, Vz, Vy, T: the largest in the member, taken as if they met in one place. Ly, Lz: buckling lengths, left out means held. psi, psiz: end moment ratios; sway: the frame holds itself upright by bending, then both Cm are 0.9.
    ncry, ncrz: elastic buckling loads, from FieldCraft's buckling step for instance. tip: True or False to force or leave out tipping over sideways, which only tall rectangles can do. Gives every number, and `use`: at most 1."""
    N,My,Mz,Vz,Vy,T=float(N),abs(My),abs(Mz),abs(Vz),abs(Vy),abs(T); k=s.klass(fy,N,My,Mz); assert k<3,'class 3 or 4: the walls are too thin for this sheet (classes 1 and 2)'
    e=math.sqrt(235/fy); assert s.round or not(Vz or Vy or T) or max(s.h,s.b)/s.t-2<=72*e,'the wall can buckle in shear: not in this sheet'
    tau=fy/math.sqrt(3)/g0; Npl,Mpy,Mpz=s.A*fy/g0,s.Wy*fy/g0,s.Wz*fy/g0; TR=s.Wt*tau; tt=T/s.Wt; r=dict(klass=k,Npl=Npl,Mpy=Mpy,Mpz=Mpz,TR=TR,tau_t=tt,Vplz=s.Avz*tau,Vply=s.Avy*tau)
    f=max(0.,1-tt/tau); VTz,VTy=f*s.Avz*tau,f*s.Avy*tau; r.update(VTz=VTz,VTy=VTy); inf=float('inf'); div=lambda a,b:a/b if b>0 else (inf if a else 0.)
    v=math.hypot(div(Vz,VTz),div(Vy,VTy)) if s.round else max(div(Vz,VTz),div(Vy,VTy)); rho=(2*v-1)**2 if .5<v<=1 else 1. if v>1 else 0.       # 6.2.8 and 6.2.7(9)
    low=(1-rho)*f; n=abs(N)/Npl; n_=abs(N)/(Npl*low) if low>0 else (inf if N else 0.)                         # shear and torsion lower the strength of the whole section here, which is on the safe side; f on the moment as P385, 3.1.2
    My0,Mz0=Mpy*low,Mpz*low; m=min(1.,n_)
    if s.round: MNy=MNz=My0*(1-m**1.7); al=2.                                                                  # P363, 10.2.1
    else:
        aw,af=min(.5,(s.A-2*s.b*s.t)/s.A),min(.5,(s.A-2*s.h*s.t)/s.A); MNy,MNz=min(My0,My0*(1-m)/(1-.5*aw)),min(Mz0,Mz0*(1-m)/(1-.5*af)); al=min(6.,1.66/(1-1.13*m*m)) if 1-1.13*m*m>0 else 6.
    # two moments: the books print the sum without the root. That passes and fails alike, but it shrinks when a small second moment is added
    r.update(MNy=MNy,MNz=MNz,alpha=al); two=(div(My,MNy)**al+div(Mz,MNz)**al)**(1/al) if My and Mz else max(div(My,MNy),div(Mz,MNz)); r['strength']=max(n_ if N else 0.,v,T/TR,two)
    cv=curve or ('c' if s.cold else 'a0' if fy>=460 else 'a'); r['curve']=cv; NRk,MyRk,MzRk=s.A*fy,s.Wy*fy,s.Wz*fy
    ly=math.sqrt(NRk/(ncry or math.pi**2*E*s.Iy/Ly**2)) if Ly or ncry else 0.; lz=math.sqrt(NRk/(ncrz or math.pi**2*E*s.Iz/Lz**2)) if Lz or ncrz else 0.; xy,xz=chi(ly,CURVE[cv]),chi(lz,CURVE[cv]); r.update(ly=ly,lz=lz,xy=xy,xz=xz,NbyR=xy*NRk/g1,NbzR=xz*NRk/g1)
    xl=1.; can=not s.round and s.h>s.b and My>0 and Lz>0
    if (tip if tip is not None else can and lz>10*s.b/s.h) and can: mcr=C1(psi)*math.pi/Lz*math.sqrt(E*s.Iz*G*s.It); llt=math.sqrt(MyRk/mcr); xl=chi(llt,CURVE['d']); r.update(Mcr=mcr,llt=llt)     # limit: ECCS 119, as P385, 6.2; curve d for tubes: Ferpinta, 4.2.2
    r['xl']=xl; NC=max(N,0.); ny,nz=NC*g1/(xy*NRk),NC*g1/(xz*NRk); cm=lambda p:.9 if sway else max(.4,.6+.4*p); Cmy,Cmz=Cmy or cm(psi),Cmz or cm(psiz)
    kyy=Cmy*(1+min(max(ly-.2,0),.8)*ny); kzz=Cmz*(1+min(max(lz-.2,0),.8)*nz); r.update(kyy=kyy,kzz=kzz,kyz=.6*kzz,kzy=.6*kyy); my,mz=My*g1/(xl*MyRk*f) if f else inf*My if My else 0.,Mz*g1/(MzRk*f) if f else inf*Mz if Mz else 0.          # the torsion lowers the bending strength here too; the books do not treat buckling with torsion
    r['in plane (6.61)']=ny+kyy*my+.6*kzz*mz; r['sideways (6.62)']=nz+.6*kyy*my+kzz*mz; r['use']=max(r['strength'],r['in plane (6.61)'],r['sideways (6.62)'],my if xl<1 else 0.); return r
