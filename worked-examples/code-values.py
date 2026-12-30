"""How much does each value from a design code matter? Changes one value by 10 and 20 % in the source of a hand calculation and prints the use again."""
import os,sys,math
HERE=os.path.dirname(os.path.abspath(__file__))
def load(job,old=None,new=None):
    s=open(os.path.join(HERE,job,'hand.py')).read()
    if old is not None:
        assert s.count(old)==1,(job,old,s.count(old)); s=s.replace(old,new)
    m={'__name__':'hand'}; exec(compile(s,job,'exec'),m); return m
def row(job,name,old,fmt,value,use,limit=1.):
    vals=[value*f for f in (.8,.9,1.,1.1,1.2)]; u=[use(load(job,old,fmt%v)) for v in vals]; ok=[x<=limit for x in u]
    flip='%s'%('no' if len(set(ok))==1 else 'YES, within 10 %' if len(set(ok[1:4]))>1 else 'YES, between 10 and 20 %')
    print('%-44s'%name,' '.join('%6.2f'%x for x in u),'  flips:',flip)
print('%-44s'%'use when the value is times','   0.8    0.9    1.0    1.1    1.2')
b=lambda k,f='weld':(lambda m:m[f]()[k])
print('bracket'); J='job-bracket'
row(J,'tensile strength 490, flange weld','FY,FU=355.,490.','FY,FU=355.,%r',490.,b('use_flange'))
row(J,'beta_w 0.9, flange weld','lim=FU/.9/GM2','lim=FU/%r/GM2',.9,b('use_flange'))
row(J,'gamma M2 1.25, flange weld','GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,1.25,1.35','GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,%r,1.35',1.25,b('use_flange'))
row(J,'load factor 1.5, flange weld','GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,1.25,1.35','GQ,GG,GM0,GM2,GMF=%r,1.35,1.0,1.25,1.35',1.5,b('use_flange'))
row(J,'category 36, weld root','root=36/GMF','root=%r/GMF',36.,b('use_root','fatigue'))
row(J,'category 80, weld toe','toe=80/GMF','toe=%r/GMF',80.,b('use_toe','fatigue'))
row(J,'gamma Mf 1.35, weld root','GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,1.25,1.35','GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,1.25,%r',1.35,b('use_root','fatigue'))
row(J,'gamma Mf 1.35, weld toe','GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,1.25,1.35','GQ,GG,GM0,GM2,GMF=1.5,1.35,1.0,1.25,%r',1.35,b('use_toe','fatigue'))
row(J,'yield 355, arm','FY,FU=355.,490.','FY,FU=%r,490.',355.,b('use_LC2','member'))
print('shaft (asked safety / safety)'); J='job-shaft'
left=lambda m:1.5/m['shoulder'](m['XL']-m['R'],True)['n_fatigue']; right=lambda m:1.5/m['shoulder'](m['XR']+m['R'],False)['n_fatigue']; yl=lambda m:1.5/m['shoulder'](m['XL']-m['R'],True)['n_yield']
row(J,'tensile 630, left shoulder','FY,FU=370.,630.','FY,FU=370.,%r',630.,left)
row(J,'tensile 630, right shoulder','FY,FU=370.,630.','FY,FU=370.,%r',630.,right)
row(J,'endurance ratio 0.5, left','SE=.5*FU','SE=%r*FU',.5,left)
row(J,'surface factor 4.51, left','FU*4.51*','FU*%r*',4.51,left)
row(J,'size factor 1.24, left','*1.24*','*%r*',1.24,left)
row(J,'surface or size, right','*1.24*','*%r*',1.24,right)
row(J,'yield 370, left','FY,FU=370.,630.','FY,FU=%r,630.',370.,yl)
big=lambda f:(lambda m:f(m))
s=open(os.path.join(HERE,J,'hand.py')).read()
for f in (.8,1.):
    t=s.replace('D1,D2,R,XL,XR=48.,58.,2.4','D1,D2,R,XL,XR=53.,64.,2.4').replace('SE=.5*FU','SE=%r*FU'%(.5*f)); m={'__name__':'hand'}; exec(t,m); print('   with 53 and 64 mm, endurance times %.1f: use left %.2f, right %.2f'%(f,left(m),right(m)))
print('platform'); J='job-platform'
def col(k,big=False):
    return lambda m:max(m['column']()[d][k] for d in 'xy')
