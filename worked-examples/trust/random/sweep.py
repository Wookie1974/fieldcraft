"""Glued hex20 sectors, many meshes and directions: how many are refused, and how far from the exact linear movement the rest are."""
import plane,random,sys
from concurrent.futures import ThreadPoolExecutor as T
R=random.Random(5); C=[(R.choice([('hex20'),('hex20'),('tet10'),('hex8')]),*R.sample(range(1,7),2),R.choice([90,60,45,30,72]),R.choice(['symmetry','frictionless']),R.randint(0,1),R.choice([0.,10.,20.,30.,40.,45.,60.,90.,R.uniform(0,90)])) for _ in range(int(sys.argv[1]))]
with T(5) as ex: V=list(ex.map(lambda c:plane.go(*c),C))
bad=[(c,v[:90]) for c,v in zip(C,V) if isinstance(v,str)]; ok=sorted(((v,c) for c,v in zip(C,V) if not isinstance(v,str)),reverse=True,key=lambda x:x[0]); print(len(C),'refused',len(bad),bad[:4]); print('worst',ok[:4])
