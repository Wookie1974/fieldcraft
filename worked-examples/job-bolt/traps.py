"""Results that look finished but are not: small models, each solved without an error and (on develop 816c2382) without a word about it."""
from bolt import *
import share
SOFT={"type":"bilinear","yield_stress":250,"hardening_modulus":0}
said=lambda q:[w for w in q['warnings'] if 'expansion' not in w and 'differ by' not in w]
def bar(plastic=None,force_=(0,0,0),n=(20,2,4),**k):
    g=Joint(); g.box('bar',(0,0,0),(100,10,10),n); g.material('S',210000,**({"plastic":plastic} if plastic else {})); g.section('bar','S',formulation={"incompatible_modes":True})
    g.nodes('root','bar',lambda x:near(x[0],0)); g.faces('end','bar',lambda x:near(x[0],100)); g.hold('root','root',(0,0,0)); g.load('F','force','end',list(force_)); g.step('S',['F'],**k); return g.solve('S')
def stack(contact):
    g=Joint(); g.box('low',(0,0,0),(40,40,10),(4,4,2)); g.box('top',(10,10,10),(30,30,20),(3,3,2)); g.material('S',210000); g.section('low','S'); g.section('top','S')
    g.faces('a','low',lambda x:near(x[2],10)); g.faces('b','top',lambda x:near(x[2],10)); g.nodes('base','low',lambda x:near(x[2],0)); g.nodes('lid','top',lambda x:near(x[2],20)); g.hold('base','base',(0,0,0)); g.hold('push','lid',(0,0,-3 if not contact else -.01))
    if contact: g.contact('c','a','b')
    g.step('S',[]); return g.solve('S')
if __name__=='__main__':
    q=bar(None,(10000,0,0),load_path=[[0,0],[.5,1],[1,.4]])['S']; print('1 the load is not all there: 10,000 N entered, load factor at the end',q['load_factor'],', reaction %.0f N'%-q['reaction_total'][0],said(q))
    r=[share.joint(2,0.,(.5,),forget=f) for f in (False,True)]; print('2 the tightening is left out of the second step: bolt %.0f N and plates pressed with %.0f N; left out: %.0f and %.0f N'%tuple(abs(by) for x in r for by in (force(x['P0'],1),force(x['P0'],2))),said(r[1]['P0']))
    q=stack(False)['S']; print('3 no contact between two parts: one is pushed %.0f mm into the other, reaction %.0f N'%(q['max_displacement']['value'],abs(q['reaction_total'][2])),said(q))
    q=bar(SOFT,(0,0,-600),nonlinear_geometry=False)['S']; print('4 a stress no material carries: yields at 250 MPa without hardening, shown %.0f MPa'%q['max_von_mises']['value'],said(q))
    r=bar(SOFT,(0,0,-900),nonlinear_geometry=False); print('5 past the plastic limit (625 to 722 N):',' '.join(r[r.find('error:'):].split())[:170])
