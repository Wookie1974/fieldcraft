from tube import *
T=rot([1,2,3],1.1)
for ld in (dict(P=20.,c=.3),dict(q=.02,c=.3)):
    for k in (dict(),dict(kind='tri3'),dict(inward=True),dict(main='tube'),dict(R=T),dict(R=T,main='tube',kind='tri3'),dict(L=.001,units='m-kg-s-N-Pa'),dict(F=.001,units='mm-kg-ms-kN-GPa'),dict(rigid=False),dict(opt={"max_iterations":100,"initial_increment":1.}),dict(opt={})):
        print(ld,{a:(b if a!='R' else 'turned') for a,b in k.items()},show(n=90,m=37,**ld,**k),flush=True)
