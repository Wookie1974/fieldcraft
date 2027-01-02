"""The stopped joints with other limits, other tools, and topping up the count"""
import os,sys,re; import stick as S; from concurrent.futures import ThreadPoolExecutor as T
fuzz=S.fuzz; B=os.path.expanduser('~/fieldcraft-notes/structures/bin/')
def go(s,change,fc=None):
    c,steps,_,info=fuzz.make(s,joint='friction' if s%2 else 'contact',nlgeom=True)
    for x in steps:
        for k in ('tolerances','max_iterations','initial_increment','max_increment'): x[1]['procedure'].pop(k,None)
        x[1]['procedure'].update(change)
    import json,subprocess,tempfile
    f=tempfile.mktemp('.json'); json.dump([{"command":a,"params":b} for a,b in c+steps+[("solve.nonlinear",{"step":x[1]['name']}) for x in steps]],open(f,'w'))
    try: p=subprocess.run([B+(fc or 'cli-all16'),'run',f,'--results'],capture_output=True,text=True,timeout=150,env=dict(os.environ,RAYON_NUM_THREADS='1',FIELDCRAFT_THREADS='1'))
    except subprocess.TimeoutExpired: return 'timeout'
    os.remove(f)
    if p.returncode==0: return 'ok'
    m=re.search(r'step `(S\d)` stopped at load factor ([\d.]+).*?failed \((.*?)\) and',p.stderr+p.stdout); return ' '.join(m.groups()) if m else ('unsupported' if 'not supported' in p.stderr+p.stdout else (p.stderr+p.stdout)[:200])
V={'as is':({},None),'develop':({},'cli-dev8'),'contact-order':({},'cli-all-ord'),'60 iterations':({'max_iterations':60},None),'displacement 1e-2':({'tolerances':{'force':1e-6,'displacement':1e-2,'energy':1e-3}},None),'force 1e-5, displ 1e-2':({'tolerances':{'force':1e-5,'displacement':1e-2,'energy':1e-2}},None),'max step 0.1':({'max_increment':.1},None)}
if __name__=='__main__':
    with T(5) as ex:
        F={(s,k):ex.submit(go,s,*v) for s in (5016,5070,5092,5178) for k,v in V.items()}
        for (s,k),f in F.items(): print(s,k,'->',f.result(),flush=True)
