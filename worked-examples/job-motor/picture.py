"""the two pictures: FC=... python3 picture.py"""
from job import *
def pic(part,name,step,field,top,scale,cam,fine):
    c,bc=model(part,10,fine)
    if step=='own': c+=[("model.step.create",{"name":"own","procedure":{"type":"frequency","modes":1},"boundary_conditions":bc,"loads":[]}),("solve.frequency",{"step":"own"})]
    else: c+=[("model.step.create",{"name":step,"procedure":{"type":"static"},"boundary_conditions":bc,"loads":["thrust","torque"]}),("solve.static",{"step":step})]
    c+=[("results.contour",{"step":step,"field":field,"bands":12,**({"range":{"min":0,"max":top}} if top else {})}),("results.deformed",{"step":step,"show":True,"scale":scale}),("view.style",{"style":"shaded"}),("view.image.save",{"path":HERE+'/'+name,"size":[1200,1000],"camera":{**cam,"target":{"center_of":"bbox"},"fit":True}})]
    os.path.exists(HERE+'/'+name) and os.remove(HERE+'/'+name); r=run(c,threads=8); print(name,str(r[-1])[:150],flush=True)
if __name__=='__main__':
    C={"yaw":50,"pitch":22}; D={"yaw":140,"pitch":25}
    pic('bracket','swing-stress.png','Swing','von_mises',100,20,D,2); pic('bracket','first-swing.png','own','displacement',None,15,C,2)
