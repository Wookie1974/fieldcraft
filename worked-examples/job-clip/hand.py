"""The push by hand, without the guide's shortcut: a tapered beam (bending only) with a stiff hook on its end, a round edge on the lead-in, friction. Two equations: the edge touches the lead-in, turned with the hook's end. mm, N"""
from clip import *
def curve(mu,r=3.,gap=.05,n=400,steps=60):
    a0,rho=math.radians(ALPHA),math.atan(mu); X=[(i+.5)*L/n for i in range(n)]; dx=L/n; EI=[ES*B*(H*(1-x/2/L))**3/12 for x in X]; ya=lambda x:-H/2*(1-x/2/L)
    xc0=L+(U+gap-gap-r)/math.tan(a0)+r/math.sin(a0)+.002; out=[]; z=[L+3.6,.05]                      # x of the touched point, force back
    def state(xc,P):
        h=(U+gap)-(xc-L)*math.tan(a0); th=math.radians(5.)
        for _ in range(30):
            W=P*math.tan(a0+th+rho); M=[P*(xc-x)-W*(h-ya(x)) for x in X]; th=sum(m/e for m,e in zip(M,EI))*dx
        v=sum(m/e*(L-x) for m,e,x in zip(M,EI,X))*dx+th*(xc-L); return h,th,v,W
    def miss(z,s):
        xc,P=z; h,th,v,W=state(xc,P); a=a0+th; return (xc+th*(h-ya(L))-(xc0-s-r*math.sin(a)),h-v-(gap+r-r*math.cos(a)))
    for k in range(1,steps+1):
        s=k*4./steps
        for _ in range(60):
            f=miss(z,s); e=1e-6; A=[[(p-q)/e for p,q in zip(miss([z[0]+(j==0)*e,z[1]+(j==1)*e],s),f)] for j in (0,1)]; d=A[0][0]*A[1][1]-A[1][0]*A[0][1]
            dz=(-(f[0]*A[1][1]-f[1]*A[1][0])/d,-(A[0][0]*f[1]-A[0][1]*f[0])/d); z=[z[0]+dz[0],z[1]+dz[1]]
            if abs(f[0])+abs(f[1])<1e-10: break
        if not (abs(f[0])+abs(f[1])<1e-6 and z[0]>L): break                    # past the crest
        h,th,v,W=state(*z); out.append((s,W,z[1],math.degrees(th)))
    return out
if __name__=='__main__':
    for mu in (0.,.3,.6): q=curve(mu); m=max(q,key=lambda v:v[1]); print('friction %.1f: push %.1f N at %.2f mm, %.1f N back, hook turned %.1f degrees'%(mu,m[1],m[0],m[2],m[3]),' '.join('%.1f: %.0f/%.0f;'%v[:3] for v in q[::6]))
