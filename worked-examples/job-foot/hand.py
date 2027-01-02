"""The foot by hand. No FieldCraft needed."""
from math import *
B=500.; T=35.; XB=190.; AS=353.; ES,EC=210000.,31000.; W,TW=200.,10.
def elastic(N,M,n=ES/EC,A=2*AS):
    """A stiff plate on concrete that carries no pull, anchors as the steel of a cracked section: pressure falls in a straight line from the pressed edge to nothing at y; anchors and concrete stretch in the same straight line (the usual textbook way). Gives y, the anchors' pull, the highest pressure"""
    f=lambda y:(lambda C: (C-N)-C*2/(B*y)*n*A*(B/2+XB-y)/y)((M+N*XB)/(B/2-y/3+XB))       # C from the moments about the anchors; then the anchors' pull two ways
    a,b=1.,B
    for _ in range(200):
        m=(a+b)/2; a,b=(m,b) if f(m)<0 else (a,m)
    y=(a+b)/2; C=(M+N*XB)/(B/2-y/3+XB); return y,C-N,2*C/(B*y)
def footing(N,e): return 3*(B/2-e),2*N/(3*B*(B/2-e))                                  # no anchors, load at e > B/6: length that touches, highest pressure
if __name__=='__main__':
    for nm,N,H in (('bridge full, wind',150e3,20e3),('bridge empty, wind',50e3,20e3)):
        M=H*5500.; y,Z,p=elastic(N,M); lo,hi=(M-N*B/2)/(XB+B/2),(M-N*(W-TW)/2)/(XB+(W-TW)/2)
        print('%s: N %.0f kN, M %.0f kN m. Pull of the two anchors: at least %.0f (concrete pushes at the plate\'s edge), at most %.0f (under the post\'s wall); stiff plate %.0f kN, touches over %.0f mm, %.1f MPa'%(nm,N/1e3,M/1e6,lo/1e3,hi/1e3,Z/1e3,y,p))
    A=W*W-(W-2*TW)**2; I=(W**4-(W-2*TW)**4)/12; M=110e6; print('post: %.0f MPa from bending and %.0f from 150 kN, of 355'%(M*W/2/I,150e3/A))
    f=490/(sqrt(3)*.9*1.25); print('weld round the post: pull side %.0f N per mm; a fillet weld would need a throat of %.1f mm (strength %.0f MPa)'%(M/(W*W+W*W/3)-50e3/(4*W),(M/(W*W+W*W/3)-50e3/(4*W))/f,f))
    print('one M24 8.8 in pull: %.0f kN; friction 0.2 x (50 + 279) = %.0f kN of 20'%(.9*800*AS/1.25/1e3,.2*329))
    h=192.; c=8.9*sqrt(25)*h**1.5; g=(3*h+2*XB)/(3*h); print('concrete cone over anchors %.0f mm deep, no edge near: one %.0f kN, both together %.0f, with a factor 1.5 %.0f kN'%(h,c/1e3,c*g/1e3,c*g/1.5e3))
