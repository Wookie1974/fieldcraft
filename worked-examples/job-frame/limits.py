"""The same job with the prototype of our fork branch claude/load-case-tools: limits, the forbidden range of frequencies and the foot forces come from FieldCraft."""
from model import *; import json
f=Frame(int(sys.argv[1]) if len(sys.argv)>1 else 8); tab=table()
for nm,_,g,F,m in tab: f.case(nm,g,F,m)
f.c.append(("model.step.create",{"name":"Modes","procedure":{"type":"frequency","modes":6},"boundary_conditions":list(f.feet)}))
near=lambda x,z:any(abs(x-q)<C+T+1e-6 for q in FEET) and z<-C+T+1e-6
f.c.append(("model.set.create",{"name":"judged","nodes":[i+1 for i,p in enumerate(f.m.xyz) if not near(p[0],p[2])]}))     # without the edges of the held feet
lim=lambda name,q,bound,limit,**k:("model.requirement.create",{"name":name,"quantity":q,"bound":bound,"limit":limit,**k})
top=lambda fld,s=None:{"type":"field","field":fld,"take":"max",**({"set":s} if s else {})}
f.c+=[lim("Strength",top("von_mises","judged"),"max","235 MPa",source="S235, factors in the load cases"),
      lim("Movement",top("displacement"),"max","0.5 mm",steps=["Service"],source="our own"),
      lim("Resonance",{"type":"frequency_distance","from":RPM/60},"min",.2*RPM/60,source="20 % from the running speed")]
r=f.solve([("solve.static",{"step":n}) for n in f.steps]+[("solve.frequency",{"step":"Modes"}),("results.requirements",{}),("results.reactions.steps",{"sets":list(f.feet)})])
q,t=r[-2:]; print(q['summary'])
for x in q['rows']: print('%-9s %-7s %-13s %8s of %7.2f %-4s margin %6s %s'%(x['requirement'],x['step'],x['status'],'%.2f'%x['value'] if x['value'] is not None else '-',x['limit'],x['unit'],'%.2f'%x['margin'] if x['margin'] is not None else '-',x.get('reason') or ' '.join(str(x[k]) for k in ('surface','mode') if k in x)))
for e in t['extremes']: print(e['set'],' '.join('%s %.0f (%s) to %.0f (%s)'%(k,e[k]['min']['value'],e[k]['min']['step'],e[k]['max']['value'],e[k]['max']['step']) for k in ('fx','fy','fz')))
print(t['warnings'])
