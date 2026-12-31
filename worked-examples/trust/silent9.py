"""Case 65 of silent.md: the stress of a bent shelf after an implicit dynamic step. Its own weight put on at once bends it twice as far as the still weight, so the stress must double too. FC=path/to/fieldcraft-cli python3 silent9.py"""
import sys,os; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','job-shock'))
from shelf import *
for nz in (1,2,4):
    m,c,f=shelf(5.,nz=nz); r=run(c+[("model.step.create",{"name":"S","procedure":{"type":"implicit_dynamic","end_time":.0075,"increment":1e-4,"output_interval":.0075},"boundary_conditions":BC,"loads":["push"]}),("solve.implicit_dynamic",{"step":"S"}),("results.contour",{"step":"S","field":"von_mises"}),("solve.probe",{"step":"S","set":"tip","frame":1}),
        ("model.step.create",{"name":"G","procedure":{"type":"static"},"boundary_conditions":BC,"loads":["push"]}),("solve.static",{"step":"G"}),("solve.probe",{"step":"G","set":"tip"})]); os.remove(f)
    a,b=r[-4]['nodes'][0]['displacement'][2],r[-1]['nodes'][0]['displacement'][2]; print('%d elements through the shelf: moves %.2f times as far as in the static step; largest stress shown %.1f MPa, static step %.1f MPa%s'%(nz,a/b,r[-5]['contour']['range']['max']['value'],r[-2]['max_von_mises']['value'],' | says: '+' '.join(r[-6]['warnings']) if r[-6]['warnings'] else ''))
