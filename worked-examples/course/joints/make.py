"""writes the two models of the session: the column foot glued to its concrete, and the same foot that only touches it. `make.py`, then `make.py check` solves both."""
import sys,os,json; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path[:0]=[HERE+'/../../job-foot']; from job import *; from today import hold; HERE=os.path.dirname(os.path.abspath(__file__))
def build(glued):
    f=Foot(1,N=50e3,mu=0.,quad=False,glued=glued); hold(f); P={"type":"nonlinear_static","nonlinear_geometry":False,"max_iterations":100}
    return f,f.c+[("model.step.create",{"name":"Wind","procedure":{"type":"static"} if glued else P,"boundary_conditions":f.bc,"loads":["F","M"],"output":["displacement","stress","reaction_force"]})]
for n,g in (('1-glued',True),('2-touching',False)):
    f,c=build(g); p=HERE+'/%s.fieldcraft'%n
    if 'check' not in sys.argv: run(c+[("file.save",{"path":p})]); print(n,os.path.getsize(p))
    else:
        r=run([("file.open",{"path":p}),("solve.static" if g else "solve.nonlinear",{"step":"Wind"}),("results.reactions",{"step":"Wind","sets":["ground"]}),("solve.probe",{"step":"Wind","at":[[-250,0,0]]}),("results.contour",{"step":"Wind","field":"stress_zz"})])[-4:]
        nut=next(x for x in r[0]['reference_points'] if x['name']=='nut-left')['displacement'][2]; print(n,'ground %.1f kN, of the load 25 kN; anchor spring %.0f N/mm x %.5f mm = %.1f kN; largest displacement'%(r[1]['sets'][0]['force'][2]/1e3,f.k,nut,f.k*nut/1e3),r[0]['max_displacement'],r[0].get('warnings'),r[3]['contour']['range'],[x['displacement'][2] for x in r[2]['nodes']])
