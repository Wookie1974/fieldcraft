# independent check: 2-pin frame, one redundant H, virtual work, by quadrature (bending + shear + axial). symmetric load
import math
E=210e3;G=E/2.6;cs=math.cos(math.radians(5));t=math.tan(math.radians(5));L=30000;h=6000
tab=[(0,15045,2005.00e6),(685,13870,1440.31e6),(1370,12686,981.15e6),(2055,11501,622.58e6),(2740,9880,337.40e6)]
def hs(s):
    s=max(0,min(2740,s))
    for (a,A,I),(b,B,J) in zip(tab,tab[1:]):
        if s<=b: f=(s-a)/(b-a); return A+f*(B-A),(I**(1/3)+f*(J**(1/3)-I**(1/3)))**3
def H(haunch=1,shear=1,axial=1,drop=0,n=20000):
    g=78.5e-6*9.81/9.81*1.0 # N/mm3 approx 7.85e-9*9810
    g=7.85e-9*9810*1.35
    q=1.35*2.16+1.5*4.45
    def sec(x):
        if haunch and x<3020: return hs((x-250)/cs)
        return 9880,337.4e6
    dx=L/2/n; xs=[(i+.5)*dx for i in range(n)]
    w=[q+g*sec(x)[0]/cs for x in xs]; W=sum(w)*dx
    V=W;M=0;num=den=0
    for x,wi in zip(xs,w):
        A,I=sec(x); y=h+x*t
        if drop and x<3020: y-=(( (I*0+0)) )
        Mi=M+V*dx/2; # moment of simply supported
        ds=dx/cs;As=A*.5 if x<3020 and haunch else 5085
        S0=V*cs;N0=-V*math.sin(math.radians(5))
        # unit H (inward) : M=-y ; N=-cos ; shear=-sin
        num+=ds*(Mi*y/(E*I)+shear*S0*math.sin(math.radians(5))/(G*As)-axial*(-N0)*cs/(E*A))
        den+=ds*(y*y/(E*I)+shear*math.sin(math.radians(5))**2/(G*As)+axial*cs*cs/(E*A))
        M+=V*dx-wi*dx*dx/2;V-=wi*dx
    den+=h**3/3/(E*482e6)+shear*h/(G*5987)
    return num/den,W+g*11600*h,M,(M-num/den*(h+L/2*t))
if __name__=="__main__":
    for kw in ({},{'haunch':0},{'shear':0,'axial':0}): print(kw,[round(v/1e3,2) for v in H(**kw)])
