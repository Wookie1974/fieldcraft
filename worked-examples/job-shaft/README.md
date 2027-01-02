# Job: stepped shaft with a keyway

> **In the official release v0.11.0:** ✔ works as written. It makes a slightly different mesh: movement and frequencies the same, the shoulders within 3 % of the page, the end of the keyway up to 9 % higher. The fatigue is added up by hand there anyway. [All pages](../release.md)

*Example report, written as for a client. The shaft, its loads and its limits are ours. FieldCraft develop 816c2382
(December 2026). AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**The shaft is strong enough but not stiff enough.** Under load it sinks 0.14 mm at the gear; 0.10 mm is allowed. Against
fatigue it is safe by 1.6 where 1.5 is asked for.

**Do this:** make every diameter about 10 % larger, 53 and 64 mm instead of 48 and 58 mm. Then the deflection is right and
the strength has more in hand.

| Check | Where | Value | Limit | |
|---|---|---|---|---|
| Fatigue, bending and torque | left shoulder | safety 1.58 | 1.5 | met |
| Fatigue, bending | right shoulder | safety 1.74 | 1.5 | met |
| Fatigue, bending and torque | keyway | safety 2.4 | 1.5 | met |
| Yield | left shoulder | safety 2.5 | 1.5 | met |
| **Deflection** | gear | **0.144 mm** | **0.10 mm** | **not met** |
| **Slope** | right bearing | **0.0012** | **0.0010** | **not met** |
| Critical speed | | 16,400 rpm | 1,500 rpm turning speed | met |

![Von Mises stress, bending and torque](shaft.png)

*Von Mises stress from bending and torque together, blue 0 to red 150 MPa, deflection drawn 100 times too large. The purple
rim at the far end is only the place where the torque is put in.*

## The part and its loads

A shaft of C45 steel, quenched and tempered, 510 mm long: 48 mm diameter, 58 mm in the middle, shoulders with a fillet of
2.4 mm. The keyway is 12 mm wide and 4 mm deep, with a bottom radius of 1 mm. A pulley at the left end pulls with 3 kN and
brings 900 N·m. A gear in the middle takes the torque and pushes with 12 kN, the same way. The bearings are 400 mm apart. The shaft
turns at 1,500 rpm, so the bending goes up and down with every turn while the torque is steady.

**Assumed, to be confirmed by the client:** all loads; safety 1.5; 0.10 mm at the gear and 0.0010 at the bearings; pulley 6 kg
and gear 12 kg; the torque does not swing.

**Not checked:** the key and its pressure on the walls, the fits of gear and bearings (a press fit lowers the fatigue strength), the bearings themselves,
starts and stops, torsional vibration.

## The rules used

