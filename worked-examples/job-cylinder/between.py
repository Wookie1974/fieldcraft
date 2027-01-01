"""Needs a build of claude/fatigue-between. Step 3 once more, with the command `results.fatigue.between` of our branch claude/fatigue-between, beside the sum by hand of life.py."""
from life import *
import overload
MAT=[("model.material.strength",{"name":"S355","yield":FY,"ultimate":FU}),("model.material.fatigue",{"name":"S355","fatigue":{"curve":{"type":"table","points":[{"cycles":1e3,"amplitude":.9*FU},{"cycles":1e6,"amplitude":SE}]},"endurance_limit":SE}})]
def work(top,path,m):
    """the solve of overload.py with the two strengths in front of it"""
    keep=overload.base; overload.base=lambda *a: keep(*a)+MAT
    try: return solve(8,top,path,extra=[("results.fatigue.between",{"step":"Over","frame":15,"other_frame":20,"set":"fillet","measure":m,"mean_stress":"goodman","cycles":2e6})])[-1]
    finally: overload.base=keep
if __name__=='__main__':
    for p in (35,50):
        for over in (0,75,90):
            top=max(p,over); f=p/top; path=[[0,0],[.25,1],[.5,0],[.75,f],[1,0]] if over else [[0,0],[.25,f],[.5,0],[.75,f],[1,0]]
            h=cycle(8,p,over); print('0 to %d MPa after %d: by hand amplitude %.1f mean %.1f use %.3f'%(p,over,*h[1:3],h[0]))
            for m in ("max_abs_principal","signed_von_mises"):
                q=work(top,path,m); s=q['min_safety_factor']; l=q['min_life']
                print('   %-18s amplitude %.1f mean %.1f use %.3f life %s %s'%(m,s['stress_amplitude'],s['mean_stress'],1/s['value'],'%.3g'%l['life'] if l else 'no limit',[w[:110] for w in q['warnings']]))
