"""The bracket in hex20 solids: three load cases, strength, weld line forces, deflection, hot spots and fatigue"""
import sys,math,json,os; sys.path.insert(0,'..'); from fc import run
from hand import *
def model(h=25.,kind='hex20',form=None):
    n=lambda d:max(1,round(d/h)); c=[("model.units",{"system":"mm-t-s-N-MPa"})]
    def block(body,x,y,z,div,faces): c.append(("mesh.block",{"body":body,"kind":kind,"corners":[[x[a],y[b],z[e]] for e in (0,1) for a,b in ((0,0),(1,0),(1,1),(0,1))],"divisions":div,"faces":faces}))
    ys=[-100,-75,-5,5,75,100]; zs=[-50,0,15,285,300,350]; ny=[1,n(70),1,n(70),1]; nz=[n(50),1,n(270),1,n(50)]
    for i in range(5):
        for j in range(5): block('Plate',(-20,0),ys[i:i+2],zs[j:j+2],[1 if h>12 else 2,ny[i],nz[j]],{"6":"back"})
    # the arm: finer towards the weld, 0 to 100 at half the size
    for x0,x1,m in ((0,100,n(100)*2),(100,990,n(890)),(990,1000,1)):
        for i in (1,2,3):
            for j in (1,3): block('Arm',(x0,x1),ys[i:i+2],zs[j:j+2],[m,ny[i],nz[j]],{**({"4":"end"} if x1==1000 else {}),**({"2":"top"} if j==3 else {})})
        for i in ((1,2,3) if x1==1000 else (2,)): block('Arm',(x0,x1),ys[i:i+2],zs[2:4],[m,ny[i],nz[2]],{"4":"end"} if x1==1000 else {}) # the web, and at the end a 10 mm plate that takes the load
    S=lambda name,*g:c.append(("model.set.create",{"name":name,"geometry":[{"body":b,**({"face":f} if f else {})} for b,f in g]}))
    S('steel',('Plate',None),('Arm',None)); S('back',('Plate','back')); S('hoist',('Arm','end')); S('arm',('Arm',None)); S('tip',('Arm','end'))
    c+=[("model.material.create",{"name":"S355","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":7.85e-9}),("model.material.strength",{"name":"S355","yield":FY,"ultimate":FU}),
        ("model.section.create",{"name":"steel","set":"steel","material":"S355","kind":{"type":"solid"},**({"formulation":form} if form else {})}),("model.boundary_condition.create",{"name":"column","type":"fixed","target":{"set":"back"}})]
    F=lambda name,v:c.append(("model.load.create",{"name":name,"type":"force","target":{"set":"hoist"},"vector":v}))
    F('V_design',[0,0,-GQ*FV]); F('H_design',[0,GQ*FH,0]); F('V_service',[0,0,-FV]); F('V_range',[0,0,-DFV])
    for name,f in (('G_design',GG),('G_service',1.)): c.append(("model.load.create",{"name":name,"type":"gravity","acceleration":[0,0,-g*f],"set":"arm"}))
    for name,l in (('LC1',['V_design','G_design']),('LC2',['V_design','H_design','G_design']),('Service',['V_service','G_service']),('Fatigue',['V_range'])):
        c.append(("model.step.create",{"name":name,"procedure":{"type":"static"},"boundary_conditions":["column"],"loads":l}))
    # EN 1993-1-9 detail category 80 with its partial factor, as the fully reversed amplitude (half the range) FieldCraft asks for
    C=80/GMF; pts=[(1e5,C*20**(1/3)),(2e6,C),(5e6,.737*C)] # up to the knee: right for one constant range
    c+=[("model.material.fatigue",{"name":"S355","fatigue":{"curve":{"type":"table","points":[{"cycles":n_,"amplitude":s/2} for n_,s in pts]},"endurance_limit":.737*C/2}}),
        ("model.fatigue.set",{"step":"Fatigue","loading":{"type":"constant_amplitude","max":.5,"min":-.5},"measure":"max_abs_principal","mean_stress":"none"})]
    for name in ('LC1','LC2','Service','Fatigue'): c+=[("solve.static",{"step":name}),("results.reactions",{"step":name,"sets":["back"]})]
    return c
