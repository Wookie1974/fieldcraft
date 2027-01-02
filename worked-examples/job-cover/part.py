import json,sys
W,H,t,rt=1000,1600,2.,3.; F=float(sys.argv[2]) if sys.argv[2:] else 30.; RIBS=[float(x) for x in sys.argv[3].split(',')] if sys.argv[3:] else [-530.,0.,530.]; rh=F; BY=[float(x) for x in sys.argv[4].split(',')] if sys.argv[4:] else [-490.,40.,570.]; t=float(sys.argv[5]) if sys.argv[5:] else 2.; RL=float(sys.argv[6]) if sys.argv[6:] else 860.
c=[]; a=lambda n,**p:c.append({"command":n,"params":p})
a("solid.box",corner=[-W/2,-H/2,0],length=W,width=H,height=F,body_name="Cover")
a("solid.box",corner=[-W/2+t,-H/2+t,t],length=W-2*t,width=H-2*t,height=F,operation="cut",targets=["Cover"])
for y in RIBS: a("solid.box",corner=[-RL/2,y-rt/2,t],length=RL,width=rt,height=rh-t,operation="join",targets=["Cover"])
for x in (-470,470):
    for y in BY: a("solid.cylinder",base=[x,y,-1],axis="Z",radius=4.5,height=t+2,operation="cut",targets=["Cover"])
json.dump({"commands":c},open(sys.argv[1],'w'),indent=1)
