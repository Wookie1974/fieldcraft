"""One I-section member to EN 1993-1-1 (2005): strength, buckling about both axes, lateral-torsional buckling, and all together (6.61 and 6.62 with Annex B). Rolled I and H sections of class 1 and 2, doubly symmetric, no torque.
Forces and moments come from FieldCraft or from statics; compression is positive. N, mm, MPa.
The rules are taken from two free books of worked examples that print them, *Steel Buildings in Europe*, Single-storey buildings part 4 (SS4), and SCI P364; check.py goes through their examples. The standard itself and your National Annex have the last word."""
import math
E,G=210e3,81e3
CURVE={'a0':.13,'a':.21,'b':.34,'c':.49,'d':.76}                    # imperfection factors, Table 6.1
class I:
    """a rolled I section from its five dimensions, or with the numbers of a section table (keys A Iy Iz Wy Wz It Iw)"""
    def __init__(s,h,b,tw,tf,r=0.,**table):
        s.h,s.b,s.tw,s.tf,s.r=h,b,tw,tf,r; hw=h-2*tf; q=(4-math.pi)*r*r; c=.2234*r                          # q: the four root fillets, c: their middle from the corner
        s.A=2*b*tf+hw*tw+q; s.Iy=(b*h**3-(b-tw)*hw**3)/12+4*(.0075*r**4+q/4*(hw/2-c)**2); s.Iz=(2*tf*b**3+hw*tw**3)/12+4*(.0075*r**4+q/4*(tw/2+c)**2)
        s.Wy=b*tf*(h-tf)+tw*hw*hw/4+q*(hw/2-c); s.Wz=b*b*tf/2+hw*tw*tw/4+q*(tw/2+c)
        s.It=2*(b-.63*tf)*tf**3/3+hw*tw**3/3+2*(tw/tf)*(.145+.1*r/tf)*(((r+tw/2)**2+(r+tf)**2-r*r)/(2*r+tf))**4      # with the fillets, El Darwish and Johnston 1965
        s.Iw=tf*b**3/24*(h-tf)**2; s.__dict__.update(table); s.iy,s.iz=math.sqrt(s.Iy/s.A),math.sqrt(s.Iz/s.A)
        s.Av=max(s.A-2*b*tf+(tw+2*r)*tf,hw*tw)                       # 6.2.6(3)
    def klass(s,fy,N):
        """class of flange and web, Table 5.2; 3 stands for 3 or worse"""
        e=math.sqrt(235/fy); f=(s.b-s.tw-2*s.r)/2/s.tf; d=s.h-2*s.tf-2*s.r; a=min(1.,max(0.,.5+N/(2*d*s.tw*fy))); w=d/s.tw
        lim=lambda p,q,u,v: p*e/(13*a-1) if a>.5 else u*e/a if a>0 else 1e9
        return max(1 if f<=9*e else 2 if f<=10*e else 3, 1 if w<=lim(396,0,36,0) else 2 if w<=(456*e/(13*a-1) if a>.5 else 41.5*e/a if a>0 else 1e9) else 3)
def chi(lam,alpha,lam0=.2,beta=1.):
    """reduction for a slenderness, 6.3.1.2, and with lam0 0.4 and beta 0.75 the one of 6.3.2.3"""
    if lam<=lam0: return 1.
    p=.5*(1+alpha*(lam-lam0)+beta*lam*lam); return min(1.,1/(p+math.sqrt(p*p-beta*lam*lam)),1/lam/lam)
def curves(s):
    """Table 6.2 for S235 to S420, rolled, flanges up to 40 (h/b over 1.2) or 100 mm"""
    return ('a','b') if s.h/s.b>1.2 else ('b','c')
