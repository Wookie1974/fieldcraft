# Values from design codes that nobody has looked up yet

The job reports use rules from standards that we could not open. We had them from papers and help pages that quote them, or from memory. **None of them was read in a standard itself.** With the standards on the desk this is one sitting: list A first, it can change a conclusion.

Clause numbers are from memory too, for the 2005 editions. They tell you where to start looking. Before you sign, ask which edition and which National Annex the contract names.

`code-values.py` changes the values that sit in a hand calculation by 10 and 20 % and prints every use again. The tank, the hanger and the hot arm are worked out from the numbers in their reports.

## A. Look these up first: a small error changes a conclusion

| | Value we used | Where to look | We had it from | What hangs on it | Flips if it is off by |
|---|---|---|---|---|---|
| 1 | Tensile strength of S355: **490 MPa**, or **470** | **Looked up in open sources on 30 December:** both exist. EN 1993-1-1, Table 3.1 as corrected in 2009, has 490 up to 40 mm; EN 10025-2 has 470 from 3 to 100 mm. Still to find out: which one your National Annex takes (the British takes 470) | [SteelConstruction.info](https://www.steelconstruction.info/Steel_material_properties), [corrigendum](https://www.technickenormy.cz/publicdoc/85905.pdf), [data sheet](https://siderticino.it/en/steel-datasheets/s355j2/) | [Bracket](job-bracket/README.md): flange welds in LC2, use 0.97 | **3 %.** With 470 it is 1.01, not met. A throat of 6 mm holds with both |
| 2 | β_w **0.9** for S355, γ_M2 **1.25**, and the rule for fillet welds | EN 1993-1-8, 4.5.3.2 and Table 4.1 | help pages | the same welds | 3 % |
| 3 | Load factor **1.5** | EN 1990, Table A1.2(B), and the National Annex | 1.35 and 1.5 printed in the example of [SS4](steel/README.md), seen on 1 January | the same welds; [platform](job-platform/README.md), first design: columns, 0.93 | 3 %; 7 % |
| 4 | Lug, steel behind the pin: **F / (2 t f_y) + 2 d₀ / 3** | EN 1993-1-8, Table 3.9 | memory | [Lug](job-lug/README.md): plate long enough with the 40 mm hole, 40.5 of 42 mm | 6 %. With the 36.5 mm hole that we recommend: no |
| 5 | Lug, contact pressure at most **2.5 f_y**, γ 1.0 | EN 1993-1-8, 3.13.2 | memory | the 36.5 mm hole is good, 0.88. That 40 mm is bad does not flip | 12 % |
| 6 | Lug, bearing in service **0.6 t d f_y** for a pin that is taken out | EN 1993-1-8, Table 3.10 | a paper that prints it | bearing in service, 0.88 | 12 % |
| 7 | S355, 16 to 40 mm thick: yield **345 MPa** | EN 10025-2, Table 7 | memory; the [data sheet](https://siderticino.it/en/steel-datasheets/s355j2/) agrees. EN 1993-1-1 would allow 355 | Lug: numbers 4 to 6 all contain it. The strength does not hang on it, use 0.53 | 4 %, 12 %, 12 % |
| 8 | Tank, wind round it: Fourier factors, and **0.6** suction inside | EN 1993-4-1, Annex C; EN 1993-1-4 for the height | memory; 0.6 seen in a search result | [Tank](job-tank/README.md): it needs a ring, 3.1 of 3.3 | 6 %, on the safe side only: less wind and the ring is not needed. With the ring: no |
| 9 | Tank, **0.5** for dents, workmanship class C | EN 1993-1-6, Annex D, Table D.5 | a thesis | the same | 6 %, same side |
| 10 | Frame with sideways push: the factor **0.9 (1 + …)** for force with bending | EN 1993-1-1, Annex B, Tables B.1 and B.3 | both printed in a [tube maker's manual](steel/README.md#is-it-right), seen on 1 January; they agree | Platform, first design: column, 0.93 by hand, 0.85 with the [sheet](steel/README.md). In the changed design: no | 8 % |
| 11 | S235: **235 MPa**, cold-formed box | EN 10219-1; EN 1993-1-1, Table 3.1 | memory | the same column | 7 % |
| 12 | C45 +QT, 40 to 100 mm: tensile **630 MPa** | EN ISO 683-1 | two makers' data sheets agree | [Shaft](job-shaft/README.md): fatigue, safety 1.58 of 1.5. With the thicker shaft that we recommend: no | 5 % |
| 13 | Endurance **0.5** × tensile, surface **4.51 S^−0.265**, size **1.24 d^−0.107** | Shigley, *Mechanical Engineering Design*, chapter 6 | web page that quotes it | the same | 6 % |
| 28 | Vessel of P355GH: **212 MPa** allowed in the wall (the smaller of yield / 1.5 and tensile strength / 2.4), **1.5 times** that in the middle of the wall beside an opening, **3 times** for the total | EN 13445-3, clause 6 and Annex C | memory | [Vessel on saddles](job-saddle/README.md): the nozzle is too thin as drawn, 380 of 318; with 20 mm it holds, 301 | 5 % for the 20 mm nozzle, 20 % for the one drawn |

## B. Not off by 20 %, but still unchecked

| | Value we used | Where to look | We had it from | What hangs on it | Use |
|---|---|---|---|---|---|
| 14 | Weld root in a loaded fillet weld: category **36** | EN 1993-1-9, Table 8.5 | a paper | Bracket: the welds crack, full penetration needed | 2.23 |
| 15 | Weld toe of a cross plate: category **80** | EN 1993-1-9, Table 8.5 | a paper | Bracket: the toe lasts | 0.70 |
| 16 | Fatigue curve: slope 3, limit 0.737 × category, γ_Mf **1.35** | EN 1993-1-9, 7.1 and Table 3.1 | help page | both | |
| 17 | Column: imperfection **0.49** (curve c), lean **1/200** with its reductions | EN 1993-1-1, Tables 6.1 and 6.2, 5.3.2 | both printed in [SS4 and P364](steel/README.md), seen on 1 January; that a cold-formed box takes curve c is printed in the [tube maker's manual](steel/README.md#is-it-right) | Platform, first design | 20 % moves the 0.93 by 0.01 |
| 18 | Sway counts below a critical factor of **10**, and the simple method ends at **3** | EN 1993-1-1, 5.2.1 and 5.2.2 | SteelConstruction.info; the 10 also printed in SS4 | Platform: 4.3 as first drawn, 9.0 as changed | |
| 19 | Hanger, flange: 4 M / m, and the second method with the washer | EN 1993-1-8, Table 6.2 | a paper | [Hanger](job-bolt/README.md): the flange holds | 0.87; flips at 13 % by the first method, not by the second (0.72) |
| 20 | Hanger, bolt: **0.9** f_ub A_s / **1.25** | EN 1993-1-8, Table 3.4 | memory | the bolt holds | 0.45 |
| 21 | Hanger, friction **0.3** and factor **1.25**, tightening 0.7 f_ub A_s | EN 1090-2, Table 17; EN 1993-1-8, 3.9 | memory | no slip | 0.78; flips below 0.24 |
| 22 | Tank, buckling under even pressure: C_θ **0.6** open, **1.25** with a ring | EN 1993-1-6, Annex D | a thesis | only a comparison with the model, which agrees | |
| 23 | Steel at 200 to 300 °C: **10 to 20 %** less stiff, yield not lower below 400 °C | EN 1993-1-2, Table 3.1 | memory | [Hot arm](job-hot-arm/README.md): wrapped, with the tank growing, it is overloaded | 1.26; with 20 % less stress still 1.01 |
| 24 | 6061-T6: yield **276 MPa** | MMPDS or ASTM B209. The guaranteed value may be lower, near 240 | memory | [Truck](job-truck/README.md): one shock | 0.54 |
| 25 | Transport by road **0.8 g** along, **0.5 g** across, times 1.35; the emergency stop with factor **1.0** | EN 12195-1; EN 1990, 6.4.3.3 | web page that quotes the first; the rest memory | [Machine frame](job-frame/README.md): stress in transport and stop | 0.62; holds |
| 26 | Flange: a fibre gasket needs a mean pressure of **2 ×** the pressure inside | ASME VIII-1, Appendix 2; for a European flange EN 1591-1 with the maker's values | memory | [Flange](job-flange/README.md): about 20 MPa there, 8 needed | 0.4 |
| 27 | Flange steel: yield **265 MPa** | EN 10028-2 or EN 10222-2, P265GH, by thickness | memory | the same: stress in the pipe 240 | 0.9; flips at 10 % |
| 29 | Anchors M24 of class 8.8: **203 kN** in pull, as number 20 | EN 1993-1-8, Table 3.4 | memory | [Column foot](job-foot/README.md): 140 of 203 kN; 194 with a plate of 25 mm | 0.69 |
| 30 | Weld of S355 to S355: **251 MPa** in the throat (470 or 490 over √3 × 0.9 × 1.25) | EN 1993-1-8, 4.5.3.3 | memory; see numbers 1 and 2 | Column foot: throat of 8 mm needed beside a 10 mm wall, so we ask for full penetration | no use factor |
| 31 | Anchors in cracked concrete: cone of **8.9 √f_ck h^1.5**, factor **1.5** | EN 1992-4, 7.2.1.4 | memory | Column foot: two anchors 192 mm deep hold 131 kN, 279 are needed. Even 50 % more would not do | 2.1 |

Number 19 stands here although it flips at 13 %: the measured hanger carried far more.

## C. Not from a code: the client has to say

Loads, sway and deflection limits, damping, friction class of the real faces, the shock of 20 g, 1.3 for the crane's jerk, safety 1.5 for the shaft. Each report lists its own.

## Read in the original, nothing to do

The truck's vibration table (MIL-STD-810H) and its fatigue curve (MMPDS-04), the shaft's shoulder factors (Noda and others), all published examples, all measurements. The jobs [post](job-post/README.md) and [channel](job-channel/README.md) use no code rule; their stresses are far below any yield value.

## When you have looked one up

Write the date, the edition and the value into its report in place of "unchecked", and take the row out here.
