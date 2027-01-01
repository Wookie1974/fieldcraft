"""Exact cases for a tightened bolt (#882, #2294). `FC=path/to/fieldcraft-cli python3 bolt_cases.py`. AI-assisted.
Half of a joint, cut at its middle. Bolts and sleeve are straight bars (Poisson's ratio 0). A stiff head, guided so that it does not turn, is one piece with the bolts and rests on the sleeve in contact. So every force is known by hand.
In the cases with two bolts the second one is there from the start and is pressed while the first is tightened. In a shop its nut is still loose: then the first step ends with 20 (or 24) kN, 0 and -20 (-24). A section held at force 0 must give that. The end is the same both ways.
FieldCraft cannot tighten a bolt yet. Here each shank is cooled, and shrinks along its length only: by d, if it were free. A pretension section has to give the same forces with an adjustment of d, or the same d with the force."""
import os,sys; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; import fc
L,E,AL=50.,200000.,1e-5                                                     # half the grip, mm; MPa; 1/K
def joint(kind,bolts,sleeves,steps):
    """bolts, sleeves: {name: (x from, x to, width)}. steps: [({bolt: d}, pull on the head)]. Returns the force in each bar after each step."""
    c=[("model.units",{"system":"mm-t-s-N-MPa","temperature":"°C"})]; cuts=sorted({x for b in (*bolts.values(),*sleeves.values()) for x in b[:2]}); w=max(b[2] for b in (*bolts.values(),*sleeves.values())); bars={**bolts,**sleeves}
    def box(b,x0,x1,z0,z1,y,n,f,own=False): c.append(("mesh.block",{"body":b,"kind":kind,"corners":[[x,v,z] for z in (z0,z1) for x,v in ((x0,0),(x1,0),(x1,y),(x0,y))],"divisions":[2,2,n],"faces":f,**({"merge":0} if own else {})}))
    for b,(x0,x1,y) in bolts.items(): box(b,x0,x1,0,L,y,3,{"1":"low","2":"top"})
    heads=['H%d'%i for i in range(len(cuts)-1)]
    for h,x0,x1 in zip(heads,cuts,cuts[1:]): box(h,x0,x1,L,L+10,w,1,{"1":"under","2":"over"})
    for b,(x0,x1,y) in sleeves.items(): box(b,x0,x1,0,L,y,3,{"1":"low","2":"top"},True)
    S=lambda n,g: c.append(("model.set.create",{"name":n,"geometry":g}))
    for b in bars: S(b,[{"body":b}]); S(b+'-low',[{"body":b,"face":"low"}])
    S('bars',[{"body":b} for b in bars]); S('head',[{"body":h} for h in heads]); S('over',[{"body":h,"face":"over"} for h in heads]); S('under',[{"body":h,"face":"under"} for h,a,z in zip(heads,cuts,cuts[1:]) if any(a==s[0] and z==s[1] for s in sleeves.values())]); S('top',[{"body":b,"face":"top"} for b in sleeves]); S('low',[{"body":b,"face":"low"} for b in bars])
    for n,e,s in (('Steel',E,'bars'),('Stiff',E*1e4,'head')): c+=[("model.material.create",{"name":n,"elastic":{"type":"isotropic","young":e,"poisson":0.},"thermal":{"expansion":[0.,0.,AL if n=='Steel' else 0.],"reference_temperature":20.}}),("model.section.create",{"name":n,"set":s,"material":n,"kind":{"type":"solid"}})]
    c+=[("model.reference_point.create",{"name":"P","xyz":[(cuts[0]+cuts[-1])/2,w/2,L+10]}),("model.coupling.create",{"name":"guide","reference_point":"P","set":"over","kind":"kinematic"}),("model.boundary_condition.create",{"name":"guide","type":"displacement","target":{"reference_point":"P"},"values":[0,0,None,0,0,0]}),("model.boundary_condition.create",{"name":"low","type":"fixed","target":{"set":"low"}}),("interaction.contact.pair",{"name":"seat","main":"under","secondary":"top"})]
    for i,(d,pull) in enumerate(steps):
        l=[]
        for b,v in d.items():
            n='%s-%d'%(b,round(v*1e5)); l.append(n)
            if not any(x[1].get('name')==n for x in c): c.append(("model.load.create",{"name":n,"type":"temperature","target":{"set":b},"value":20-v/L/AL}))
        if pull: l.append('pull-%d'%i); c.append(("model.load.create",{"name":l[-1],"type":"force","target":{"reference_point":"P"},"vector":[0,0,pull]}))
        c.append(("model.step.create",{"name":"Step-%d"%i,"procedure":{"type":"nonlinear_static","nonlinear_geometry":False,**({"continues_from":"Step-%d"%(i-1)} if i else {})},"boundary_conditions":["guide","low"],"loads":l}))
    k=len(c)
    for i in range(len(steps)): c+=[("solve.nonlinear",{"step":"Step-%d"%i}),("results.reactions",{"step":"Step-%d"%i,"sets":[b+'-low' for b in bars]})]
    q=fc.run(c)[k:]; return [[-s['force'][2] for s in q[2*i+1]['sets']] for i in range(len(steps))]
ONE=dict(bolts={'B':(25,35,10)},sleeves={'S1':(0,20,10),'S2':(40,60,10)})     # 100 and 400 mm2: over the whole grip of 100 mm 200 and 800 kN/mm
TWO=dict(bolts={'Left':(0,10,10),'Right':(60,70,10)},sleeves={'S':(15,55,10)})  # the same stiffnesses, two bolts (#2294)
CASES=[('one bolt: tightened to 20 kN (d = 0.0625), pulled with 10, 24 and 30 kN; opens at 25',ONE,[({'B':.0625},0),({'B':.0625},1e4),({'B':.0625},2.4e4),({'B':.0625},3e4)],[[20,-20],[22,-12],[24.8,-.8],[30,0]]),
       ('two bolts: left (d = 0.0625), then right to 20 kN (d = 0.0725)',TWO,[({'Left':.0625},0),({'Left':.0625,'Right':.0725},0)],[[20.833,-4.167,-16.667],[16,20,-36]]),
       ('the other way round',TWO,[({'Right':.0625},0),({'Left':.0725,'Right':.0625},0)],[[-4.167,20.833,-16.667],[20,16,-36]]),
       ('both together to 20 kN (d = 0.075)',TWO,[({'Left':.075,'Right':.075},0)],[[20,20,-40]]),
       ('left (d = 0.075), then right to 20 kN (d = 0.075)',TWO,[({'Left':.075},0),({'Left':.075,'Right':.075},0)],[[25,-5,-20],[20,20,-40]])]
if __name__=='__main__':
    for kind in sys.argv[1:] or ['hex8','hex20','tet10']:
        for n,g,s,want in CASES:
            try: got=joint(kind,**g,steps=s)
            except SystemExit as e: print(kind,n,'\n   ',str(e).split(chr(10))[0]); continue
            got=[[*r[:len(g['bolts'])],sum(r[len(g['bolts']):])] for r in got]; d=max(abs(a/1e3-b) for x,y in zip(got,want) for a,b in zip(x,y)); print('%-6s %s\n       bolts, sleeve in kN: %s; by hand %s; off by at most %.4f kN'%(kind,n,' | '.join(', '.join('%.3f'%(v/1e3) for v in r) for r in got),want,d),flush=True)
