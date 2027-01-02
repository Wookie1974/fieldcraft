# Calculation report: [part]

| Client, project | | Report no., revision | |
|---|---|---|---|
| Drawing, revision | | CAD file, date | |
| Done by, date | | **Checked by, date** | |
| Program | FieldCraft v0.11.0 | Model file | |

## 1. Result

**[One sentence: fit or not fit, for what.]** [If not fit: what to change, and that the change was calculated too.]

| | Requirement | Load case | Value | Limit | Use | Worked out by |
|---|---|---|---|---|---|---|
| R1 | | | | | 0.00 | FieldCraft / by hand / both |

*Use = value / limit. Above 1.00 is not fit.*

[Picture: the deciding load case. Colour range, unit and magnification in the caption: the program's picture has no colour scale.]

## 2. Purpose and limits

What the part does, what this report has to show, and for whom. Where each limit comes from.

| | Requirement | Limit | From |
|---|---|---|---|
| R1 | | | client / standard, clause, edition / assumed |

**Assumed, the client has to confirm:**

## 3. Geometry, and what was simplified

| In the drawing | In the model | Why that is allowed |
|---|---|---|
| | | |

Mass of the model: ____ kg. Mass by drawing: ____ kg.

## 4. Materials

| Material | Young's modulus | Poisson's ratio | Density | Yield | Strength | Source, and was it looked up? |
|---|---|---|---|---|---|---|
| | | | | | | certificate / standard, table / from memory |

Stress-free temperature, if heat acts: ____

## 5. Supports and loads

| Name | Where | What is held or applied | Stands for |
|---|---|---|---|
| | | | |

**Balance.** All three directions. The difference has to be rounding, below 0.1 %.

| Load case | Load by hand | Reactions in FieldCraft | Difference |
|---|---|---|---|
| | | | |

## 6. Mesh, and a second mesh

Kind of element and why: ____. Smallest number of elements across a rounding or a thin wall: ____.

| | Mesh 1 | Mesh 2, half the size | Change |
|---|---|---|---|
| Element size, nodes | | | |
| The value of R1 | | | |
| Places that don't settle | | | **not used in this report** |

## 7. Check by hand

Do it before the model is solved. At least one movement or frequency and one stress.

| | By hand, with the formula | FieldCraft | Difference, and why |
|---|---|---|---|
| | | | |

## 8. Is the kind of calculation right?

- [ ] Largest stress below yield, or a step with plasticity was used
- [ ] Movement small against the part, and for sheet small against its **thickness**; or a step with *Nonlinear geometry*
- [ ] Thin parts under pressure: buckling looked at
- [ ] Anything that shakes: own frequencies known
- [ ] Shells: both sides read. Beams: stress worked out from the bending moment
- [ ] Every joint: glued in the model and welded in reality, or touching in both
- [ ] The program's warnings, each with an answer: ____

## 9. What this report does not cover

Welds, bolts, fatigue, corrosion, impact, transport, neighbouring parts: say for each whether somebody else has to do it.

## 10. For the reviewer

Files, versions, and how to repeat the two deciding numbers in ten minutes. Values from standards that were **not** looked up: ____
