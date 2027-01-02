"""The cover by hand: section of a stiffener with its strip of sheet, bending under wind and a person, lowest frequency, plate between stiffeners, bolts"""
import math
E,NU,RHO,FY,FU=210000.,.3,7.85e-9,235.,360.; t=2.; q=.0008; P=1000.; pi=math.pi; D=E*t**3/12/(1-NU**2)
def tee(b,h=28.,w=3.):
    "strip of sheet b x t under a bar w x h: area, axis from the outside of the sheet, I"
    A=b*t+w*h; z=(b*t*t/2+w*h*(t+h/2))/A; I=b*t**3/12+b*t*(z-t/2)**2+w*h**3/12+w*h*(t+h/2-z)**2; return A,z,I
def beam(name,pitch,L=940.):
    for what,b in (('whole strip',pitch),('half',pitch/2)):
        A,z,I=tee(b); top=(30-z); u=5*q*pitch*L**4/384/E/I; M=q*pitch*L*L/8; up=P*L**3/48/E/I; Mp=P*L/4-P*200/8; f=pi/2*math.sqrt(E*I/(RHO*(pitch*t+84.)*L**4)); print('%s, pitch %g, %s of sheet working with it: axis %.1f, I %.0f mm4; wind: %.2f mm, %.0f MPa in the bar; a person on the bar: %.2f mm, %.0f MPa; swings at %.1f Hz'%(name,pitch,what,z,I,u,M*top/I,up,Mp*top/I,f))
def plate(a,b):
    "sheet a x b between stiffeners, first frequency simply supported and the long edges held (strip)"
    k=pi/2*math.sqrt(D/RHO/t); print('sheet %g x %g: swings at %.1f Hz on hinges, %.1f with its long edges held; wind %.2f mm held, %.2f on hinges'%(a,b,k*(1/a**2+1/b**2),22.37/2/pi/a**2*math.sqrt(D/RHO/t),q*a**4/384/D,5*q*a**4/384/D))
if __name__=='__main__':
    print('sheet: D %.0f N mm'%D); beam('as drawn',530.); plate(530,940); beam('five',320.); plate(320,940)
    print('wind on all: %.0f N, %.0f on a bolt if even'%(q*1e3*1.6e3,q*1.6e6/6)); print('mass: %.1f kg as drawn'%(RHO*1e3*(1000*1600*2+2*(1000+1596)*2*28+3*860*3*28)))
