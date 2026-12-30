"""steps.json -> the same steps in the app's words: tab, button, field names from the command list"""
import json,sys
C={x['id']:x for x in (lambda d:d if isinstance(d,list) else d['commands'])(json.load(open(sys.argv[2])))}
WHERE={"mesh.node.add":"Mesh workspace, Mesh tab, **Add Node**","mesh.member.create":"Mesh tab, **Straight Member**","mesh.block":"Mesh tab, Volume menu, **Mesh Block**","model.set.create":"Geometry tab, **Set**","model.material.create":"Model workspace, Materials tab, **Material**","model.section.create":"Materials tab, **Section**","model.spring.create":"Interactions tab, **Spring**","model.boundary_condition.create":"Loads & BCs tab, **Support**","model.load.create":"Loads & BCs tab, **Load**","model.step.create":"Steps tab, **Step**","solve.static":"Steps tab, **Solve**","results.reactions":"Results workspace, Evaluate tab, **Reactions**","solve.probe":"Evaluate tab, **Probe**","model.units":"Tools tab, **Units**","mesh.node.merge":"Mesh workspace, Mesh tab, Edit group, **Merge**","interaction.contact.pair":"Interactions tab, Contact group, **Pair**","solve.buckle":"Steps tab, **Solve**","solve.nonlinear":"Steps tab, **Solve**"}
def props(s):
    """the properties of a schema and of the alternatives in it"""
    out=[]
    if 'properties' in s: out.append(s['properties'])
    for k in('oneOf','anyOf','allOf'):
        for a in s.get(k,[]): out+=props(a)
    return out
def alt(s,v):
    """the alternatives of s that fit the type or the keys of v"""
    r=[]
    for k in('oneOf','anyOf','allOf'):
        for a in s.get(k,[]):
            t=a.get('properties',{}).get('type',{}).get('const')
            if t is not None and isinstance(v,dict) and t!=v.get('type'): continue
            r.append(a); r+=alt(a,v)
    return r
WORDS={'beam2':'Beam','static':'Static, linear','nonlinear_static':'Static, nonlinear','i':'I section','x':'X','y':'Y'}
def num(v):
    if not isinstance(v,(int,float)) or isinstance(v,bool): return WORDS.get(v,str(v))
    if v==int(v) and abs(v)>=1000: return '{:,}'.format(int(v)).replace(',','') if abs(v)<1e10 else '%g'%v
    return '%g'%v if float('%g'%v)==v else repr(v)
def runs(l):
    out=[]; 
    for x in l:
        if out and out[-1][1]==x-1: out[-1][1]=x
        else: out.append([x,x])
    return ', '.join('%d'%a if a==b else '%d-%d'%(a,b) for a,b in out)
def show(s,v):
    out=[]; alts=[s]+alt(s,v)
    for k,x in v.items():
        f=next((a['properties'][k] for a in alts if k in a.get('properties',{})),None); t=(f or {}).get('title') or {'type':'Type','dof':'DOF','set':'Set','name':'Name','kind':'Kind'}.get(k,k)
        if k=='type':
            a=next((a for a in alts if a.get('properties',{}).get('type',{}).get('const')==x),{}); out.append('Type **%s**'%(a.get('title') or WORDS.get(x) or x.replace('_',' ').capitalize())); continue
        if x is None: continue
        if isinstance(x,dict):
            out.append(('%s: '%t if set(x)-{'set','dof'} else '')+'; '.join(show(f or {},x))); continue
        if isinstance(x,list):
            if x and isinstance(x[0],list): out.append('%s %s'%(t,', '.join('(%s)'%', '.join(num(c) for c in p) for p in x)))
            elif x and isinstance(x[0],dict): out.append('%s: %s'%(t,'; '.join((r.get('body','')+' '+r.get('edge',r.get('face','')) if 'body' in r else 'corners %s to %s%s%s'%(*r['corners'],', arc about (%s)'%', '.join(num(c) for c in r['arc']['center']) if 'arc' in r else '',', named %s'%r['name'] if 'name' in r else '')) for r in x)))
            elif x and all(isinstance(c,int) and not isinstance(c,bool) for c in x) and k in('nodes','elements'): out.append('%s, Ids: %s'%({'nodes':'Nodes','elements':'Elements'}[k],runs(x)))
            else: out.append('%s %s'%(t,'(%s)'%', '.join('empty' if c is None else num(c) for c in x) if not x or not isinstance(x[0],str) else ', '.join(x)))
            continue
        out.append('%s **%s**'%(t,num(x)))
    return out
last=None; n=0; rows=[]
for s in json.load(open(sys.argv[1])):
    i,p=s['command'],s['params']; t='; '.join(show(C[i].get('schema',{}),p))
    if i==last: rows[-1][1].append(t)
    else: rows.append([WHERE[i],[t]]); last=i
import re
MM,IN='**mm, t, s, N, MPa, °C**. The app starts with it','**in, lbf·s²/in, s, lbf, psi, °F**'
def words(s):
    """the names in the app where they are not those of the command"""
    s=s.replace('Tools tab, **Units**: Unit system **mm-t-s-N-MPa**','Tools tab, **More**, **Units**: Unit system '+MM).replace('Tools tab, **Units**: Unit system **in-lbf-s-psi**','Tools tab, **More**, **Units**: Unit system '+IN)
    s=s.replace('Materials tab, **Material**','Materials tab, **Material**, **Custom**').replace('Type **I section**','Type **I-beam**').replace('Edit group, **Merge**:','Edit menu, **Merge Nodes**:').replace('Distribution **total**','Distribution **Total**')
    s=re.sub(r'(; )(Thermal|Plasticity): ',r'\1**+ Add behaviour**, \2: ',s)
    return re.sub(r'Steps tab, \*\*Solve\*\*: Step \*\*\w+\*\*$','Steps tab, **Solve**. It runs at once',s)
for w,t in rows:
    n+=1; print(words('%d. %s: %s'%(n,w,t[0]) if len(t)==1 else '%d. %s, %d times:\n'%(n,w,len(t))+'\n'.join('   - '+x for x in t)))
