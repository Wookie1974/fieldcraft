# FieldCraft today: what I can sign, what I must check twice, what I shouldn't use it for

**For the official release v0.11.0 of 16 December 2026.** The numbers came out of that release on 2 January 2027, except the 15–40 % for a pin, which are from a newer version. AI-assisted; a second engineer checks before anybody signs.

**Three conditions, always:** elements that can bend (hex20 bricks, tet10 pyramids, quad4 or tri3 for sheets), one number worked out by hand, and the [checklist](trust/README.md).

## I can sign

| | Proof: exact, by hand or measured → FieldCraft | Expect |
|---|---|---|
| **Solid parts under steady load:** movement, support forces, stress away from sharp corners | [shaft](job-shaft/README.md) sinks 0.1426 mm → 0.144; [post](course/README.md#the-post) 33.2 MPa → 33.2 | 1–3 % |
| Stress in a real rounding | shaft shoulders 121 MPa → 120 to 124, 96.8 → 98 | 5 % |
| **How a part vibrates:** natural frequencies, swing, random shaking | [fan](job-fan/README.md) 30.08 Hz → 30.08; [truck box](job-truck/README.md) 0.1038 mm → 0.1037 | 1 %, if the damping is known |
| **Heat in solid parts,** and the force and stress it makes | [hot arm](job-hot-arm/README.md) 82.4 kN → 79.9; [heated plate](heated-plate/README.md) 5,000 psi measured → 5,104 | 3 % |
| **Round parts under pressure,** also past yield | [cylinder](job-cylinder/README.md) 123.8 MPa → 123.9; [panel](panel/README.md) gives way at 89,200 lbf → 89,420 | 1 % |
| **Thin parts in shells:** stress and movement | [tank](job-tank/README.md) 64.9 MPa → 64.4 to 65.0; [channel](job-channel/README.md) 53.7 → 52.2 | 3 % |
| **Buckling of a plate or strut made of bricks** | [stiffened plate](plate/README.md) 173.2 MPa → 173.5; [strut](course/silent.md) 1,727 N → 1,733 | 1 % for a perfect part; a real one holds less |

## I must check twice, because the program says nothing

| | What happened | So I |
|---|---|---|
| The elements it starts with (hex8, tet4) | a bar moved 13 % and 49 % too little, and its stress was too low | change them, every time |
| Beams | 0 MPa shown, 54 real | work the stress out from the bending moment |
| Shells | 58 MPa shown, 162 on the other side | read both sides |
| A sharp inner corner, or where a wall is held | 35, 42, 60, 83 MPa with ever smaller elements | read beside it, or draw the rounding |
| Parts that touch | [column foot](course/joints.md): anchor 3 kN when glued, 137 when touching | ask of every joint: glued or touching? |
| Past yield, past buckling, bending far | 1,215 MPa in ordinary steel, step "done" | write the yield stress down first |
| A temperature left empty | it is 0 °C, not 20: 127 kN for 80 | fill in every one; use K for a curve over time |
| A set made by typing node numbers, then a new mesh | the load sits somewhere else | click faces, don't type numbers |
| *Probe* in a step with increments | 100 MPa for 25: it always gives the last one | read earlier ones from the picture's legend |
| A pin in a hole, pushed by a force | refused without a [small trick](trust/joints.md#a-pin-in-a-hole-pushed-by-a-force); the play decides | measure the play; expect 15–40 % once it yields |

## I shouldn't use it for

- **Thin walls or frames that could buckle,** in shells or beams: refused. In bricks it works.
- **Fatigue and welds:** no fatigue in this release, and no weld check in any. Stress by FieldCraft, life by hand.
- **Bolts that hold by friction, press fits with torque, snap-fits:** most don't solve.
- **Shells that yield, move far or touch something:** refused.
- **Any proof to a design code,** and load cases with their factors: by hand, beside the program. For steel beams there is [a sheet](steel/README.md).
- **Material that changes with temperature.**

*All known silent cases: [list](trust/silent.md). Every page and what it does in this release: [list](release.md). hex8, tet10, shell: [the words](README.md#the-words).*
