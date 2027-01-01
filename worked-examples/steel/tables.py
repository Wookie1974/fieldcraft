"""tube.py against all tables for square, rectangular and round tubes in SCI P363 (S355, hot finished and cold formed): section values, moments and shear, N with buckling, M beside N. `python3 tables.py p363.pdf`; needs pymupdf. The book is free: https://www.steelconstruction.info/File:SCI_P363.pdf. It is read, not copied."""
import sys,re; import pymupdf
from tube import *
def lines(p):
    """a page's words, put together row by row"""
    rows={}
    for w in p.get_text('words'): rows.setdefault(round((w[1]+w[3])/6),[]).append((w[0],w[4]))
    return [' '.join(t for _,t in sorted(r)) for _,r in sorted(rows.items())]
def num(x):
    try: return float(x)
    except ValueError: return None
worst={}; away={}
def put(what,who,ours,book):
    """off by more than the three figures of the book?"""
    if not book: return
    d=ours/book-1; w=worst.setdefault(what,[0,0.,'',0]); w[0]+=1
    if abs(d)>abs(w[1]): w[1],w[2]=d,who
    m=10**(math.floor(math.log10(abs(book)))-2)*.5                            # half of the third figure, and what the book loses by starting from section values with three figures; a slender column's force goes with the square of its slenderness, so twice that
    if abs(ours-book)>m+(.011 if 'buckling' in what and 'no' not in what else .005)*abs(book): w[3]+=1; away.setdefault(what,[]).append((d,who,ours,book))
