"""The motor bracket by hand, before any model: python3 hand.py"""
import math
E,NU,RHO=68950.,.33,2.7e-9; B,BB,TB,ZA=130.,160.,16.,120.     # 6061-T6; upright's width, base's width and thickness, shaft's height
RAD,THR,TOR,MM,CG,DM,LM=3000.,2000.,45e3,12.,90.,110.,180.      # belt pull N, thrust N, torque N mm, motor kg, its centre of gravity in front of the seat, its diameter and length
G=9.81
def upright(T,R):
    W=B*T*T/6; z=TB+R; M=THR*(ZA-z); w=MM*G*(CG+T/2+1)
    return dict(thrust=M/W,weight=w/W,radial=RAD*(ZA-z)/(T*B*B/6),peak=lambda k:k*M/W)
def freq(T,Lf,base):
    """motor as a stiff body on a spring blade of free length Lf; base: free length of the base plate up to the first bolts (0: stiff)"""
    I=B*T**3/12; Ib=BB*TB**3/12; m=MM/1000; J=m*(3*(DM/2)**2+LM**2)/12; c,d=CG+T/2+1,ZA-TB-Lf      # centre of gravity from the blade's end: forward, up
    f=[[Lf**3/3/E/I,Lf**2/2/E/I],[Lf**2/2/E/I,Lf/E/I]]; r=base/E/Ib; f=[[f[0][0]+r*Lf*Lf,f[0][1]+r*Lf],[f[1][0]+r*Lf,f[1][1]+r]]   # F: (force, moment) -> (movement y, turn)
    # body: y at centre = y+d*t, z at centre = -c*t ; kinetic energy -> mass matrix in (y,t)
    M=[[m,m*d],[m*d,J+m*(c*c+d*d)]]; A=[[sum(f[i][k]*M[k][j] for k in (0,1)) for j in (0,1)] for i in (0,1)]; t=A[0][0]+A[1][1]; D=A[0][0]*A[1][1]-A[0][1]*A[1][0]
    return [1/math.sqrt(x)/2/math.pi for x in ((t+math.sqrt(t*t-4*D))/2,(t-math.sqrt(t*t-4*D))/2)]
def bent(T,R):
    "a bar bent round the corner (Winkler): the stress at its inner side over the straight bar's"
    rn=T/math.log((R+T)/R); e=R+T/2-rn; return (rn-R)/(T*e*R)*T*T/6
def bolts():
    """pull in one of the two rear bolts... the thrust's moment about the floor, taken by bolts at y 40 and 110 as a stiff plate turning about an edge"""
    M=THR*ZA; w=MM*G
    fw=M*(110.)/(2*(40.**2+110.**2)); bk=M*(90.)/(2*(90.**2+20.**2)); return fw,bk                      # turning about y=0 (thrust towards the wall side), about y=130
SA=[(1e4,120.66),(2e4,99.46),(5e4,80.64),(1e5,71.15),(2e5,64.45),(5e5,58.5),(1e6,55.5),(2e6,53.38),(5e6,51.5),(1e7,50.55),(1e8,48.99)]
def life(a):
    "ORNL's design curve, no mean stress, straight between the points on logarithmic paper"
    if a<=SA[-1][1]: return 1e8
    if a>=SA[0][1]: return 0
    for (n,s),(n2,s2) in zip(SA,SA[1:]):
        if s>=a>=s2: return 10**(math.log10(n)+(math.log10(n2)-math.log10(n))*(math.log(s)-math.log(a))/(math.log(s)-math.log(s2)))
if __name__=='__main__':
    for n,T,R in (('as drawn',12.,4.),('better',20.,6.)):
        u=upright(T,R); print(n,'bending at the rounding: thrust %.1f, motor %.1f, belt %.1f MPa; notch 1.2 to 1.3 on the thrust: %.0f to %.0f MPa; bent round the corner (%.2f): %.0f MPa'%(u['thrust'],u['weight'],u['radial'],u['peak'](1.2),u['peak'](1.3),bent(T,R),u['peak'](bent(T,R))))
        print('   lowest frequency: blade free up to the motor seat %.0f Hz, to the boss %.0f Hz; the base bending up to the first bolts as well: %.0f and %.0f Hz'%(freq(T,49,0)[0],freq(T,64,0)[0],freq(T,49,40-T)[0],freq(T,64,40-T)[0]))
    print('bolt pull, stiff plate: %.0f N thrust one way, %.0f N the other'%bolts())
    v=130*12*164+BB*130*16; print('block to chips; rough mass %.2f kg'%(v*RHO*1000))
