"""The stress in the members of the first model with everything in it: force, bending, shear and torsion. Needs a tool with `results.beam.diagram` (PR 2319). The shear stresses are worked out here: V Q/(I t) in the walls, in a box Bredt's T/(2 A t) with the wall's own share T t/J on its outside, in the I T t/J, in a flat bar 3/2 V/A and T/(0.3 b t^2)."""
import sys; from job import *; from hand import *
def box(f,b=CB,t=CT):
    N,Vy,Vz,T,My,Mz=f; A,I=AC,IC; bm=b-t; J=bm**3*t; best=(0,0)
    for k in range(-20,21):
        q=k/20*b/2; fl=min(abs(q),b/2-t)
        for s in (1,-1):
            for (y,z,V1,V2) in ((s*b/2,q,Vz,Vy),(q,s*b/2,Vy,Vz)):            # V1 runs along this wall, V2 across it
                Q=b*t*bm/2/2+t*((b/2-t)**2-min(abs(q),b/2-t)**2)/2              # half the box: half of the other wall and what lies beyond q in this one
                tau=abs(V1)*Q/I/t+abs(V2)*bm/2*fl/I+abs(T)*(1/(2*bm*bm*t)+t/J); sig=N/A+My*z/I-Mz*y/I; v=math.sqrt(sig*sig+3*tau*tau); best=max(best,(v,abs(sig),tau))
    return best
def ibeam(f,h=BH,b=BB,tw=BW,tf=BF):
    N,Vy,Vz,T,My,Mz=f; Iz=(2*tf*b**3+(h-2*tf)*tw**3)/12; J=(2*b*tf**3+(h-tf)*tw**3)/3; best=(0,0); hm=(h-tf)/2
    for k in range(21):
        y=k/20*b/2; tau=abs(Vz)*hm*(b/2-y)/IBy+abs(Vy)*(b*b/4-y*y)/2/Iz+abs(T)*tf/J; sig=abs(N)/AB+abs(My)*h/2/IBy+abs(Mz)*y/Iz; best=max(best,(math.sqrt(sig*sig+3*tau*tau),sig,tau))
        z=k/20*(h/2-tf); tau=abs(Vz)*(b*tf*hm+tw*((h/2-tf)**2-z*z)/2)/IBy/tw+abs(T)*tw/J; sig=abs(N)/AB+abs(My)*z/IBy+abs(Mz)*tw/2/Iz; best=max(best,(math.sqrt(sig*sig+3*tau*tau),sig,tau))
    return best
def flat(f,w=ST,h=SH):
    N,Vy,Vz,T,My,Mz=f; A=w*h; best=(0,0)
    for k in range(21):
        z=k/20*h/2; tau=abs(Vz)*1.5/A*(1-(2*z/h)**2)+abs(T)/(h*w*w/3*(1-.63*w/h)); sig=abs(N)/A+abs(My)*z*12/(w*h**3)+abs(Mz)*6/(h*w*w); best=max(best,(math.sqrt(sig*sig+3*tau*tau),sig,tau))
    return best
if __name__=='__main__':
    m,c=model('beams',50.); S=('Down','Sx','Sy'); G=(('column',box),('beamx',ibeam),('beamy',ibeam),('stiff',flat))
    c+=[("solve.static",{"step":s}) for s in S]; n=len(c); c+=[("results.beam.diagram",{"step":s,"set":g,"stations":3}) for s in S for g,_ in G]; r=run(c)[n:]; i=0; top={}
    if '-v' in sys.argv: import json; print(json.dumps(r[0])[:1500])
    for s in S:
        for g,fn in G:
            for e in r[i]['members']:
                P=e['points'] if 'points' in e else [dict(zip(('N','V_y','V_z','T','M_y','M_z'),x)) for x in zip(*[e[k] for k in ('N','V_y','V_z','T','M_y','M_z')])]
                for p in P:
                    f=[p[k] for k in ('N','V_y','V_z','T','M_y','M_z')]; v=fn(f); N0=fn([f[0],0,0,0,f[4],f[5]])[0]; t=top.setdefault(g,[(0,),0]); t[0]=max(t[0],(*v,s,[round(x) for x in f])); t[1]=max(t[1],N0)
            i+=1
    for g,(v,n0) in top.items(): print('%-7s force and bending alone %.0f MPa, with shear and torsion %.1f (there sigma %.0f, tau %.1f): safety %.2f | %s %s'%(g,n0,*v[:3],FY/v[0],v[3],v[4]))
