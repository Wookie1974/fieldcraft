"""Runs a script with fieldcraft-cli (FC) and returns every step's reply, or the error of the step that failed"""
import json,subprocess,os,tempfile
FC=os.environ.get('FC','fieldcraft-cli')
S=os.path.dirname(os.path.abspath(__file__))
def run(cmds,show_from=999,cut=1500):
    f=tempfile.mktemp(suffix='.json')
    json.dump([{"command":c,"params":p} for c,p in cmds],open(f,'w'))
    x=subprocess.run([FC,'run',f,'--results'],capture_output=True,text=True); os.remove(f)
    r,_=json.JSONDecoder().raw_decode(x.stdout) if x.stdout.strip() else ({'error':x.stderr[-500:],'results':[]},0)
    err=None
    if isinstance(r,dict): err=r.get('error'); r=r['results']
    for i,y in enumerate(r[show_from:],show_from): print(i,json.dumps(y)[:cut])
    return r,err
