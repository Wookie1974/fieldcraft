# FieldCraft today: what I can sign, what I must check twice, what I shouldn't use it for

**For the official release v0.11.0 of 16 December 2026.** Numbers from that release, except the 15–40 %. AI-assisted.

**Always:** elements that can bend (hex20, tet10, quad4), one number by hand, a second mesh, the [checklist](trust/README.md), and a second engineer.

## I can sign

| | By hand, exact or measured → FieldCraft | Expect |
|---|---|---|
| **Solid parts, steady load:** movement, support forces, stress away from sharp corners | [shaft](job-shaft/README.md) 0.1426 mm → 0.144; [post](course/README.md#the-post) 33.2 MPa → 33.2 | 1–3 %, in roundings 5 % |
| **Own frequencies,** swing, random shaking | [fan](job-fan/README.md) 30.08 Hz → 30.08 | 1 %; the swing only as good as the damping |
| **Heat in solid parts** | [hot arm](job-hot-arm/README.md) 82.4 kN → 79.9 | 3 % |
| **Round parts under pressure,** also past yield | [cylinder](job-cylinder/README.md) 123.8 MPa → 123.9 | 1 % |
| **Sheet metal in shells:** small movement, stress, frequency | [tank](job-tank/README.md) 64.9 MPa → 64.4 to 65.0; [cover](job-cover/README.md) 24.9 Hz in shells and in bricks | 3 % |
| **Buckling of plates and struts made of bricks** | [plate](plate/README.md) 173.2 MPa → 173.5 | 1 %; a real part holds less |

## I must check twice: the program says nothing

| | What happened | So I |
|---|---|---|
| Elements it starts with (hex8, tet4) | moved 13 and 49 % too little | change them |
| Beams | 0 MPa shown, 54 real | work the stress out by hand |
| Shells | 58 MPa shown, 162 on the other side | read both sides, or use bricks |
| A foot on bolts | 73 Hz held by its bolts, 99 with the floor ([motor bracket](job-motor/README.md)) | calculate both, use the worse |
| Sharp corners, held edges, ends of ribs | 35, 42, 60, 83 MPa with finer meshes | read beside it, or change the part |
| Parts that touch | anchor 3 kN glued, 137 touching ([foot](course/joints.md)) | ask of every joint: glued or touching? |
| Past yield, past buckling | 1,215 MPa in plain steel, "done" | write yield down first |
| Sheet that moves more than its thickness | 18.5 mm, 6.6 with large movements | *Nonlinear geometry*, in bricks |
| A thick, wide strip in shells, bent and twisted | moved 3 % too much | use bricks |
| Sheet made from a solid | five stiffeners left out | read *Not covered*, compare the mass |
| Empty temperature | 0 °C, not 20: 127 kN for 80 | fill in every one |
| Typed node numbers, then a new mesh | load sits elsewhere | click faces |
| *Probe* at an earlier increment | gives the last one | read the legend |
| Pin in a hole | needs a [trick](trust/joints.md#a-pin-in-a-hole-pushed-by-a-force) | measure the play; expect 15–40 % once it yields |

## I shouldn't use it for

- **Buckling of shells and beams,** and shells that yield, move far or touch: refused.
- **Fatigue and welds:** stress by FieldCraft, life and weld by hand.
- **Friction joints, press fits with torque, snap-fits:** most don't solve.
- **Proof to a design code, load cases with factors:** by hand. For steel beams: [a sheet](steel/README.md).
- **Material that changes with temperature.**

*[Silent cases](trust/silent.md) · [every page in this release](release.md) · [report template](report/README.md) · [what a job takes](effort.md) · [words](README.md#the-words)*
