"""One pressed piece of gasket, 10 x 10 x 2 mm, against its own curves. Pressed to 12 MPa, let go to 6, pressed to 35, let go to 17.5, pressed to 65: every closure by hand."""
import sys,os; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; from fc import run
LOAD=[(.02,4.),(.06,20.),(.10,50.)]; UN=[(10.,1000.),(50.,5000.)]; G={"loading":[{"strain":a,"stress":b} for a,b in LOAD],"unloading":[{"stress":a,"modulus":b} for a,b in UN]}
def curve(p):                                              # closure at a pressure, pressed for the first time; the last piece carries on
    P=[(0.,0.)]+LOAD
    for (a,b),(c,d) in zip(P,P[1:]):
        if p<=d or (c,d)==P[-1]: return a+(p-b)*(c-a)/(d-b)
def EG(p): (a,b),(c,d)=UN; return b+(d-b)*min(max((p-a)/(c-a),0),1)
def hand(path):
    top=0.; out=[]
    for p in path: top=max(top,p); out.append(curve(top)-(top-p)/EG(top))
    return out
PATH=[12.,6.,12.,35.,17.5,65.,30.]
def go(kind,div=(2,2,1),flat=False):
    M=max(PATH); n=len(PATH); lp=[[0,0]]+[[(i+1)/n,p/M] for i,p in enumerate(PATH)]
    f={"6":"x0","4":"x1","1":"z0","2":"z1"}; box=[[0,0,0],[10,0,0],[10,10,0],[0,10,0],[0,0,2],[10,0,2],[10,10,2],[0,10,2]]
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"G","kind":kind,"corners":box,"divisions":list(div),"faces":{"1":"bottom","2":"top"}})]
    c+=[("model.set.create",{"name":s,"geometry":[{"body":"G",**({"face":s} if s!='all' else {})}]}) for s in ('all','top','bottom')]
    c+=[("model.material.create",{"name":"Fibre","elastic":{"type":"isotropic","young":300,"poisson":.25},"gasket":G}),("model.section.create",{"name":"g","set":"all","material":"Fibre","kind":{"type":"solid"}}),("model.boundary_condition.create",{"name":"held","type":"fixed","target":{"set":"bottom"}}),
        ("model.load.create",{"name":"p","type":"pressure","set":"top","magnitude":M}),("model.step.create",{"name":"P","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"load_path":lp,"initial_increment":.5/n,"max_increment":.5/n},"boundary_conditions":["held"],"loads":["p"],"output":["displacement","stress","reaction_force"]}),("solve.nonlinear",{"step":"P"})]
    r=run(c)[-1]; inc=[x for x in r['increments'] if x.get('converged',True)]; return r,inc,c
def turns(inc):
    """the increments that end at the pressures of PATH, in order"""
    f=[x['load_factor']*max(PATH) for x in inc]; out=[]; k=0
    for i,v in enumerate(f):
        if k<len(PATH) and abs(v-PATH[k])<1e-9*max(PATH): out.append(i); k+=1
    return out
if __name__=='__main__':
    want=hand(PATH); print('closure over thickness by hand:',[round(x,5) for x in want])
    for kind in ('hex8','hex20','tet10','tet4','wedge6'):
        try: r,inc,c=go(kind)
        except SystemExit as e: print(kind,str(e)[:300]); continue
        fr=turns(inc)
        q=run(c+[("solve.probe",{"step":"P","at":[[5,5,2]],"frame":i+1}) for i in fr])[-len(fr):]; got=[-x['nodes'][0]['displacement'][2]/2 for x in q]; s=[-x['nodes'][0]['stress'][2] for x in q]
        print('%-6s'%kind,[round(x,5) for x in got],'pressure',[round(x,3) for x in s],'largest difference %.1e'%max(abs(a-b) for a,b in zip(got,want)),'increments',len(inc),r['warnings'][:2])
