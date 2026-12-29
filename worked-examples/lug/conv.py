from lug import *
for l,w,ang in (('90',3,0),('45',5,45)):
    for nth in (60,120,240,360):
        K,a,ca,srr,n,wr,out=go(l,w,nth); o=min(out,key=lambda x:abs(x[0]-ang)); print(l,w,nth,n,'hoop at %g: %.3f radial there %.3f'%(ang,o[1],o[2]),'largest %.3f at %g'%(K,a),flush=True)
K,a,ca,srr,n,wr,out=go('90',3,240); print([(x[0],round(x[1],2),round(x[2],2)) for x in out[::16]])