| Rule | Value | Read in |
|---|---|---|
| C45 +QT, 40 to 100 mm | yield 370 MPa, tensile 630 MPa | [Swiss Steel data sheet](https://swisssteel-group.com/content-media/documents/Data-Sheets/Engineering-Steel/C45E-C45R_en.pdf) |
| Endurance limit | 0.5 × 630 × 0.82 (machined) × 0.82 (size) = 211 MPa | Shigley's factors, as given by [mstech](https://mstech.se/en/insights/fatigue-strength-and-endurance-limit) |
| Bending that turns, steady torque | 1/n = σa/Se + σm/Su with von Mises stresses (DE-Goodman) | [lecture slides on Shigley, chapter 7](https://www.philadelphia.edu.jo/academics/mgogazeh/uploads/DESIGN%201%20CH7.pdf) |
| Shoulder fillet | factor 2.13 in bending, 1.54 in torsion | [Noda, Takase, Monda 1997](https://nao3886noda.sakura.ne.jp/thesis/pdf/773.pdf), Tables 4 and 5 |
| Keyway in torsion | 2.25 straight part, 2.35 end, 3.39 upper edge of the end | measured by Fessler and others 1969, quoted in [Jordaan 2025](https://scielo.org.za/pdf/rd/v41/01.pdf) |

The material standard and the textbook themselves were not open to us, only sources that quote them. **Unchecked: the tensile strength and all three factors of the endurance limit.** 5 % less of any of them and the fatigue check of the shaft as drawn fails; with 53 and 64 mm it still
holds with 20 % less. Check them in your own copies before signing ([list](../code-values.md)).
The full stress factor is used for fatigue; steel feels a small radius a little less, so this is on the safe side.

**A warning about the usual chart.** Most books and online calculators give the shoulder factor from Peterson's chart: 1.97
in bending. Noda and others computed it and found that chart about 10 % too low over a wide range. We got the first hint from
FieldCraft, which kept giving 2.1 to 2.2 on every mesh.

## The model

Solid tet10 elements from the CAD file, elastic. The bearings hold a 20 mm band of the shaft at its centre line and leave it free
to tilt. The gear acts on such a band too, the pulley on the end face. Bending up and down, bending sideways and torque are three separate
steps, so that the turning can be put together afterwards. The mesh is made finer in the fillets and the keyway only.

| | Mesh 1 | Mesh 2 | Mesh 3 | By hand |
|---|---|---|---|---|
| Unknowns | 191,691 | 224,403 | 262,578 | |
| Element size in the shoulder fillets / keyway | 1.2 / 0.6 mm | 0.8 / 0.4 mm | 0.6 / 0.3 mm | |
| Deflection at the gear | 0.1441 mm | 0.1439 mm | 0.1442 mm | 0.1426 mm |
| Slope at the right bearing | 0.00122 | 0.00122 | 0.00122 | 0.00120 |
| Lowest bending frequency | 273.1 Hz | 273.2 Hz | 273.1 Hz | 275.6 Hz |
| Left shoulder, bending, largest stress | 100.4 MPa | 99.0 MPa | 98.6 MPa | 96.8 MPa |
| Right shoulder, the same | 121.2 MPa | 121.6 MPa | 126.7 MPa | 121.0 MPa |
| Left shoulder, torque, von Mises | 111.6 MPa | 111.7 MPa | 111.3 MPa | 110.2 MPa |
| Safety, left shoulder | 1.64 | 1.60 | 1.62 | 1.58 |
| Safety, right shoulder | 1.90 | 1.81 | 1.81 | 1.74 |
| Keyway, straight part, stress / nominal shear | 2.16 | 2.35 | 2.24 | 2.25 measured |
| Keyway, end towards the bearing | | | 2.41 | 2.35 measured |
| Keyway, upper edge of that end | | | 2.66 | 3.39 measured |

- Deflection, slope and frequency agree within 2 %, the shoulders within 2 %, except for one point of the third mesh (5 %).
- Free tetrahedra scatter: a single node in a fillet can be 5 % off. The table above shows it, a mesh of bricks would be smoother.
- **One number stays open:** the upper edge of the keyway's end. The model gives 2.66, the measurement 3.39. See *The keyway's edge* below. We used
  3.39 for the hand check: 140 MPa, far below yield.
- The other end of the keyway shows more, 2.9. It is only 10 mm from where the torque is put into the model, so that number belongs to the
  model and not to the shaft.

## The keyway's edge

We rebuilt the measured test piece on its own: a plain round bar in torsion, with the proportions Jordaan gives (`keyway.py`). All
numbers are the largest principal stress divided by the nominal shear stress, near 50° round the keyway's end.

| Tried | At the edge | Just below it |
|---|---|---|
| As in the shaft, steel, elements of 1.0 mm at the edge | 2.56 | 2.64 |
| Elements of 0.5 mm / 0.4 mm | 2.56 / 2.57 | 2.66 / 2.66 |
| Keyway 19 % deeper (depth counted from its side, not from the top of the shaft) | 2.70 | 2.85 |
| Keyway 50 % deeper | 2.92 | 3.14 |
| Poisson's ratio 0.48 instead of 0.3 | 2.70 | 2.97 |
| Both: 19 % deeper and 0.48 | 2.87 | 3.26 |
| **Measured** | **3.39**, its neighbours 10° away 3.1 and 3.0 | |

- **Not the mesh.** Elements less than half the size change nothing.
- **No sign of a fault in FieldCraft.** A bar with a round groove along it has an exact solution (Timoshenko and Goodier). There the largest stress comes out at
  1.945 and 1.930 on two meshes, against 1.926: 1 % and 0.2 % off (`groove.py`).
- **Partly the test piece.** Fessler measured on a plastic model with frozen stresses. Such plastics have a Poisson's ratio of very
  nearly 1/2 when the stress is frozen in ([NACA Report 1148](https://ntrs.nasa.gov/api/citations/19930092176/downloads/19930092176.pdf)), and steel has 0.3. That raises the stress here by 5 to 12 %.
- **Partly the measurement.** The point at 50° stands out from its neighbours by about 0.3. In the bottom fillet of the same test the measured values lie below the model instead, 2.35 against 2.5.
- **Not known:** how the depth of the test piece was counted. The original paper of 1969 was not open to us.

So the difference is explained in part, not in full. For steel the model's 2.7 is probably nearer, but the measured 3.39 is the safe number to design with.

## The eight rules

Applied from [Before you trust a result](../trust/rules.md):

1. **Elements that bend:** tet10.
2. **Layers:** a solid bar, several through the thickness.
3. **Finer mesh:** done twice, only where the peaks are.
4. **Reactions:** 9,750 N and 5,250 N, as by hand.
5. **Sharp corner:** none; every inner corner has its radius. The rim where the torque enters is not read.
6. **Reference temperature:** one material, no temperatures.
7. **Shell faces:** no shells.
8. **Yield and movement:** about 140 MPa with bending and torque together, far below 370 MPa, and 0.14 mm of movement. A linear step is enough.

## What FieldCraft could not do here

| | Gap | Covered by |
|---|---|---|
| 1 | Fatigue from bending that turns together with a steady torque. *Fatigue* reads one step, so it sees the bending alone and picks the wrong shoulder: 1.81 on the right, 2.38 on the left. With the torque the left one is the weaker, 1.62. We added it up outside | #1723, PR 1893 |
| 2 | The endurance limit of the part: surface, size and notch are worked out by hand and typed in | a prototype on the fork branch `claude/fatigue-data`, not offered yet |
| 3 | Limits for deflection, slope and safety in one table | #1783, PR 1807 |
| 4 | The fits of gear and bearings | #1780, PR 1799 |
| 5 | Critical speed with the gyroscopic effect. Here the shaft is so far below that it does not matter | #1790, PR 1805 |
| 6 | A report from the model | #1732, PR 1898 |
| 7 | The torque step says "loads and reactions differ (relative 1.0e0)", which is a false alarm | PR 2001 |

[The gaps of all jobs, ranked](../gaps.md)

## Run it

`python3 hand.py` prints the hand calculation. `FC=target/ci/fieldcraft-cli python3 job.py` solves the first two meshes, `job.py 2 3` the
third (about 3 minutes and 10 GB of memory each). `part.json` is the shaft as a SolidCraft script, `shaft.step` the result, `picture.py` draws
the picture. `keyway.py` and `groove.py` belong to *The keyway's edge*.
