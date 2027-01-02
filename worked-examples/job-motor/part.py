"""Motor bracket, milled from one block: python3 part.py OUT.json THICKNESS ROUNDING. Written for SolidCraft; millimetres, shaft along Y at z = 120"""
import json,sys
T=float(sys.argv[2]) if sys.argv[2:] else 12.; R=float(sys.argv[3]) if sys.argv[3:] else 4.
c=[]; a=lambda n,**p:c.append({"command":n,"params":p})
a("solid.box",corner=[-80,0,0],length=160,width=130,height=16,body_name="Bracket")
a("solid.box",corner=[-65,0,16],length=130,width=T,height=164,operation="join",targets=["Bracket"])
a("solid.cylinder",base=[0,T-20,120],axis="Y",radius=40,height=20-T+1,operation="join",targets=["Bracket"]) if T<20 else None
a("solid.cylinder",base=[0,T-1,120],axis="Y",radius=55,height=2,operation="join",targets=["Bracket"])
a("solid.fillet",edges=[[0,T,16]]+([[-65,T/2,16],[65,T/2,16]] if T>12 else []),radius=R)
if T>12: a("solid.fillet",edges=[[0,T,175]],radius=1)
a("solid.cylinder",base=[0,T-20-1,120],axis="Y",radius=23.5,height=22,operation="cut",targets=["Bracket"])
a("solid.cylinder",base=[0,T-12,120],axis="Y",radius=27.5,height=14,operation="cut",targets=["Bracket"])
for x in (-65,65):
    for y in (40,110):
        a("solid.cylinder",base=[x,y,-1],axis="Z",radius=4.5,height=18,operation="cut",targets=["Bracket"])
        a("solid.cylinder",base=[x,y,15],axis="Z",radius=9,height=2,operation="cut",targets=["Bracket"])
json.dump({"commands":c},open(sys.argv[1],'w'),indent=1)
