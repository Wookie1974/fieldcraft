"""Chains with friction at the default settings: two tools side by side."""
import sys,os,json,math; import fuzz; from concurrent.futures import ThreadPoolExecutor as T
def one(s):
    c,steps,_,info=fuzz.make(s,joint='friction',nlgeom=False)
    for x in steps:
        for k in ('tolerances','max_iterations','initial_increment','max_increment'): x[1]['procedure'].pop(k,None)
    a=fuzz.solve(c,steps,steps[-1][1]['name'])
    if isinstance(a,str): return s,[a[:150],info['kind']]
    k=a[-3]['contacts'][0]; d=[x[:120] for x in a[-3]['warnings'] if 'differ' in x]; f=k['force']; n=abs(k['normal_force']); u=max(abs(v) for q in a[-2]['nodes'] for v in q['displacement']); return s,[n,math.hypot(f[0],f[1])/max(n,1e-30),u,d]
if __name__=='__main__':
    lo,hi=map(int,sys.argv[1:3])
    with T(5) as ex: json.dump(dict(ex.map(one,range(lo,hi))),open(sys.argv[3],'w'))
