from vessel import *
for h,pad,c,mn,sp in ((12.,False,0.,'block',1.),(12.,True,0.,'block',1.),(24.,True,0.,'side',1.),(24.,True,0.,'block',100.),(24.,True,1.,'block',1.),(24.,True,3.,'block',1.),(24.,False,3.,'block',1.)):
    try: v,q=case('loose',pad,h,c,mn,SP=sp); print(h,c,mn,sp,end=' '); tell('loose'+(', pad' if pad else ''),v,q)
    except SystemExit as x: print(h,pad,c,mn,'ERR',str(x)[:400],flush=True)
for pad in (False,True):
    for k in ('welded','held'): v,q=case(k,pad,12.); tell('h 12 '+k+(', pad' if pad else ''),v,q)
