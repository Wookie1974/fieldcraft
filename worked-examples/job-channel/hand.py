"""Hand calculation for the channel: a U of 3 mm sheet, 60 wide and 40 high outside, bends of 3 mm inside radius,
400 mm long from the end plate, 500 N down at the free end (x = 401.5, the middle of the 3 mm end cap)."""
import math
F=500.0; E,NU=210000.0,0.3; G=E/2/(1+NU)
T=3.0; RI=3.0; RM=RI+T/2       # sheet, inside bend radius, bend radius at mid-thickness
L=400.0                        # shell model: from the end plate face (x = 0) to the load at the channel's free end; the shell is clamped at the plate's mid-plane, x = -2.5
def midline(n=400):
    """the section's mid-thickness line, as (y, z, length) pieces: web, two bends, two flanges"""
    out=[]; yb=30-T/2-RM; zb=T/2+RM   # bend centres at (+-yb, zb)
    def line(p,q,k):
        for i in range(k):
            a=(i+.5)/k; out.append((p[0]+(q[0]-p[0])*a,p[1]+(q[1]-p[1])*a,math.dist(p,q)/k))
    line((-yb,T/2),(yb,T/2),n)
    for s in (1,-1):
        for i in range(n):
            th=-math.pi/2+(i+.5)/n*math.pi/2; out.append((s*(yb+RM*math.cos(th)),zb+RM*math.sin(th),RM*math.pi/2/n))
        line((s*(30-T/2),zb),(s*(30-T/2),40),n)
    return out
def section():
    m=midline(); A=sum(l for _,_,l in m)*T
    zc=sum(z*l for _,z,l in m)*T/A
    I=sum((z-zc)**2*l for _,z,l in m)*T
    # own bending of the sheet about its mid-line, for the horizontal web (the flanges' is in the line integral)
    I+=2*(30-T/2-RM)*T**3/12
    return A,zc,I
def solid():
    """the same section as a solid, numerically on a fine grid (for the solid model)"""
    h=0.02; A=Sz=Szz=0.0; yb=30-T-RI; zb=T+RI
    z=h/2
    while z<40:
        y=-30+h/2
        while y<30:
            inside=False
            ay=abs(y)
            if ay<=30 and z<=40:
                in_outer=not(ay>yb and z<zb and math.hypot(ay-yb,z-zb)>RI+T)
                in_inner=(ay<30-T and z>T) and not(ay>yb and z<zb and math.hypot(ay-yb,z-zb)<RI)
                inside=in_outer and not in_inner
            if inside: A+=h*h; Sz+=z*h*h; Szz+=z*z*h*h
            y+=h
        z+=h
    zc=Sz/A; return A,zc,Szz-A*zc*zc
A,ZC,I=section()
AS=2*(40-T/2-(T/2+RM))*T   # shear area: the two flanges' straight parts
def sigma_top(x):  # bending stress at the flanges' top edge (z = 40), x from the plate face
    return F*(L-x)*(40-ZC)/I
def deflection(x,root=0.0):  # down at x, the beam clamped at x = root
    a=L-root; xx=x-root
    return F*xx*xx*(3*a-xx)/(6*E*I)+F*xx/(G*AS)
if __name__=='__main__':
    print('shell (mid-line) section: A %.1f mm2, centroid %.3f mm above the outside of the web, I %.0f mm4'%(A,ZC,I))
    As,zs,Is=solid(); print('solid section: A %.1f, centroid %.3f, I %.0f'%(As,zs,Is))
    for x in (100,150,250): print('top edge stress at x %d: %.2f MPa'%(x,sigma_top(x)))
    print('tip deflection, clamped at x = 0: %.4f mm (shear part %.4f)'%(deflection(L),F*L/(G*AS)))