S,B=col('use_strength'),col('use_buckling')
row(J,'yield 235, column strength','FY=235.','FY=%r',235.,S); row(J,'yield 235, column buckling','FY=235.','FY=%r',235.,B)
row(J,'imperfection 0.49 (curve c)','al=.49','al=%r',.49,B); row(J,'interaction factor 0.9','mu=.9*','mu=%r*',.9,B)
row(J,'frame leaning 1/200','lean=lambda h:1/200*','lean=lambda h:%r/200*',1.,B)
row(J,'load factor 1.5','GG,GQ=1.35,1.5','GG,GQ=1.35,%r',1.5,B); row(J,'load factor 1.5, strength','GG,GQ=1.35,1.5','GG,GQ=1.35,%r',1.5,S)
row(J,'load factor 1.35','GG,GQ=1.35,1.5','GG,GQ=%r,1.5',1.35,B)
s=open(os.path.join(HERE,J,'hand.py')).read()
for f in (1.,.8):
    m={'__name__':'hand'}; exec(s.replace('CB,CT=80.,4.','CB,CT=100.,4.').replace('FY=235.','FY=%r'%(235*f)),m); print('   with 100 mm columns, yield times %.1f: strength %.2f buckling %.2f'%(f,S(m),B(m)))
print('hanger')
FY,W,TF,NN=310.,90.,9.6,30.; MP=W*TF**2/4*FY/1e3; m0=4*MP/69; print('   plastic moment %.0f kN mm; m from the 69 kN %.1f mm; prying at most %.1f kN per bolt, so at most %.1f kN per bolt at 60 kN'%(MP,m0,MP/NN,30+MP/NN))
print('   bolt 0.9 fub As = %.0f kN, with 1.25: %.0f kN'%(.9*157,.9*157/1.25))
for mu in (.3,.27,.24,.2): print('   friction %.2f: Coulomb %.1f, with 1.25 %.1f, code (0.8 of the pull, 1.25) %.1f kN for 30'%(mu,mu*160,mu*160/1.25,mu*(220-.8*60)/1.25))
print('lug'); J='job-lug'; F='T,HALF,D,D0,FY,FU,E,NU=20.,62.,35.,40.,345.'
G='T,HALF,D,D0,FY,FU,E,NU=20.,62.,35.,40.,%r'
row(J,'yield 345, pressure, hole 36.5',F,G,345.,lambda m:m['code'](m['SER'],36.5)/2.5/m['FY'])
row(J,'yield 345, pressure, hole 40',F,G,345.,lambda m:m['code'](m['SER'],40.)/2.5/m['FY'])
row(J,'yield 345, steel behind the pin, hole 40',F,G,345.,lambda m:(m['ED']*1e3/(2*m['T']*m['FY'])+80/3)/42)
row(J,'yield 345, steel behind the pin, hole 36.5',F,G,345.,lambda m:(m['ED']*1e3/(2*m['T']*m['FY'])+73/3)/43.75)
row(J,'yield 345, bearing',F,G,345.,lambda m:m['ED']/(1.5*20*35*m['FY']/1e3))
row(J,'yield 345, bearing of a removable pin',F,G,345.,lambda m:m['SER']/(.6*20*35*m['FY']/1e3))
for f in (.8,.9,1.,1.1,1.2): print('   behind the pin, the 2/3 of the hole times %.1f: hole 40 %.2f, hole 36.5 %.2f'%(f,(191.3e3/(2*20*345)+f*80/3)/42,(191.3e3/(2*20*345)+f*73/3)/43.75))
print('tank: needed over reached');
for f in (.8,.9,1.,1.1,1.2): print('   factor for dents 0.5 times %.1f: needed %.2f, without ring %.2f, with ring %.2f; wind times %.1f: %.2f, %.2f'%(f,3.3/f,3.3/f/3.1,3.3/f/5.9,f,3.3/3.1*f,3.3/5.9*f))
print('hot arm: stress / yield 355, the worst cases, times 0.8 to 1.2'); 
for n,v in (('insulated, tank grows up',448),('insulated, ends fixed',309),('bare, tank grows up',247),('sliding end',106)): print('   %-26s'%n,' '.join('%.2f'%(v/355*f) for f in (.8,.9,1.,1.1,1.2)))
