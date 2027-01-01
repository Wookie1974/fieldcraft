"""tube.py against printed examples, and against a few lines of the SCI tables: every number of the book beside ours."""
from tube import *
bad=0; count=0
def row(what,ours,book,tol=.013):
    global bad,count; d=ours/book-1; count+=1; bad+=abs(d)>tol; print('   %-42s book %9.4g  here %9.4g  %+.1f %%%s'%(what,book,ours,100*d,'  <--' if abs(d)>tol else ''))
def rows(r,L):
    for x in L: row(x[0],r[x[1]],x[2],*x[3:])
def p374():
    print('SCI P374, example 2: column 200 x 200 x 6.3, hot finished, S355, 920 kN, 6 m'); s=Tube(200,200,6.3); r=check(s,355.,920e3,Ly=6000,Lz=6000); rows(r,[('class','klass',2),('strength, N','Npl',1718e3),('slenderness','ly',1.00,.02),('reduction','xy',.67),('N, buckling','NbyR',1151e3,.02),('use','use',.80,.02)])
    print('SCI P374, examples 3 and 4: beam 250 x 150 x 16, 182 kNm, 83 kN, 5 m'); s=Tube(250,150,16); r=check(s,355.,My=182e6,Vz=83e3,Lz=5000,tip=True,psi=.74); rows(r,[('class','klass',1),('shear','Vplz',1473e3),('moment','Mpy',322e6)]); row('M critical without the factor for its shape',r['Mcr']/C1(.74),5500e6/1.127,.02); row('use',r['strength'],.57)
    print('SCI P374, example 5: 150 x 150 x 6.3, 600 kN, 20 and 5 kNm, 3.5 m'); s=Tube(150,150,6.3); r=check(s,355.,600e3,20e6,5e6,Ly=3500,Lz=3500,psi=0.,psiz=0.)
    rows(r,[('class','klass',1),('N','Npl',1271e3),('M','Mpy',68e6),('M beside N','MNy',47e6),('exponent','alpha',2.21),('strength','strength',.47,.02),('slenderness','ly',.79),('reduction','xy',.81),('k_yy','kyy',.81),('k_zy','kzy',.49,.02),('in plane (6.61)','in plane (6.61)',.86),('sideways (6.62)','sideways (6.62)',.79)]); row('strength, both moments alone',(20e6/r['MNy'])**r['alpha']+(5e6/r['MNz'])**r['alpha'],.16,.04)
    print('SCI P374, example 6: chord 150 x 150 x 5, 525 kN, 10.1 kNm, held every 1.8 m'); s=Tube(150,150,5); r=check(s,355.,525e3,10.1e6,Vz=11.2e3,Ly=3600,Lz=1800,Cmy=.8)
    rows(r,[('N','Npl',1019e3),('shear','Vplz',294e3),('M','Mpy',55e6),('M beside N','MNy',35e6),('slenderness in plane','ly',.80),('reduction in plane','xy',.80),('slenderness sideways','lz',.40),('reduction sideways','xz',.95),('k_yy','kyy',1.11),('k_zy','kzy',.67),('in plane (6.61)','in plane (6.61)',.85),('sideways (6.62)','sideways (6.62)',.67)])
    print('SCI P374, example 7: column 150 x 150 x 5, 3.5 m (the book goes a short way, so only the parts)'); rows(check(s,355.,470e3,Ly=3500,Lz=3500),[('slenderness','ly',.78),('reduction','xy',.80,.02),('N, buckling','NbyR',815e3,.02)])
def p385():
    print('SCI P385, example 5: beam 300 x 100 x 8, 37.2 kNm, torque 3.07 kNm'); s=Tube(300,100,8); r=check(s,355.,My=37.2e6,Vz=30e3,T=3.07e6); rows(r,[('torsion constant / 1e4','TR',79e6)][1:]+[('M','Mpy',194e6),('torque','TR',79e6),('shear stress from it','tau_t',7.9),('shear','Vplz',934e3),('shear beside the torque','VTz',898e3)]); row('torsion constant',s.It,3070e4); row('torsion modulus',s.Wt,387e3)
def ferpinta():
    print('Ferpinta, example 1: 80 x 80 x 5, cold formed, S355, 195 kN, 3 m'); s=Tube(80,80,5,cold=True); r=check(s,355.,195e3,Ly=3000,Lz=3000); rows(r,[('N','Npl',509.8e3),('slenderness','ly',1.30),('reduction','xy',.39),('N, buckling','NbyR',198.7e3)])
    print('Ferpinta, example 2: 100 x 40 x 6, cold formed, 10 kNm, 5 kN'); s=Tube(100,40,6,cold=True); r=check(s,355.,My=10e6,Vz=5e3); rows(r,[('M','Mpy',14.65e6),('shear','Vplz',211.3e3)]); row('reduction, tipping, at 0.498',chi(.498,CURVE['d']),.78)
    print('Ferpinta, example 3: 200 x 100 x 5, cold formed, 90 kN, 27.5 kNm, 10 m and 5 m'); s=Tube(200,100,5,cold=True); r=check(s,355.,90e3,27.5e6,Vz=2.7e3,Ly=10000,Lz=5000,Cmy=.95,tip=True,psi=.5)
    rows(r,[('M','Mpy',64.39e6),('shear','Vplz',387.5e3),('slenderness in plane','ly',1.82),('reduction in plane','xy',.23),('N in plane','NbyR',230.8e3),('slenderness sideways','lz',1.56),('reduction sideways','xz',.29,.02),('N sideways','NbzR',296.9e3),('M critical','Mcr',824.3e6,.02),('reduction, tipping','xl',.939),('k_yy','kyy',1.246),('in plane (6.61)','in plane (6.61)',.957)])
    print('Ferpinta, example 4: round 273 x 4, S355. Its walls are too thin; the book goes another way for them'); 
    try: check(Tube(273,None,4,cold=True),355.,500e3,Ly=8000,Lz=8000); row('refused',0,1)
    except AssertionError as e: print('   refused here: %s'%e); row('reduction at 1.10, curve c',chi(1.10,CURVE['c']),.48)
def round_tubes():
    print('SCI P363, a few lines of its tables for round tubes, S355')
    for d,t,cold,Np,M,V,(n,MN),(L,Nb) in ((139.7,5.,0,753e3,32.2e6,None,(.4,25.4e6),(4000,450e3)),(193.7,10.,0,2050e3,None,None,(0,0),(6000,1080e3)),(168.3,5.,0,912e3,47.2e6,None,(.5,32.7e6),(5000,524e3)),(76.1,4.,0,None,7.38e6,118e3,(0,0),(0,0)),(88.9,5.,0,None,12.5e6,172e3,(0,0),(0,0))):
        s=Tube(d,None,t,cold=bool(cold)); r=check(s,355.,Ly=L,Lz=L) if L else check(s,355.); w='%g x %g: '%(d,t); Np and row(w+'N',r['Npl'],Np); M and row(w+'M',r['Mpy'],M); V and row(w+'shear',r['Vplz'],V); n and row(w+'M beside %g of N'%n,check(s,355.,n*r['Npl'],1.)['MNy'],MN); Nb and row(w+'N, %g m'%(L/1e3),r['NbyR'],Nb)
    s=Tube(273.,None,10.); row('273 x 10: torsion constant',s.It,14300e4); row('273 x 10: torsion modulus',s.Wt,1050e3)
if __name__=='__main__': p374(); p385(); ferpinta(); round_tubes(); print('%d numbers; further off than the book rounds (1.3 %%, or 2 to 4 %% where it gives two digits): %d'%(count,bad))
