"""Cases 17 and 57 of silent.md. FC=path/to/fieldcraft-cli python3 silent4.py"""
import re
exec(re.sub(r"\nfor f in .*","",open('silent3.py').read()))
B=[U,block('A',100,10,10,[10,2,2]),G('all',('A','')),G('root',('A','root')),G('tip',('A','tip')),sec(),fix('f','root')]
def warm():
    print('17 a bar held at both ends, warmed to 100 C, built at 20 C; right: 20,160 N')
    for ref in ({"reference_temperature":20},{}):
        r=run([*B[:2],steel(nu=0,thermal={"expansion":1.2e-5,**ref}),*B[2:],fix('g','tip'),("model.load.create",{"name":"T","type":"temperature","target":{"set":"all"},"value":100})]+step(['f','g'],['T'])+[("results.reactions",{"step":"S","sets":["root"]})]); print('   ',ref or 'left empty','%.0f N'%r[-1]['sets'][0]['force'][0],said(r[-2]))
def picture():
    print('57 a picture after the load was changed')
    r=run([*B[:2],steel(),*B[2:],force('tip',[0,0,-10.])]+step(['f'],['F'])+[("results.contour",{"step":"S","field":"von_mises"}),("model.load.edit",{"name":"F","type":"force","target":{"set":"tip"},"vector":[0,0,-90.]}),("view.image.save",{"path":T+"/x.png","size":[200,100]})]); print('   ',said(r[-1]))
for f in (warm,picture): f()
