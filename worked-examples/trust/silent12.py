"""Case 71: a cap wider than the post it is tied onto. The tie's main surface (the post's top) ends inside the
cap's faces, and the moment across it comes out too low (#1843). FC=path/to/fieldcraft-cli python3 silent12.py"""
import sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/..'); sys.dont_write_bytecode=True
from fc import run
def box(body,z0,z1,div,faces,x):
    c=[[-x,-x,z0],[x,-x,z0],[x,x,z0],[-x,x,z0],[-x,-x,z1],[x,-x,z1],[x,x,z1],[-x,x,z1]]
    return ("mesh.block",{"body":body,"kind":"hex20","corners":c,"divisions":div,"faces":faces,"merge":0})
# a post 50 x 50 x 300 mm held at its foot, 2,000 N on its side; statics: -300,000 N mm at the foot
for cap,swap in ((25,False),(30,False),(30,True)):
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),box("A",0,300,[4,4,12],{"1":"bottom","2":"atop","4":"side"},25),box("B",300,308,[6,6,1],{"1":"bbot"},cap),
       ("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":210000,"poisson":0.3}}),
       ("model.set.create",{"name":"all","geometry":[{"body":"A"},{"body":"B"}]}),
       ("model.section.create",{"name":"sec","set":"all","material":"S","kind":{"type":"solid"}}),
       ("model.set.create",{"name":"floor","geometry":[{"body":"A","face":"bottom"}]}),
       ("model.set.create",{"name":"side","geometry":[{"body":"A","face":"side"}]}),
       ("model.set.create",{"name":"post_top","geometry":[{"body":"A","face":"atop"}]}),
       ("model.set.create",{"name":"cap_bottom","geometry":[{"body":"B","face":"bbot"}]}),
       ("interaction.tie",{"name":"glue","main":"cap_bottom" if swap else "post_top","secondary":"post_top" if swap else "cap_bottom"}),
       ("model.boundary_condition.create",{"name":"held","target":{"set":"floor"},"type":"fixed"}),
       ("model.load.create",{"name":"push","type":"force","distribution":"total","target":{"set":"side"},"vector":[2000,0,0]}),
       ("model.step.create",{"name":"Push","procedure":{"type":"static"},"boundary_conditions":["held"],"loads":["push"]}),
       ("solve.static",{"step":"Push"}),("results.reactions",{"step":"Push"})]
    r=run(c); m=r[-1]['total']['moment'][1]
    print('cap half-width',cap,'main','cap' if swap else 'post','foot moment %.0f N mm (statics -300000, %.1f %% short)'%(m,100*(1-m/-300000)),[w[:90] for w in r[-2].get('warnings',[])])
