from b import *
import json
c=json.load(open('solid.json')); L=[(x['command'],x['params']) for x in c]
r=run(L)[-1]
print('total moment/P/in',[v/P/IN for v in r['total']['moment']],'applied',-(20*-.8-5*.6))
for (x,y),s in zip(B,r['sets']): print((x,y),'own Mz',round(s['moment'][2]/P/IN-(x*s['force'][1]-y*s['force'][0])/P,4))
