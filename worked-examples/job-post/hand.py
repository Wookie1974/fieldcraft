"""Hand calculation for the post: a 50 x 50 x 5 mm square tube, 300 mm high, standing on a 15 mm base plate,
with a 60 x 60 x 8 mm cap. 2 kN sideways on the cap, at its mid-height (304 mm above the plate)."""
F=2000.0            # N, sideways on the cap, along +x
E,NU=210000.0,0.3   # MPa, structural steel
G=E/2/(1+NU)
B,T=50.0,5.0        # tube outside width, wall
L=304.0             # mm, from the top of the plate to the line of the load
H=300.0             # mm, tube height (top of the tube, where the deflection is read)
I=(B**4-(B-2*T)**4)/12
Z=I/(B/2)
AS=2*T*(B-T)        # shear area of a box in bending: the two walls along the load
def sigma(z):       # bending stress at the outer face of the walls across the load, height z above the plate
    return F*(L-z)/Z
def deflection(x):  # sideways movement of the tube at height x: bending (point load at L) + shear
    return F*x*x*(3*L-x)/(6*E*I)+F*x/(G*AS)
if __name__=='__main__':
    print('I %.0f mm4, Z %.0f mm3' % (I,Z))
    for z in (50,100,150,200): print('stress at z = %d mm: %.2f MPa' % (z,sigma(z)))
    print('deflection at the top of the tube: %.4f mm (bending %.4f, shear %.4f)' % (deflection(H),F*H*H*(3*L-H)/(6*E*I),F*H/(G*AS)))
    print('support: %.0f N sideways, moment %.0f N mm at the bottom of the plate' % (F,F*(L+15)))
