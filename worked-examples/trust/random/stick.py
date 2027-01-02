"""Does a contact with large movements stick at the program's own limits? 200 random joints, half with friction, limits left as they are"""
import sys,os,json,re,collections; sys.path[:0]=[os.path.dirname(os.path.abspath(__file__))]; sys.argv=sys.argv[:1]; import fuzz; from concurrent.futures import ThreadPoolExecutor as T
def one(s):
    c,steps,_,info=fuzz.make(s,joint='friction' if s%2 else 'contact',nlgeom=True)
    for x in steps:
        for k in ('tolerances','max_iterations','initial_increment','max_increment'): x[1]['procedure'].pop(k,None)
    try: r=fuzz.run(c+steps+[("solve.nonlinear",{"step":x[1]['name']}) for x in steps],timeout=120)
    except SystemExit as e: return s,'refused',' '.join(str(e).split())[:420],info['kind']
    except Exception as e: return s,'timeout',type(e).__name__,info['kind']
    cb=[i['cutback'] for q in r if isinstance(q,dict) for i in q.get('increments',[]) if i.get('cutback')]
    low=[q for q in (min((t['force'] for t in i['iterations']),default=1) for z in r if isinstance(z,dict) for i in z.get('increments',[]) if i.get('cutback'))]
    return s,'ok' if not cb else 'ok after a cut',(cb[:2],low[:3]),info['kind']
if __name__=='__main__':
    with T(4) as ex: V=list(ex.map(one,range(5000,5200)))
    print(collections.Counter(v[1] for v in V)); print(collections.Counter(re.sub(r'[\d.e-]+','#',v[2])[:130] if v[1]=='refused' else v[1] for v in V).most_common(12))
    for v in V:
        if v[1] in('refused','ok after a cut','timeout'): print(v[0],v[3],v[1],str(v[2])[:330])
