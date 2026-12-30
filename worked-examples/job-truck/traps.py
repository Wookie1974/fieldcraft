"""Results that look finished but are not: each row changes one thing against the first."""
from job import *
def one(l,q2={},modes=20,**k):
    def more(b,q): b.reg=surf(b); return [("solve.psd",{**q,"nodes":b.reg[1],**q2})]
    b,s,f,p,M,phi,x=run1(more,modes=modes,**k); q=x[0]; d,a=modal(M,phi)
    print('%-46s f %.1f Hz, input %.4g g, stress %.4g rms, moves %.3g, box %.2f mm %.2f g, mass %.0f %%'%(l,M[0]['frequency'],q['input_rms_acceleration']/G,max(n['von_mises_1sigma'] for n in q['nodes']),q['max_displacement_1sigma']['value'],d,a,f['cumulative_mass_fraction'][2]),q['warnings'],f['warnings'],p['warnings'],flush=True)
one('right')
one('table typed without its unit',{"psd":MIL})
one('one mode',modes=1); one('box without its own inertia',inertia=False)
one('box centre on the shelf',cg=0.)
one('box forgotten',mass=0)
one('damping 1 %',{"damping":.01}); one('damping 5 %',{"damping":.05})
one('table from 40 Hz only',{"psd":psd([[40,.015],[500,.00015]])})
