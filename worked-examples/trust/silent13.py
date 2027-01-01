"""Case 73: a pipe elbow in shells that looks finely meshed. FC=path/to/fieldcraft-cli python3 silent13.py"""
import sys,os,math; H=os.path.dirname(os.path.abspath(__file__)); sys.path[:0]=[H+'/..',H+'/../elbow']
import elbow as e; from fc import run
vm=lambda s:math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2))
for na,ne in ((16,12),(24,18),(48,36),(64,48)):
    n=e.Net(e.SIZES['ME1'],'shell',na=na,ne=ne,nt=1,L=4.); M=math.pi*n.r**2*n.t; N={x[1]['label']:x[1]['nodes'] for x in n.c if x[0]=='mesh.element.add'}; el=list(N); P=[("solve.probe",{"step":"S","elements":el[i:i+9000]}) for i in range(0,len(el),9000)]
    q=run(n.model({'S':dict(M=(0,0,M))})+[("solve.static",{"step":"S"})]+P); A={}
    for x in (x for z in q[-len(P):] for x in z['elements']):
        for f in ('top','bottom'):
            for k,v in zip(N[x['element']],x[f]): A.setdefault((k,f),[]).append(v)
    s=max(vm([sum(c)/len(v) for c in zip(*v)]) for v in A.values())
    print('%d round the pipe, %d along the bend: largest stress of both faces %.2f x M/(pi r² t); about the mesh it says: %s'%(na,ne,s,[w for w in q[-len(P)-1]['warnings'] if 'coarse' in w] or 'nothing'),flush=True)
