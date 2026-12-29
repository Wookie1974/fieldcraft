from lug import *
T={'iso':{2:2.20,3:1.56,5:1.22,10:1.02},'0':{2:4.37,3:3.29,5:2.69,10:2.33},'90':{2:3.45,3:2.67,5:2.24,10:2.03},'0/90':{2:3.33,3:2.49,5:2.05,10:1.78},'45':{2:2.20,3:1.92,5:1.71,10:1.57},'0/45':{2:2.28,3:1.53,5:1.19,10:.97}}
A={'iso':'94 90 90 86','0':'90','90':'0','0/90':'90','45':'45 (w/d 2: 2.40 at 120)','0/45':'98 94 90 90'}
for l in T:
    for w in T[l]:
        K,a,ca,srr,n,wr,out=go(l,w,120); extra=''
        if l=='45': extra=' | at 45 deg %.2f'%max(x[1] for x in out if 30<=x[0]<=60)
        if l=='90': extra=' | at 0 deg %.2f'%out[0][1]
        print('%-5s w/d %2d  FieldCraft %.3f at %5.1f contact %s | NASA %.2f %+.1f%% (%s)%s %s'%(l,w,K,a,ca,T[l][w],100*(K/T[l][w]-1),A[l],extra,wr or ''),flush=True)
K,a,ca,srr,n,wr,out=go('iso',10,240); print('fine iso 10:',K,a,n)
