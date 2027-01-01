"""member.py against printed examples: every number of the book beside ours."""
from member import *
bad=0
def row(what,ours,book,tol=.013):
    global bad; d=ours/book-1; bad+=abs(d)>tol; print('   %-34s book %9.4g  here %9.4g  %+.1f %%%s'%(what,book,ours,100*d,'  <--' if abs(d)>tol else ''))
IPE500=I(500,200,10.2,16,21,A=11600,Wy=2194e3,Iy=48200e4,Iz=2142e4,It=89.3e4,Iw=1249e9)
IPE450=I(450,190,9.4,14.6,21,A=9880,Wy=1702e3,Iy=33740e4,Iz=1676e4,It=66.9e4,Iw=791e9)
def sections():
    print('the sections from their five dimensions alone, beside the section table')
    for n,s in (('IPE 500',IPE500),('IPE 450',IPE450)):
        q=I(s.h,s.b,s.tw,s.tf,s.r); print('  ',n,' '.join('%s %+.2f %%'%(k,100*(getattr(q,k)/getattr(s,k)-1)) for k in ('A','Iy','Iz','Wy','It','Iw')))
def ss4():
    N,M=168e3,616e6; f=355.
    print('SS4, Appendix D: column IPE 500, S355, 168 kN and 616 kNm'); r=check(IPE500,f,N,M,V=117e3,Ly=6000,Lz=5275,psi=0.)
    for w,k,b in (('shear, kN','Vpl',1237e3),('compression, kN','Npl',4118e3),('bending, kNm','Mpy',779e6),('slenderness sideways','lz',1.60),('reduction sideways','xz',.307),('M critical, whole column','Mcr',909e6),('slenderness, tipping','llt',.926),('reduction, tipping','xl',.685),('M allowed, whole column','MbR',534e6),('slenderness in plane','ly',.385),('N in plane','NbyR',3937e3)): row(w,r[k],b)
    print('   whole column: %s, as in the book (616 over 534)'%('fails' if r['use']>1 else 'holds'))
    r=check(IPE500,f,N,M,Ly=6000,Lz=1475,psi=444/616,Cmy=.6)
    for w,k,b in (('upper piece: N sideways','NbzR',3731e3),('M critical','Mcr',5887e6),('M allowed','MbR',779e6),('k_zy','kzy',.996),('sideways (6.62)','sideways (6.62)',.832)): row(w,r[k],b)
    r=check(IPE500,f,N,M,Ly=6000,Lz=3800,psi=0.,My_seg=444e6)
    for w,k,b in (('lower piece: N sideways','NbzR',2092e3),('M critical','Mcr',1556e6),('M allowed','MbR',640e6),('k_zy','kzy',.977),('sideways (6.62)','sideways (6.62)',.758),('k_yy','kyy',.605),('in plane (6.61)','in plane (6.61)',.625)): row(w,r[k],b)
    print('SS4: rafter IPE 450 between two purlins, 127 kN and 356 kNm'); r=check(IPE450,f,127e3,356e6,V=118e3,Ly=1.,Lz=1700,psi=1.)
    for w,k,b in (('shear','Vpl',1042e3),('N sideways','NbzR',3034e3),('M critical','Mcr',2733e6),('M allowed','MbR',581e6),('k_zy','kzy',.997),('sideways (6.62)','sideways (6.62)',.653)): row(w,r[k],b)
def p364():
    s=I(307.9,305.3,9.9,15.4,15.2,A=12300,Iy=12300*134**2,Iz=12300*76.9**2,It=91.2e4,Iw=1.56e12)
    print('SCI P364, example 10: column 305 x 305 x 97, S275, 2,850 kN'); r=check(s,275.,2850e3,0.,Ly=6000,Lz=3000)
    for w,k,b in (('compression','Npl',3383e3),('slenderness in plane','ly',.52),('slenderness sideways','lz',.45),('N in plane','NbyR',2943e3),('use','in plane (6.61)',.97)): row(w,r[k],b)
    row('class',r['klass'],2)
    s=I(203.2,203.6,7.2,11.,10.2,A=5870,Iy=5870*88.2**2,Iz=5870*51.3**2,Wy=497e3,Wz=231e3,It=22.2e4,Iw=.143e12)
    print('SCI P364, example 11: 203 x 203 x 46, S275, 590 kN, 30 and 1 kNm'); r=check(s,275.,590e3,30e6,1e6,Ly=5000,Lz=5000,psi=0.,psiz=0.,kc=.75,mcr=497e3*275/.76**2)
    for w,k,b,t in (('M y beside N','MNy',97.9e6,.011),('M z beside N','MNz',61.6e6,.011),('strength: compression decides','strength',590/1614.3,.011),('slenderness in plane','ly',.66,.02),('slenderness sideways','lz',1.13,.02),('reduction in plane','xy',.80,.02),('reduction sideways','xz',.47,.02),('reduction, tipping','xl',.94,.02),('k_yy','kyy',.73,.011),('k_zz','kzz',1.25,.02),('k_zy','kzy',.78,.02),('in plane (6.61)','in plane (6.61)',.64,.02),('sideways (6.62)','sideways (6.62)',.98,.02)): 
        row(w,r[k],b,t)
if __name__=='__main__': sections(); ss4(); p364(); print('further off than the book rounds (1.3 %%, or 2 %% where it gives two digits): %d'%bad)
