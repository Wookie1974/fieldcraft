# Job: welded lifting bracket, checked to the Eurocodes

> **In the official release v0.11.0:** ✔ works as written. Same numbers. The program's own fatigue life, which the report does not use, needs a later version. [All pages](../release.md)

*Example report, written as for a client. The bracket and its loads are ours. FieldCraft develop 816c2382 (December
2026). AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**The bracket is not fit for its repeated load as drawn.** Strength and stiffness are fine. The 5 mm fillet welds of the
tension flange crack from the root after about 180,000 lifts; 2,000,000 are asked for.

**Do this:** weld the tension flange to the plate with full penetration. With fillet welds the throat would
have to be 11.2 mm instead of 5 mm. Make the fillet welds of the lower flange 6 mm instead of 5: **at 5 mm they pass or fail in LC2 depending on the strength and on the method taken** (0.97 to 1.12), see [below](#which-strength-for-the-welds).

| Check | Load case | Value | Limit | Use |
|---|---|---|---|---|
| Arm, stress | LC1 | 126 MPa | 355 MPa | 0.35 |
| Arm, stress | LC2 | 205 MPa | 355 MPa | 0.58 |
| Arm, stability | LC2 | buckling factor 25.6 | see below | 0.61 |
| Web, shear | LC1, LC2 | 34 MPa | 205 MPa | 0.16 |
| Flange welds, throat 5 mm | LC2 | 423 MPa | 436 or 418 MPa | 0.97 or **1.01** |
| Web welds, throat 5 mm | LC1, LC2 | 58 MPa | 436 MPa | 0.13 |
| Deflection at the hook | Service | 1.18 mm | 2.0 mm | 0.59 |
| Fatigue, weld toe | Fatigue | 41.7 MPa | 59.3 MPa | 0.70 |
| **Fatigue, weld root** | Fatigue | **59.4 MPa** | **26.7 MPa** | **2.23** |

The values are the hand calculation's, except stability and deflection, which are FieldCraft's. Both agree, see below.

![Von Mises stress in LC2](lc2.png)

*LC2, von Mises stress, blue 0 to red 250 MPa, deflection drawn 60 times too large.*

## The part and its loads

An I-shaped arm of S355 steel, 1000 mm long and 300 mm deep, flanges 150 × 15 mm, web 10 mm. It is welded to an end plate
200 × 400 × 20 mm, which sits on a column. A 10 mm plate closes the free end and takes the hoist load, 1000 mm from the end plate and at mid-height. Steel: 7,850 kg/m³.

**The welds:** fillet welds with a 5 mm throat, without penetration, on both sides of each flange and of the web, where the arm meets the end plate. They are not drawn in the model. Count each flange weld over the flange's width of 150 mm; the short returned ends are left out, on the safe side.

| Load case | Hoist | Sideways | Own weight |
|---|---|---|---|
| LC1 | 60 kN × 1.5 | | × 1.35 |
| LC2 | 60 kN × 1.5 | 6 kN × 1.5 | × 1.35 |
| Service | 60 kN | | × 1.0 |
| Fatigue | 30 kN on and off, 2,000,000 times | | |

**Assumed, to be confirmed by the client:** the loads; the deflection limit of length / 500; "safe life, high consequence"
for fatigue (partial factor 1.35); welds returned round the flange ends.

**Not checked:** the bolts, the bending of the end plate and the column (the back of the plate is held rigidly), the
hook and its eye, corrosion, impact.

## The rules used

| Rule | Value | Read in |
|---|---|---|
| Fillet weld, directional method, EN 1993-1-8 | σ⊥² + 3(τ⊥² + τ∥²) ≤ (fu / (βw γM2))², σ⊥ ≤ 0.9 fu / γM2. For a flange that pulls straight on its two welds the left side is √2 × force / throat area | [Dlubal](https://www.dlubal.com/en/support-and-learning/support/knowledge-base/001469) |
| Sharing the moment | flanges and web by their stiffness, as in the arm itself. The flanges alone is simpler and gives more | |
| Partial factors, EN 1993-1-1 and 1-8 | γM0 1.0 for the steel, γM2 1.25 for the welds | from memory |
| βw for S355 | 0.9 | [SolidWorks help](https://help.solidworks.com/2012/English/SolidWorks/Cworks/r_Correlation_Factor_EuroCode.htm) |
| Fatigue curve, EN 1993-1-9 | slope 3 to 5 million cycles, constant-amplitude limit 0.737 × category, γMf 1.35 | [IDEA StatiCa](https://www.ideastatica.com/support-center/support-center-knowledge-base/fatigue-analysis-according-to-en-1993-1-9) |
| Weld toe of the cross plate, up to 50 mm long | category 80 | [TU Eindhoven](https://pure.tue.nl/ws/files/348032488/1-s2.0-S0142112323005042-main.pdf) |
| Weld root of a loaded fillet weld: **force / throat area**, without the √2 above | category 36 | [Welding in the World](https://link.springer.com/content/pdf/10.1007/s40194-021-01237-6.pdf) |

**Unchecked: all of the above,** and from memory the strength of S355 (355 and 490 MPa) and the load factors 1.35 and 1.5. The sources quote the standard; we did not have the standard itself open.
Before signing, check each value in your own copy, and which edition the contract names (the 2005 editions are being replaced). What each value decides: [list](../code-values.md).

### Which strength for the welds?

S355 has two tensile strengths, and both are right. We read them in open sources that quote the standards, not in the standards:

| Tensile strength | Where it comes from | Flange welds, 5 mm, LC2 | with 6 mm |
|---|---|---|---|
| 510 MPa | EN 1993-1-1 before its correction of 2009. Do not use | 0.93 | 0.78 |
| 490 MPa | EN 1993-1-1, Table 3.1 as corrected, up to 40 mm thick. Used in this report | 0.97 | 0.81 |
| 470 MPa | EN 10025-2, the lowest a mill may deliver from 3 to 100 mm; the [British National Annex](https://www.steelconstruction.info/Steel_material_properties) takes this one | **1.01** | 0.84 |

The National Annex of the contract decides. A throat of 6 mm holds with all three.

**The method moves it too.** These values share the moment between flanges and web by their stiffness. If the flanges alone carry it, which is also usual, the flange force is a tenth larger: 1.08 instead of 0.97 with 490 MPa, 1.12 with 470. FieldCraft's own flange force beside the weld, 2,974 N/mm on the finest mesh, agrees with the first way (2,988) and not with the second (3,314). With 6 mm every one of these combinations holds, at most 0.93. The fatigue at the root fails either way, 2.2 or 2.7 times over.

## The model

Solid hex20 elements, elastic, the back of the plate fixed. The arm is joined to the plate over its whole section; the
fillets themselves are not drawn. Three meshes, each half the size of the one before, with half-size elements over the
first 100 mm of the arm.

| Element size | 50 mm | 25 mm | 12.5 mm | Hand |
|---|---|---|---|---|
| Unknowns | 7,002 | 29,208 | 106,182 | |
| Deflection, Service | 1.168 mm | 1.174 mm | 1.177 mm | 1.161 mm |
| Stress in the flange, LC1, 100 mm from the plate | 112.3 MPa | 112.3 MPa | 112.1 MPa | 113.1 MPa |
| the same, 300 mm | 87.9 MPa | 87.9 MPa | 87.9 MPa | 87.9 MPa |
| Largest flange force beside the weld, LC2 | 3,054 N/mm | 3,013 N/mm | 2,974 N/mm | 2,988 N/mm |
| The same, Fatigue | 613 N/mm | 615 N/mm | 617 N/mm | 594 N/mm |
| **Largest von Mises anywhere, LC2** | 221 MPa | 253 MPa | 297 MPa | |
| **Fatigue life anywhere, as FieldCraft reports it** | 2.8 million | 1.7 million | 0.9 million | |

All rows but the last two settle. Those never will: they are read in the sharp corner between arm and
plate, where the exact elastic stress is infinite. Neither is used in this report.

- **Flange force:** *Linearize* through the flange, one thickness (15 mm) from the plate, at ten places across the width.
  The largest membrane stress times 15 mm is the force per millimetre that the two welds carry.
- **Weld toe:** the plain bending stress, because category 80 already contains the effect of the weld.
- **Weld root:** 594 N/mm on two 5 mm throats is 59.4 MPa. With FieldCraft's 617 N/mm it is 61.7 MPa and about
  160,000 lifts instead of 180,000. The conclusion is the same.
- **Stability:** the first buckling factor of LC2 is 25.6. With the slenderness √((355 / 205) / 25.6) = 0.26 even the most
  careful buckling curve of EN 1993-1-1 takes off 5 % (0.58 / 0.95 = 0.61). Flanges and web are stocky.

## The eight rules

Applied from [Before you trust a result](../trust/rules.md):

1. **Elements that bend:** hex20.
2. **Layers:** one through each wall, enough with hex20.
3. **Half the size:** done twice, table above.
4. **Reactions:** 90,788 N up in LC1 and LC2, 9,000 N sideways, 60,584 N and 30,000 N. All equal the loads put on.
5. **Sharp corner:** yes, along the weld. Not used.
6. **Reference temperature:** one material, no temperatures.
7. **Shell faces:** no shells.
8. **Yield and movement:** 297 MPa at most, below 355 MPa on these meshes; the hook moves 1.2 mm on 1,000 mm.
   A linear step is enough.

## What FieldCraft could not do here

What we did by hand, or would not have signed from the program alone, the most important first.

| | Gap | Covered by |
|---|---|---|
| 1 | Fatigue at the weld root. It decides this job, and no picture or number of FieldCraft hints at it | first step on the fork branch `claude/weld-root`, proposed on #1785 |
| 2 | *Fatigue life* reports the life in a sharp corner as if it were real. It halves with every finer mesh, without a warning | #2227, PR 2234 |
| 3 | Weld strength: throat stresses and use | #2145, PR 2146 |
| 4 | Fatigue at the weld toe from a fatigue category | #1785, PR 1817 |
| 5 | Load combinations. Each factor was typed in by hand, a common source of mistakes | #1779, PR 1793 |
| 6 | Limits and use per load case in one table | #1783, PR 1807 |
| 7 | The bolts of the end plate, with preload | #882, PR 1736, #1784, PR 1864 |
| 8 | A report from the model. This one is written by hand | #1732, PR 1898 |
| 9 | The force on a cut through the part. The hand route is *Linearize* at ten places | PR 2215 |
| 10 | Fatigue curves as standards give them: stress range (FieldCraft wants half of it), partial factor, and the limit together with the second slope | the part below the limit: #1901, PR 2096; the rest: no issue |
| 11 | Buckling and section class rules of the standard | no issue |

## Run it

`python3 hand.py` prints the hand calculation. `FC=target/ci/fieldcraft-cli python3 job.py` solves the three meshes and
prints both side by side. `picture.py` draws the picture.
