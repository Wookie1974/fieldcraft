"""Zick's saddle formulas and Nash's design method, by hand; `python3 zick.py` prints them against Nash's table 6.8 and his worked example."""
import math
def k6(theta,AR):
    """moment at the horn, M = K6 Q R: the shell above the saddle as an arch fixed at its horns, carried by tangential shear like sin(phi) (Zick 1951); a quarter of it where the end is nearer than R/2, straight between"""
    b=math.pi-math.radians(theta)/2; s,c=math.sin(b),math.cos(b)
    # M/(Q R/pi) = u + v cos(p) - p sin(p)/2; the crown neither turns nor moves sideways: the integrals of M and of M cos(p) over 0..b vanish
    f=(s-b*c)/2; g=(-b*math.cos(2*b)/4+math.sin(2*b)/8)/2; A11,A12,A22=b,s,b/2+math.sin(2*b)/4; d=A11*A22-A12*A12; u=(f*A22-g*A12)/d; v=(A11*g-A12*f)/d
    k=abs(u+v*c-b*s/2)/math.pi; return k*(.25 if AR<=.5 else 1 if AR>=1 else .25+.75*(AR-.5)/.5)
def k7(theta): a=.95*(math.pi-math.radians(theta)/2); return (1+math.cos(a))/(math.pi-a+math.sin(a)*math.cos(a))      # ring compression at the bottom
def horn(Q,R,t,b,L,A,theta,te=None):
    """circumferential stress at the horn (compression negative), outside; te: wall with a welded pad that reaches past the horn"""
    be=b+1.56*math.sqrt(R*t); T=te or t; m=k6(theta,A/R); return -Q/(4*T*be)-(1.5*m*Q/T**2 if L>=8*R else 12*m*Q*R/(L*T**2))
if __name__=='__main__':
    print('K6',[(t,round(k6(t,1),4)) for t in(120,135,150,162,165)],'K7',[(t,round(k7(t),3)) for t in(120,150)])
    g=9.81e-6
    for n,(L,R,A,th,b,t,bs,rig,flex) in {1:(7315,458,1410,150,102,3.33,-120.7,-290.5,-120),2:(7315,458,1410,150,102,4.67,-63.1,-174.7,-70.4),3:(54858,1829,6858,162,762,26.6,-194.7,-310.2,-186.2)}.items():
        W=math.pi*R*R*L*g; S=2*math.pi*R*t*L*7.85*g; 
        for w,nm in ((W,'water'),(W+S,'water+steel')): print(n,nm,'Q %.0f N'%(w/2),'horn %.1f'%horn(w/2,R,t,b,L,A,th),'| BS 5500 %.1f, measured rigid %.1f flexible %.1f'%(bs,rig,flex))