def C1(psi): return min(2.6,1.77-1.04*psi+.27*psi*psi)              # straight line of moment, psi = smaller over larger end moment (1.77, 1.31, 1.16 for 0, 0.5, 0.72 as SS4, Appendix C)
def Mcr(s,L,c1=1.): k=math.pi**2*E*s.Iz/L**2; return c1*k*math.sqrt(s.Iw/s.Iz+G*s.It/k)
def check(s,fy,N,My,Mz=0.,V=0.,Ly=0.,Lz=0.,Llt=None,psi=1.,psiz=1.,Cmy=None,CmLT=None,g0=1.,g1=1.,mcr=None,ncry=None,ncrz=None,kc=None,lt=None,My_seg=None):
    """N, My, Mz, V: the largest in the member; Ly, Lz, Llt: buckling lengths; psi: end moment ratio. My_seg: the moment for 6.62 when the piece between side supports has less than the member.
    mcr, ncry, ncrz: elastic buckling loads, from FieldCraft's buckling step for instance, in place of the formulas. kc: 6.3.2.3(2), if your National Annex has it. Gives every number, and `use`: at most 1."""
    k=s.klass(fy,max(N,0)); assert k<3,'class 3 or 4: this sheet is for class 1 and 2'
    r=dict(klass=k); Npl,Mpy,Mpz=s.A*fy/g0,s.Wy*fy/g0,s.Wz*fy/g0; Vpl=s.Av*fy/math.sqrt(3)/g0; r.update(Npl=Npl,Mpy=Mpy,Mpz=Mpz,Vpl=Vpl)
    n=abs(N)/Npl; a=min(.5,(s.A-2*s.b*s.tf)/s.A); hw=s.h-2*s.tf; rho=1-(2*V/Vpl-1)**2 if V>Vpl/2 else 1.; red=1-(1-rho)*s.Av**2/(4*s.tw*s.Wy)      # shear over half its limit, 6.2.8(5)
    MNy=min(Mpy*red,Mpy*(1-n)/(1-.5*a)) if n>.25 or abs(N)>.5*hw*s.tw*fy/g0 else Mpy*red
    MNz=Mpz if abs(N)<=hw*s.tw*fy/g0 or n<=a else Mpz*(1-((n-a)/(1-a))**2)
    r.update(MNy=MNy,MNz=MNz); r['strength']=max(n,V/Vpl,(abs(My)/MNy)**(2 if Mz else 1)+(abs(Mz)/MNz)**max(1.,5*n) if Mz else abs(My)/MNy)
    cy,cz=curves(s); NRk,MyRk,MzRk=s.A*fy,s.Wy*fy,s.Wz*fy
    ly=math.sqrt(NRk/(ncry or math.pi**2*E*s.Iy/Ly**2)) if Ly or ncry else 0.; lz=math.sqrt(NRk/(ncrz or math.pi**2*E*s.Iz/Lz**2)) if Lz or ncrz else 0.
    xy,xz=chi(ly,CURVE[cy]),chi(lz,CURVE[cz]); Lt=Lz if Llt is None else Llt; mcr=mcr or (Mcr(s,Lt,C1(psi)) if Lt else None); llt=math.sqrt(MyRk/mcr) if mcr else 0.
    lt=lt or ('b' if s.h/s.b<=2 else 'c'); xl=chi(llt,CURVE[lt],.4,.75)
    if kc: xl=min(1.,1/llt**2 if llt else 1.,xl/min(1.,1-.5*(1-kc)*(1-2*(llt-.8)**2)))
    NC=max(N,0.); ny,nz=NC/(xy*NRk/g1),NC/(xz*NRk/g1); cm=lambda p:max(.4,.6+.4*p); Cmy=Cmy or cm(psi); CmLT=CmLT or cm(psi); Cmz=cm(psiz)
    kyy=Cmy*(1+min(max(ly-.2,0),.8)*ny); kzz=Cmz*(1+min(max(2*lz-.6,0),1.4)*nz); kyz=.6*kzz
    kzy=1-.1*min(lz,1.)*nz/(CmLT-.25) if lz>=.4 else min(.6+lz,1-.1*lz*nz/(CmLT-.25))
    MbR=xl*MyRk/g1; MzR=MzRk/g1; seg=abs(My if My_seg is None else My_seg)
    r.update(ly=ly,lz=lz,llt=llt,xy=xy,xz=xz,xl=xl,NbyR=xy*NRk/g1,NbzR=xz*NRk/g1,Mcr=mcr,MbR=MbR,kyy=kyy,kzy=kzy,kzz=kzz,kyz=kyz)
    r['in plane (6.61)']=ny+kyy*abs(My)/MbR+kyz*abs(Mz)/MzR; r['sideways (6.62)']=nz+kzy*seg/MbR+kzz*abs(Mz)/MzR; r['bending alone']=abs(seg)/MbR
    r['use']=max(r['strength'],r['in plane (6.61)'],r['sideways (6.62)'],r['bending alone']); return r
