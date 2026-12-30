"""Temperature and stress of the arm as asked; the moved shape 100 times larger."""
from model import *
for field,hi in (("temperature",250.),):
    r=Arm().solve([("results.contour",{"step":"Hot","field":field,"bands":10,"range":{"min":20. if field=='temperature' else 0.,"max":hi}}),("results.deformed",{"step":"Hot","show":True,"scale":100}),("view.image.save",{"path":HERE+"/%s.png"%field,"size":[1400,620],"camera":{"yaw":-155,"pitch":22,"distance":950,"target":[400,0,0]}})])
