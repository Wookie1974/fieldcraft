"""the two pictures: FC=... python3 picture.py"""
import os; from bricks import *
def pic(name,part,step,field,top,scale,cam,which=None):
    import door; door.P=HERE+'/'+part; c=solid(20.); n,_=nodes(c); c,ld=job(c,n); i=next(j for j,x in enumerate(c) if x[0]=='model.step.create'); c=c[:i]
    if step=='own': c+=[("model.step.create",{"name":"own","procedure":{"type":"frequency","modes":1},"boundary_conditions":['bolts'],"loads":[]}),("solve.frequency",{"step":"own"})]
    else: c+=[("model.step.create",{"name":step,"procedure":{"type":"static"},"boundary_conditions":['bolts'],"loads":[step]}),("solve.static",{"step":step})]
    c+=[("results.contour",{"step":step,"field":field,"bands":12,**({"range":{"min":0,"max":top}} if top else {})}),("results.deformed",{"step":step,"show":True,"scale":scale}),("view.style",{"style":"shaded"}),("view.image.save",{"path":HERE+'/'+name,"size":[1400,1000],"camera":{**cam,"target":{"center_of":"bbox"},"fit":True}})]
    os.path.exists(HERE+'/'+name) and os.remove(HERE+'/'+name); r=run(c,threads=8); print(name,str(r[-1])[:120])
if __name__=='__main__':
    C={"yaw":-60,"pitch":35}
    pic('first-swing.png','cover.step','own','displacement',None,15,C); 'only' in sys.argv and sys.exit(); pic('person-better.png','cover-better.step','rib','von_mises',200,15,C)