def solve(h,kind='hex20',form=None):
    c=model(h,kind,form)
    c+=[("results.path",{"step":s,"field":"stress_xx","points":[[1e-6,y,300.],[600.,y,300.]],"samples":601}) for s,y in (('LC1',0.),('LC2',-75.),('LC2',75.),('Fatigue',0.),('Fatigue',74.999))]
    # the flange force beside the weld: membrane stress through the thickness, 15 mm (one thickness) from the plate
    c+=[("results.linearize",{"step":st,"from":[15,y,285],"to":[15,y,300]}) for st in ('LC2','Fatigue') for y in (-74.9,-70,-50,-25,-4,4,25,50,70,74.9)]
    c+=[("results.fatigue",{"step":"Fatigue"})]
    c+=[("model.step.create",{"name":"Stability","procedure":{"type":"buckle","modes":1},"boundary_conditions":["column"],"loads":['V_design','H_design','G_design']}),("solve.buckle",{"step":"Stability"})] if kind=='hex20' and h>20 else []
    c.append(("solve.probe",{"step":"Service","set":"tip"})); r=run(c); st=[x for x in r if isinstance(x,dict) and 'max_displacement' in x and 'dofs' in x]; re=[x for x in r if isinstance(x,dict) and 'sets' in x and 'total' in x]; pa=[x for x in r if isinstance(x,dict) and 'distance' in x]
    li=[x for x in r if isinstance(x,dict) and 'membrane' in x]; fa=[x for x in r if isinstance(x,dict) and 'min_life' in x]; bu=[x for x in r if isinstance(x,dict) and x.get('step')=='Stability' and 'modes' in x]
    return st,re,pa,r[-1],li,fa,bu
if __name__=='__main__':
    m=member()
    for h in map(float,sys.argv[1:] or (50,25,12.5)):
        st,re,pa,tip,li,fa,bu=solve(h); at=lambda p,x:p['values'][min(range(601),key=lambda i:abs(p['distance'][i]-x))]
        print('h %g: %d unknowns'%(h,st[0]['dofs']),'| reactions',[[round(v) for v in x['sets'][0]['force']] for x in re],'| warnings',sum((x['warnings'] for x in st),[]))
        print('   largest von Mises',[ '%s %.0f'%(s,x['max_von_mises']['value']) for s,x in zip(('LC1','LC2','Service','Fatigue'),st)],'| service deflection %.3f (hand %.3f)'%(max(abs(n['displacement'][2]) for n in tip['nodes']),deflection()['total']+q*L**4/8/E/IY))
        for nm,p,f in zip(('LC1 top middle','LC2 top y=-75','LC2 top y=75','Fatigue middle','Fatigue edge'),pa,(1,1,1,1,1)): print('   %-15s'%nm,' '.join('%d:%.1f'%(x,at(p,x)) for x in (0,2,4,8,15,30,50,100,200,300,500)))
        i=0
        for nm in ('LC2','Fatigue'):
            v=[x['membrane'] for x in li[i:i+10]]; i+=10; v=[(m_['components'] if isinstance(m_,dict) else m_) for m_ in v]; v=[max(m_[:3],key=abs) for m_ in v]; print('   %s, membrane stress in the flange 15 mm from the plate, y -75 to 75:'%nm,' '.join('%.0f'%x for x in v),'| largest force %.0f N/mm'%(max(v,key=abs)*TF))
        if fa: print('   fatigue, everywhere:',json.dumps({k:fa[0].get(k) for k in ('min_life','min_safety_factor')})[:420])
        if bu: print('   buckling factor',bu[0]['modes'][0])
    M=lambda x:GQ*FV*(L-x)+GG*q*(L-x)**2/2; print('   hand, LC1       ',' '.join('%d:%.1f'%(x,M(x)/WY) for x in (0,2,4,8,15,30,50,100,200,300,500))); print('   hand, fatigue   ',' '.join('%d:%.1f'%(x,DFV*(L-x)/WY) for x in (0,2,4,8,15,30,50,100,200,300,500)))
