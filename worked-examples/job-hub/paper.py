"""A measured shrink fit: McMillan, Hendry, Woolley, Pavier, Exp. Mech. 58 (2018) 407-415, open access. Shaft 40 mm pulled out of a hub 100 x 110 mm that is held at the loaded end; 31.5 um on the diameter; slip measured in holes
20, 40, 60 and 80 mm from that end. paper.py [H]: element length at the ends"""
from axi import *
d,D,LH,LE,dl,E,nu=40.,100.,110.,100.,.0315,210000.,.29
HOLES=(20.,40.,60.,80.)
def model(mu,h=1.,load=120e3,inc=1/12,out=None):
    """pulled with `load`, or, with `out`, moved out by that many mm"""
    m=Axi(); Y=[-v for v in reversed(grade(0.,LE,h,big=2.))]; low=[-LH+v for v in one(0.,LH-LE,h)][:-1]     # y = 0 is the loaded end of the hub, the shaft goes up from there
    Y=sorted(set(Y)|{-q for q in HOLES}); Y=[y for i,y in enumerate(Y) if i==0 or y-Y[i-1]>.3*h or -y in HOLES]
    up=[-v for v in reversed(one(-40.,0.,h))][1:]; R=one(0.,d/2,h,1.4)
    m.part('shaft',R,Y+up); m.part('hub',[d/2+D/2-v for v in reversed(one(d/2,D/2,h,1.4))],low+Y)
    m.skin('shaft_skin','shaft',('out',lambda y:y<0)); m.skin('bore','hub',('in',lambda y:y>-LE)); m.material('shaft_steel',E,nu); m.material('hub_steel',E,nu,1e-5); m.section('shaft','shaft_steel'); m.section('hub','hub_steel')
    m.nodes('axis','shaft',lambda x,y:x<1e-9); m.nodes('held','hub',lambda x,y:abs(y)<1e-9); m.nodes('pulled','shaft',lambda x,y:y>40-1e-6); m.hold('ax','axis',(0,)); m.hold('h','held',(None,0))
    m.c.append(("model.load.create",{"name":"shrink","type":"temperature","target":{"set":"hub"},"value":-(dl/d)/1e-5}))
    m.c.append(("interaction.contact.pair",{"name":"fit","main":"shaft_skin","secondary":"bore","friction":{"static":mu}}))
    m.skin('end','shaft',('top',lambda y:True)); m.c.append(("model.load.create",{"name":"pull","type":"force","target":{"set":"end"},"vector":[0,load,0]}))
    if out: m.hold('out','pulled',(None,out))
    m.c+=[("model.step.create",{"name":"Fit","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":.25},"boundary_conditions":["ax","h"],"loads":["shrink"]}),
      ("model.step.create",{"name":"Pull","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"continues_from":"Fit","initial_increment":inc,"max_increment":inc,"max_increments":400},"boundary_conditions":["ax","h"]+(["out"] if out else []),"loads":["shrink"]+([] if out else ["pull"])})]
    pick={y:(min((l for l,q in m.x.items() if abs(q[0]-d/2)<1e-9 and abs(q[1]+y)<1e-6)),max((l for l,q in m.x.items() if abs(q[0]-d/2)<1e-9 and abs(q[1]+y)<1e-6))) for y in HOLES}
    return m,pick
MEASURED={40:('3.4 to 3.9','0','0'),60:('9.8 to 10.8','2.9 to 4.6','0'),80:('13.4 to 17.7','4.9 to 10.2','1.3'),100:('17.7 to 20.2','8.2 to 11.7','2.2'),120:('19.8','10.0','-')}
if __name__=='__main__':
    H=float(sys.argv[1]) if len(sys.argv)>1 else 1.
    for mu in (.17,.2,.22):
        m,pick=model(mu,H); L=[l for y in HOLES for l in pick[y]]
        r=run(m.c+[("solve.nonlinear",{"step":"Fit"}),("solve.nonlinear",{"step":"Pull"})]+[("solve.probe",{"step":"Pull","nodes":L,"frame":k}) for k in range(13)]); a,b=r[-15],r[-14]
        print('friction %.2f, elements %.2f mm at the ends: mean pressure of the fit %.1f MPa%s'%(mu,H,a['contacts'][0]['normal_force']/(math.pi*d*LE),' '.join([' | says:']+b['warnings']) if b['warnings'] else '')); zero=None
        for f in r[-13:]:
            n={q['node']:q['displacement'][1] for q in f['nodes']}; s=[(n[pick[y][0]]-n[pick[y][1]])*1000 for y in HOLES]; zero=zero or s; P=round(f['load_factor']*120)
            if P in MEASURED: print('  %3d kN: slip in um at 20, 40, 60, 80 mm: %s   measured %s'%(P,'  '.join('%5.1f'%(x-z) for x,z in zip(s,zero)),' | '.join(MEASURED[P])))
        m,_=model(mu,H,inc=.02,out=.4); r=run(m.c+[("solve.nonlinear",{"step":"Fit"}),("solve.nonlinear",{"step":"Pull"})]+[("results.reactions",{"step":"Pull","sets":["pulled"],"frame":k}) for k in range(0,51,2)])
        F=[q['sets'][0]['force'][1]/1e3 for q in r[-26:]]; print('  pulled out steadily: largest force %.0f kN, at the end of 0.4 mm %.0f kN; by hand (Lame, all of it slipping) %.0f kN; measured 180 kN'%(max(F),F[-1],mu*lame(d,D,dl,E)[0]*math.pi*d*LE/1e3))
