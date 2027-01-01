"""The hand calculation of the platform. mm, N, MPa, t, s. With DESIGN=after: the design that passes (wider columns that run up to the deck, higher stiffeners)."""
import math,os; AFTER=os.environ.get('DESIGN')=='after'
pi=math.pi; E,NU,RHO,g=210000.,.3,7.85e-9,9810.; G=E/2/(1+NU); FY=235.; GG,GQ=1.35,1.5
LX,LY,HC=3000.,2000.,3000.                                # deck, height of the columns to the underside of the beams
T=6.; SB=500.; SH,ST=100. if AFTER else 80.,8.                               # deck plate; stiffeners: spacing, height, thickness (flats under the deck, along y)
BH,BB,BW,BF=160.,82.,5.,7.4                               # edge beams, the size of an IPE 160, without root radius
CB,CT=100. if AFTER else 80.,4.                       # columns, box; in the design that passes they run up to the deck, the beams are welded against them, and a plate inside carries their lower flanges through
TP=8.
Q=5e-3; HQ=.10                                            # imposed load; share of it sideways at the deck
box=lambda b,t:((b*b-(b-2*t)**2),(b**4-(b-2*t)**4)/12)
AC,IC=box(CB,CT); WC=IC/(CB/2)
AB=2*BB*BF+(BH-2*BF)*BW; IBy=(BB*BH**3-(BB-BW)*(BH-2*BF)**3)/12; WB=IBy/(BH/2)
NS=int(LX/SB)-1
def masses():
    m=dict(deck=LX*LY*T*RHO,stiffeners=NS*(LY-BB)*SH*ST*RHO,beams=(2*LX+2*LY)*AB*RHO,columns=4*HC*AC*RHO); m['total']=sum(m.values()); return m
M=masses(); GD=(M['deck']+M['stiffeners'])*g/LX/LY        # dead load of the deck, per area
qd,qs=GG*GD+GQ*Q,GD+Q                                     # design and service load of the deck
D=E*T**3/12/(1-NU**2)
def plate():                                              # a strip between two stiffeners, held in rotation by its neighbours
    return dict(sigma=qd*SB**2/12/(T**2/6),deflection=qs*SB**4/384/D)
def tee(b):                                               # stiffener with a width b of the deck; z down from the middle of the plate
    a1,a2=b*T,SH*ST; z2=T/2+SH/2; z=a2*z2/(a1+a2); return a1+a2,z,b*T**3/12+a1*z*z+ST*SH**3/12+a2*(z2-z)**2
SCR=4*pi**2*D/T/SB**2                                     # long plate between two stiffeners, hinged edges, pressed along them (Bryan)
def stiffener():
    A,z,I=tee(SB); m=qd*SB*LY**2/8; st,sp=m*(T/2+SH-z)/I,m*z/I; lp=math.sqrt(FY/SCR); rho=min(1,(lp-.22)/lp**2)
    return dict(I=I,sigma_bottom=st,sigma_plate=sp,use=st/FY,deflection=5*qs*SB*LY**4/384/E/I,plate_sigma_cr=SCR,plate_reserve=SCR/sp,slenderness=lp,effective_share_at_yield=rho)
def beam():                                               # alone, hinged at the columns: the safe side
    q,qq=(qd*LY/2+GG*AB*RHO*g),(qs*LY/2+AB*RHO*g); return dict(moment=q*LX**2/8/1e6,sigma=q*LX**2/8/WB,use=q*LX**2/8/WB/FY,deflection=5*qq*LX**4/384/E/IBy)
def frame(L,Ib):                                          # portal on hinged feet, two of them: sway for a force H on the platform
    h=HC+BH/2; return lambda H:H/2*h**2*(h/6/E/IC+L/12/E/Ib)
def critical(L,Ib):                                       # exact for the portal on hinged feet: kh tan kh = 6 (Ib/L)/(Ic/h) (Timoshenko and Gere, chapter 2)
    h=HC+BH/2; b=6*Ib/L/(IC/h); lo,hi=1e-6,pi/2-1e-12
    for _ in range(100): k=(lo+hi)/2; lo,hi=(k,hi) if k*math.tan(k)<b else (lo,k)
    return lo*lo*E*IC/h**2                                # load of one column
lean=lambda h:1/200*min(1,max(2/3,2/math.sqrt(h/1000)))*math.sqrt(.5*(1+1/2)) # the frame out of plumb, two columns in a row (EN 1993-1-1, 5.3.2)
def gravity_moment(L,Ib):                                 # moment the loaded beam puts into the top of its columns, portal on hinged feet (Kleinlogel)
    w=qd*(LY/2 if L==LX else SB/2)+GG*AB*RHO*g; k=Ib/IC*(HC+BH/2)/L; return w*L*L/4/(2*k+3)
def column_stress(d):                                     # first order, sway along x, d below the beam: largest compression at the wall's middle surface
    h=HC+BH/2; c=column(); H=GQ*HQ*Q*LX*LY; Hi=c['V']*lean(h); y=(HC-d)/h
    return (c['V']/4+(H+Hi)*h/2/LX)/AC+(((H+Hi)*h/4+gravity_moment(LX,IBy))+gravity_moment(LY,IBy))*y/WC*(CB-CT)/CB
def column(Ib=IBy):
    V=qd*LX*LY+GG*(M['beams']+M['columns'])*g; h=HC+BH/2; N=V/4; H=GQ*HQ*Q*LX*LY; phi=lean(h); Hi=phi*V
    out={}
    for d,L in (('x',LX),('y',LY)):
        s=frame(L,Ib); horne=1/(V*s(1.)/h); a=4*critical(L,Ib)/V; amp=1/(1-1/a); mg=gravity_moment(L,Ib); m=(H+Hi)*h/4*amp+mg; dN=(H+Hi)*h/2/L*amp
        Ncr=pi**2*E*IC/h**2; lam=math.sqrt(AC*FY/Ncr); al=.49; p=.5*(1+al*(lam-.2)+lam**2); chi=1/(p+math.sqrt(p*p-lam*lam))
        n=(N+dN)/(chi*AC*FY); mu=.9*(1+min(lam-.2,.8)*n); out[d]=dict(alpha_cr=a,alpha_simple=horne,sway_service=s(HQ*Q*LX*LY),amplify=amp,N=(N+dN)/1e3,M=m/1e6,M_from_deck=mg/1e6,chi=chi,sigma=(N+dN)/AC+m/WC,use_strength=((N+dN)/AC+m/WC)/FY,use_buckling=n+mu*m/WC/FY)
    out['V']=V; out['c/t']=(CB-3*CT)/CT; return out
def sway_frequency(L,Ib=IBy): return math.sqrt(1/frame(L,Ib)(1.)/(M['total']-M['columns']*2/3))/2/pi   # a third of the columns moves along (roughly)
if __name__=='__main__':
    r=lambda d:{k:(r(v) if isinstance(v,dict) else round(v,4) if abs(v)<1 else round(v,2)) for k,v in d.items()}
    print('masses kg',{k:round(v*1000,1) for k,v in M.items()},'deck dead load %.3f kN/m2, design %.2f, service %.2f'%(GD*1e3,qd*1e3,qs*1e3)); print('IPE-size beam A %.0f I %.4g W %.4g, column A %.0f I %.4g'%(AB,IBy,WB,AC,IC))
    for n,f in (('plate',plate),('stiffener',stiffener),('beam',beam),('column',column)): print(n,r(f()))
    print('sway Hz x %.2f y %.2f'%(sway_frequency(LX),sway_frequency(LY)))
