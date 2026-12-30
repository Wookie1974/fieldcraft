"""The bracket under its own weight and the box's: von Mises stress, moved shape 100 times larger."""
from model import *
b=Bracket(h=8.); b.gravity('weight',[0,0,-G]); b.step('Weight',{"type":"static"},['weight'])
r=b.solve([("solve.static",{"step":"Weight"}),("results.contour",{"step":"Weight","field":"von_mises","bands":10,"range":{"min":0,"max":7}}),("results.deformed",{"step":"Weight","show":True,"scale":100}),("view.image.save",{"path":HERE+"/bracket.png","size":[1400,950],"camera":{"yaw":-50,"pitch":22}})]); print(r[-1])
