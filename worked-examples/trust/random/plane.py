"""A glued sector between two symmetry planes, one of them inclined, pressed evenly from above and free to spread: the stress is -p everywhere and every displacement is linear, exactly."""
import sys,os,math; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; from fc import run
def go(kind,a,b,ang,way,swap,turn=0.,solve='solve.static',push=5.):
    w,t=math.radians(ang),math.radians(turn); rot=lambda p:[p[0]*math.cos(t)-p[1]*math.sin(t),p[0]*math.sin(t)+p[1]*math.cos(t),p[2]]
    q=[(0,0),(10,0),(10+10*math.cos(w),10*math.sin(w)),(10*math.cos(w),10*math.sin(w))]
    blk=lambda B,z0,z1,n: ("mesh.block",{"body":B,"kind":kind,"corners":[rot([x,y,z]) for z in (z0,z1) for x,y in q],"divisions":[n,n,1],"faces":{"1":B+"bot","2":B+"top","3":B+"y","6":B+"x"},"merge":0})
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),blk('A',0,8,a),blk('B',8,16,b)]; F=lambda *q: [{"body":x[0],**({"face":x} if len(x)>1 else {})} for x in q]
    for n,g in (('all',F('A','B')),('bot',F('Abot')),('top',F('Btop')),('sx',F('Ax','Bx')),('sy',F('Ay','By')),('m',F('Atop')),('s',F('Bbot'))): c.append(("model.set.create",{"name":n,"geometry":g}))
    c+=[("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":1000.,"poisson":.3}}),("model.section.create",{"name":"all","set":"all","material":"M","kind":{"type":"solid"}}),("interaction.tie",{"name":"t","main":'s' if swap else 'm',"secondary":'m' if swap else 's'})]
    nx=rot([math.sin(w),-math.cos(w),0]); ny=rot([0,1,0])
    for n,v in (('sx',nx),('sy',ny)): c.append(("model.boundary_condition.create",{"name":n,"type":"frictionless","target":{"set":n}} if way=='frictionless' else {"name":n,"type":"symmetry","target":{"set":n},"plane":{"normal":v}}))
    c+=[("model.boundary_condition.create",{"name":"bz","type":"displacement","target":{"set":"bot"},"values":[None,None,0,None,None,None]}),("model.load.create",{"name":"p","type":"pressure","set":"top","magnitude":push})]
    c+=[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["sx","sy","bz"],"loads":["p"]}),(solve,{"step":"S"}),("solve.probe",{"step":"S","at":[]})]
    # every node of both blocks, asked for by where it is
    AT=[]
    for n,z0 in ((a,0),(b,8)):
        for i in range(2*n+1):
            for j in range(2*n+1):
                for z in (0,4,8): r,s=i/2/n,j/2/n; AT.append(rot([10*r+10*s*math.cos(w),10*s*math.sin(w),z0+z]))
    c[-1][1]['at']=AT
    try: q=run(c)[-1]['nodes']
    except SystemExit as e: return 'refused: '+' '.join(str(e).split('error: ')[-1].split())[:400]
    e=push/1000; err=0
    for n in q:
        x=n['xyz']; u=n['displacement']; ex=[.3*e*x[0],.3*e*x[1],-e*x[2]]; err=max(err,*[abs(p-r) for p,r in zip(u,ex)])
    return err/(e*16)
if __name__=='__main__':
    n=r=0; worst=0; seen={}
    for kind in ('hex8','hex20','tet4','tet10'):
        for way in ('symmetry','frictionless'):
            for ang in (90,60,45,30):
                for a,b in ((1,2),(2,1),(3,2),(2,3),(4,3)):
                    for swap in (0,1):
                        for turn in (0.,20.):
                            v=go(kind,a,b,ang,way,swap,turn); k=(kind,way,ang,turn); s=seen.setdefault(k,[0,0,0.]); s[0]+=1
                            if isinstance(v,str): s[1]+=1; last=v
                            else: s[2]=max(s[2],v)
    for k,v in seen.items(): print(k,'of %d refused %d, largest error of the rest %.1e'%tuple(v))
    print(last if any(v[1] for v in seen.values()) else '')
