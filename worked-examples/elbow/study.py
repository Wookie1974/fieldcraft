"""One elbow in many meshes: `python3 study.py ME1`. Softness in multiples of 1/h, largest stress in multiples of M / (pi r^2 t), h = wall x bend radius / pipe radius^2. About four minutes."""
from elbow import *
if __name__=='__main__':
    for s in sys.argv[1:]:
        h=h_of(s); r,t,R=SIZES[s]; print('%s: r/t %.1f, R/r %.2f, h %.3f'%(s,r/t,R/r,h)); f=lambda b:max(abs(b[k][0]) for k in (('hoop','in'),('hoop','out')))*math.pi*r*r*t/1e6
        for kind,ms in (('shell',((16,12),(24,18),(32,24),(48,36),(64,48))),('solid',((16,10),(24,16),(32,24),(48,40)))):
            _,o=bend(s,kind,endless=True,na=ms[-1][0],ne=ms[-1][1],nt=1); print('  %s without ends, %d round and %d along: in plane %.3f / h, stress %.2f'%(kind,*ms[-1],o['In'][0]*h,f(o['In'][1])),flush=True)
            for a,e in ms: _,o=bend(s,kind,na=a,ne=e,nt=1); print('  %s with pipes, %d round and %d along: in plane %.3f / h, stress %.2f; out of plane %.3f / h, stress %.2f'%(kind,a,e,o['alone'][0]*h,f(o['In'][1]),o['alone'][1]*h,f(o['Out'][1])),flush=True)