def main(f):
    doc=pymupdf.open(f); known=set(); lost=0
    for no,p in enumerate(doc,1):
        if no<80: continue
        head=p.get_text()[:420].upper()
        if 'HOLLOW' not in head or 'ELLIP' in head or 'WEB BEARING' in head or 'EFFECTIVE' in head or 'TENSION' in head and 'COMPRESSION' not in head: continue
        cold='COLD' in head; kind='round' if 'CIRCULAR' in head else 'square' if 'SQUARE' in head else 'rect'; L=lines(p); text=' '.join(L).upper()
        job='values' if 'DIMENSIONS AND PROPERTIES' in text else 'buckling' if 'COMPRESSION RESISTANCE' in text and 'BUCKLING CHECK' not in text else 'beside' if 'CROSS-SECTION RESISTANCE CHECK' in text else 'bending' if 'SHEAR RESISTANCE' in text else None
        if not job or (job=='buckling' and 'MEMBER BUCKLING' in text): continue
        size=None; lens=None; s=None
        for l in L:
            l=l.replace('#',' ').replace('*',' '); m=re.match(r'\s*(\d+(?:\.\d)?)\s*x\s*(\d+(?:\.\d)?)\s+(.*)',l)
            if 'd t' in l or 'h x' in l or re.match(r'\s*Nb',l) or 'Thk' in l or 'Diameter' in l or l.strip().startswith('Axis'):
                q=[num(x) for x in re.findall(r'\d+\.\d',l)]
                if len(q)>=10 and q==sorted(q) and q[0]<3: lens=q
            if m and kind!='round': size=(float(m[1]),float(m[2])); l=m[3]
            axis='y' if re.search(r'(?<!\w)y(?!\w)',l) else 'z' if re.match(r'\s*z ',l) else None; v=[num(x) for x in l.split()]; v=[x for x in v if x is not None] if job in('buckling','bending') or kind=='round' else v
            if job=='values':
                v=[x for x in v if x is not None]
                if kind=='round':
                    if len(v)==13: size=v[0]; known.add(size); v=v[1:]
                    if len(v)!=12 or not size: continue
                    s=Tube(size,None,v[0],cold=cold); who='%g x %g'%(size,v[0]); a,_,I,i,We,Wp,It,Wt=v[2:10]; B=dict(A=a*1e2,Iy=I*1e4,Wy=Wp*1e3,It=It*1e4,Wt=Wt*1e3)
                elif kind=='square':
                    if len(v)!=12 or not size: continue
                    s=Tube(*size,v[0],cold=cold); who='%g x %g x %g'%(*size,v[0]); a,_,I,i,We,Wp,It,Wt=v[2:10]; B=dict(A=a*1e2,Iy=I*1e4,Wy=Wp*1e3,It=It*1e4,Wt=Wt*1e3)
                else:
                    if len(v)!=17 or not size: continue
                    s=Tube(*size,v[0],cold=cold); who='%g x %g x %g'%(*size,v[0]); B=dict(A=v[2]*1e2,Iy=v[5]*1e4,Iz=v[6]*1e4,Wy=v[11]*1e3,Wz=v[12]*1e3,It=v[13]*1e4,Wt=v[14]*1e3)
                for k,b in B.items(): put('section value '+k,who+(' cold' if cold else ''),getattr(s,k),b)
                continue
            if kind=='round' and v and v[0] in known and v[0]>20: size=v[0]             # also where the line has no numbers because the walls are too thin
            if job=='buckling' and lens:
                nL=len(lens)
                if kind=='round':
                    if len(v)==nL+4: size=v[0]; v=v[1:]
                    if len(v)!=nL+3 or not size: continue
                    s=Tube(size,None,v[0],cold=cold); who='%g x %g'%(size,v[0]); N0,R=v[2],v[3:]; s.klass(fy(s),1.)<3 and put('N, no buckling',who,s.A*fy(s),N0*1e3); ax='y'
                else:
                    if len(v)==nL+3 and size: s=Tube(*size,v[0],cold=cold); who='%g x %g x %g'%(*size,v[0]); s.klass(fy(s),1.)<3 and put('N, no buckling',who,s.A*fy(s),v[2]*1e3); R=v[3:]; ax='y'
                    elif len(v)==nL and axis=='z' and s: R=v; ax='z'
                    else: continue
                if s.klass(fy(s),1.)>2:                                       # a class 3 tube buckles with its whole area too; class 4 does not
                    continue
                for a,b in zip(lens,R):
                    r=check(s,fy(s),1.,Ly=a*1e3,Lz=a*1e3); put('N with buckling',who+(' cold' if cold else '')+' %g m %s'%(a,ax),r['NbyR' if ax=='y' else 'NbzR'],b*1e3)
            if job=='bending':
                if kind=='round':
                    if len(v)==7: size=v[0]; v=v[1:]
                    if len(v)==6 and v[2] not in (1,2,3,4): size=v[0]; continue          # class 4, no moment printed
                    if len(v)!=6 or not size: continue
                    s=Tube(size,None,v[0],cold=cold); who='%g x %g'%(size,v[0]); cl,M,V=v[2],v[3],v[5]; L_=[('class y',s.klass(fy(s)) ,cl)]
                    if cl<3: put('moment',who,s.Wy*fy(s),M*1e6)
                    put('shear',who,s.Avz*fy(s)/math.sqrt(3),V*1e3)
                elif kind=='square':
                    if len(v)!=6 or not size: continue
                    s=Tube(*size,v[0],cold=cold); who='%g x %g x %g'%(*size,v[0]); cl=v[2]; L_=[('class y',s.klass(fy(s),My=1.),cl)]; put('shear',who,s.Avz*fy(s)/math.sqrt(3),v[5]*1e3)
                    if cl<3: put('moment',who,s.Wy*fy(s),v[3]*1e6)
                else:
                    if len(v)!=10 or not size: continue
                    s=Tube(*size,v[0],cold=cold); who='%g x %g x %g'%(*size,v[0]); L_=[('class y',s.klass(fy(s),My=1.),v[2]),('class z',s.klass(fy(s),Mz=1.),v[3])]; put('shear',who,s.Avz*fy(s)/math.sqrt(3),v[9]*1e3)
                    if v[2]<3: put('moment',who,s.Wy*fy(s),v[4]*1e6)
                    if v[3]<3: put('moment',who+' weak',s.Wz*fy(s),v[5]*1e6)
                for n,a,b in L_:
                    w=worst.setdefault('class',[0,0.,'',0]); w[0]+=1
                    if min(a,3)!=min(b,3): w[3]+=1; away.setdefault('class',[]).append((0,who+(' cold ' if cold else ' ')+n,a,b))
            if job=='beside':                                                    # M beside N = 0, 0.1, ... of the full N; only the lines that hold their own size
                v=[num(x) for x in l.split()]
                if kind=='round' and 'M' in l:
                    q=[x for x in v if x is not None]; 
                    if len(q)>=14 and 'Mc' in l: size=q[0] if len(q)==15 else size; t=q[-14]; s=Tube(size,None,t,cold=cold) if size and t<size/2 else None; s=s if s and abs(s.Wy*fy(s)/1e6/q[-11]-1)<.02 else None; lost+=s is None     # the page breaks some lines so that the size cannot be told: left out
                    elif 'MN' in l and len(q)==11 and s and abs(s.Wy*fy(s)/1e6/q[0]-1)<.02:
                        for i in range(1,10): put('M beside N, round','%g x %g, n %.1f'%(s.h,s.t,i/10),check(s,fy(s),i/10*s.A*fy(s),1.)['MNy'] if s.klass(fy(s))<3 else 0,q[i]*1e6 if s.klass(fy(s))<3 else 0)
    print('%d lines of the last table left out, as their size could not be read'%lost)
    print('%-22s %8s %28s %30s'%('','numbers','largest difference','further off than rounding')); [print('%-22s %8d %+9.2f %%  %-24s %8d'%(k,w[0],100*w[1],w[2],w[3])) for k,w in worst.items()]; return away
fy=lambda s:355. if s.t<=16 else 345. if s.t<=40 else 335.
if __name__=='__main__':
    away=main(sys.argv[1])
    for k,v in away.items(): print('\n'+k,'the largest:'); [print('   %+.2f %%  %s: here %.4g, book %.4g'%(100*d,w,a,b)) for d,w,a,b in sorted(v,key=lambda x:-abs(x[0]))[:6]]
