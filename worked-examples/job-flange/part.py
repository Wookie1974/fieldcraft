"""The flange joint, a quarter of its upper half: pipe with flange, half the gasket's thickness, two whole bolts with their nuts as plain round heads. SC: SolidCraft's command line tool. Writes flange.step."""
import json,os,subprocess,math
RI,RP,RO,RK,DH,DB,DN,T,FACE,RF,GI,GO,TG,LP=49.15,57.15,110.,90.,18.,16.,24.,22.,3.,79.,57.5,79.,2.,120.
# bore and outside radius of the pipe, outside of the flange, bolt circle, hole, bolt, head (width across flats), flange with its face, height and radius of the face, gasket inside and outside, its thickness, pipe length above the flange
HEAD=13.
def build(out):
    z0=TG/2; c=[]
    cyl=lambda x,y,z,r,h,**k: c.append({"command":"solid.cylinder","params":{"base":[x,y,z],"axis":"Z","radius":r,"height":h,**k}})
    big=300
    cyl(0,0,z0+FACE,RO,T-FACE,body_name="Flange"); cyl(0,0,z0,RF,FACE,operation="join",targets=["Flange"]); cyl(0,0,z0+T,RP,LP,operation="join",targets=["Flange"]); cyl(0,0,z0-5,RI,T+LP+10,operation="cut",targets=["Flange"])
    cyl(0,0,z0-5,GI,5.5,operation="cut",targets=["Flange"])   # half a millimetre off inside the gasket: a face of its own for the pressure
    B=[(RK*math.cos(math.radians(a)),RK*math.sin(math.radians(a))) for a in (22.5,67.5)]
    for x,y in B: cyl(x,y,z0-5,DH/2,T+10,operation="cut",targets=["Flange"])
    cyl(0,0,0,GO,TG/2,body_name="Gasket",operation="new_body"); cyl(0,0,-1,GI,TG,operation="cut",targets=["Gasket"])
    quarter=lambda n: c.extend({"command":"solid.box","params":{"corner":p,"length":l,"width":w,"height":400,"operation":"cut","targets":[n]}} for p,l,w in (([-big,-big,-50],big,2*big),([-big,-big,-50],2*big,big)))
    quarter("Flange"); quarter("Gasket")
    for i,(x,y) in enumerate(B): cyl(x,y,0,DB/2,z0+T,body_name="Bolt%d"%(i+1),operation="new_body"); cyl(x,y,z0+T,DN/2,HEAD,operation="join",targets=["Bolt%d"%(i+1)])
    json.dump({"commands":c},open('/tmp/flange.json','w')); x=subprocess.run([os.environ.get('SC','solidcraft-cli'),'run','/tmp/flange.json','--out',out],capture_output=True,text=True)
    if x.returncode: raise SystemExit(x.stderr[:800]+x.stdout[:300])
    d=json.loads(x.stdout); print([(b['name'],round(b['volume_mm3'],1)) for b in d['bodies']])
if __name__=='__main__': build(os.path.dirname(os.path.abspath(__file__))+'/flange.step')
