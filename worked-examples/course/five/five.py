"""The five examples of ../silent.md: writes the files to open and prints every number of the page. FC=path/to/fieldcraft-cli python3 five.py"""
import sys,os,json,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/../..'); from fc import run
U=("model.units",{"system":"mm-t-s-N-MPa"}); G=lambda n,b,f=None:("model.set.create",{"name":n,"geometry":[{"body":b,**({"face":f} if f else {})}]})
STEEL=("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":210000,"poisson":.3}}); FIX=("model.boundary_condition.create",{"name":"held","type":"fixed","target":{"set":"root"}})
step=lambda n,p,l=['push'],b=['held']:("model.step.create",{"name":n,"procedure":p,"boundary_conditions":b,"loads":l})
def bar(L,W,H,div,force,kind='hex20'):
    c=[[0,0,0],[L,0,0],[L,W,0],[0,W,0],[0,0,H],[L,0,H],[L,W,H],[0,W,H]]
    return [U,("mesh.block",{"body":"Bar","kind":kind,"corners":c,"divisions":div,"faces":{"6":"root","4":"tip"}}),G('all','Bar'),G('root','Bar','root'),G('tip','Bar','tip'),STEEL,("model.section.create",{"name":"Bar","set":"all","material":"Steel","kind":{"type":"solid"}}),FIX,("model.load.create",{"name":"push","type":"force","target":{"set":"tip"},"vector":force})]
def write(name,c): p=os.path.join(HERE,name+'.fieldcraft'); os.path.exists(p) and os.remove(p); run(c+[("file.save",{"path":p})]); return c
S={"type":"static"}; N={"type":"nonlinear_static","nonlinear_geometry":True}
def big(r): return r['max_von_mises']['value'],r['max_displacement']['value'],r['warnings']
def yields():
    c=write('1-yield',bar(200,10,10,[20,1,2],[0,0,-1000])+[step('Push',S)]); print('1 yield: %.0f MPa, %.1f mm, says %s; by hand %.0f MPa'%(*big(run(c+[("solve.static",{"step":"Push"})])[-1]),6*1000*200/1000))
def strut():
    P=math.pi**2*210000*10**4/12/4/500**2; c=write('2-buckling',bar(500,10,10,[25,2,2],[-5000,0,0])+[step('Push',S),step('Buckling',{"type":"buckle","modes":3})]); r=run(c+[("solve.static",{"step":"Push"}),("solve.buckle",{"step":"Buckling"})]); print('2 strut: %.0f MPa, %.2f mm, says %s; factor %.3f, by hand %.3f (Euler %.0f N)'%(*big(r[-2]),r[-1]['modes'][0]['load_factor'],P/5000,P))
def strip():
    c=write('3-bends-far',bar(400,10,2,[40,1,1],[0,0,-25])+[step('Linear',S),step('Large',N)]); r=run(c+[("solve.static",{"step":"Linear"}),("solve.nonlinear",{"step":"Large"})]); print('3 strip: linear %.0f MPa, %.0f mm, says %s'%big(r[-2])); print('  large movements: %.0f MPa, %.0f mm, says %s'%big(r[-1]))
def corner():
    c=[(x['command'],x['params']) for x in json.load(open(HERE+'/../corner.json'))]; c=[x for x in c if not x[0].startswith(('solve.','results.'))]
    for k,n in ((1,'4-corner-coarse'),(8,'4-corner-fine')):
        q=write(n,[(a,{**p,'divisions':[k*d for d in p['divisions']]}) if a=='mesh.block' else (a,p) for a,p in c]); r=run(q+[("solve.static",{"step":"Push"}),("solve.probe",{"step":"Push","at":[[30,40,0]]})]); print('4 corner %s: largest %.1f MPa, moves %.4f mm, says %s; 10 mm beside it %.1f'%(n[9:],*big(r[-2]),r[-1]['nodes'][0]['von_mises']))
def through():
    B=lambda b,x,z,w,h,d,f:("mesh.block",{"body":b,"kind":"hex8","merge":0,"corners":[[x,x,z],[x+w,x,z],[x+w,x+w,z],[x,x+w,z],[x,x,z+h],[x+w,x,z+h],[x+w,x+w,z+h],[x,x+w,z+h]],"divisions":d,"faces":f})
    c=write('5-no-contact',[U,B('Table',0,0,40,10,[8,8,2],{"1":"floor"}),B('Block',10,10,20,10,[4,4,2],{"2":"lid"}),G('table','Table'),G('block','Block'),G('floor','Table','floor'),G('lid','Block','lid'),STEEL,*[("model.section.create",{"name":n,"set":n,"material":"Steel","kind":{"type":"solid"}}) for n in('table','block')],("model.boundary_condition.create",{"name":"held","type":"fixed","target":{"set":"floor"}}),("model.boundary_condition.create",{"name":"down","type":"displacement","target":{"set":"lid"},"values":[0,0,-3,None,None,None]}),step('Down',S,[],['held','down'])])
    r=run(c+[("solve.static",{"step":"Down"}),("results.reactions",{"step":"Down","sets":["floor","lid"]})]); print('5 no contact: %.1f MPa, %.1f mm, says %s; reactions'%big(r[-2]),[x['force'] for x in r[-1]['sets']])
if __name__=='__main__': [f() for f in (yields,strut,strip,corner,through)]
