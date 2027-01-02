# Is the number on the screen the right one?

> **In the official release v0.11.0:** ◐ works with a change. Written for develop; not read again on the release. [All pages](../release.md)

Every place where a result is read, against an exact solution or the solver's own values. 31 December 2026, develop 816c2382 with our open pull requests. AI-assisted.

**In one sentence:** what you read is what was solved, and the same number appears in the window, the tables, the exports and through scripts. Look twice at six things: the stress of a **step in time**, the largest stress of **shells**, where **two materials or thicknesses meet**, in a **sharp corner**, with **beams** in the model, and the displacement of a **shaken** part.

| You read | Compared with | Result | Take care |
|---|---|---|---|
| Largest and smallest in the legend | bent bar by hand; the solve's own reply | same number, same node | a sharp corner has no true largest value ([rule 5](rules.md#5-a-sharp-inner-corner-has-no-real-peak-stress)) |
| A legend range you set yourself | switched from MPa to psi and back | converted: 80 MPa is 11,603 psi | |
| Colours | the legend | right with PR 1958; about one band off without | read numbers with *Probe* |
| *Probe* at a point between nodes | bent bar by hand | gives the **nearest node** and how far away it is: 30.00 at x = 50, where 29.28 is right at 51.2 | read the distance beside it |
| Path plot in a solid | the same bar | 29.28, exact between nodes too | refused for shells, with a reason |
| Principal stress | a point in pure shear, and the bar | right, largest first | principal directions are not shown anywhere |
| Safety factor | 235 / 61.09 by hand | 3.847, right | from yield only; beams are left out |
| Support forces and moments | 100 N and 10,000 N mm by hand | exact | moments of shells and beams need PR 1956 |
| Stress at a node | the elements around it | the average. In an even mesh the difference is small; it is large in corners | *Element results* in *Probe* gives each element |
| Where two **materials** meet | two bonded strips that expand differently: ±100 MPa | the node shows **0**, the largest given is 50 | nothing was said; PR 1956 now names the element and its stress |
| Where two **thicknesses** meet | a sheet of 1 and 2 mm: 10 and 5 MPa | the node shows 7.5; the largest, 10, is right one node further. In bending 27 instead of 30 | the same warning, from 5 % on |
| Shell, top and bottom | bent and pulled strip: 90 and −30 | contours and *Probe* show the top only; *Element results* both | PR 1956 warns; draft PR 1940 shows the larger |
| Section forces of beams and shells | by hand | right | earlier round |
| Magnification of the moved shape | scale 1, 10 and automatic | right, and the panel writes the factor | automatic can be hundreds of times |
| Frequency and buckling shapes | – | no unit, and says *normalised* | only the shape means something |
| **Shaken part** (harmonic step), *Displacement magnitude* | the amplitude at resonance | **0.19 mm where the end swings 4.61.** It is the position at one moment | the first picture shows the amplitude and is right. With PR 1956 the other one says that it is not the amplitude |
| **Stress in a step in time** (*implicit dynamic*, a shock) | the static step it settles to; a shelf bent twice as far as by its still weight | **2.3 MPa where about 20 are right.** Each moment keeps one mean stress per element, which hides the bending inside it | nothing was said; PR 2350 warns with the ratio. Take the stress from a static step times the ratio of the movements ([case 65](silent.md)) |
| Movement and forces in steps in time | history by hand | right for the moment shown | the legend is of **that moment**, not of the worst one; use *XY Plot* |
| Difference of two steps | by hand | right | |
| A result after the model was changed | – | marked as old in the window; tables refuse; a saved picture warns with PR 1956 | solve again |

**The same number everywhere.** Contour, *Probe*, XY plot, CSV, VTU file and script were compared for 39 combinations of element and analysis, and every table again in five unit systems. No difference. The one thing that changes with the units is the size of a frequency shape, which has no meaning.

**Not checked, because it is not in FieldCraft yet:** the report (PR 1898), the envelope over load cases (PR 1670), forces on a cut (PR 2215). They come from other contributors, and we have not run their code. Our own limit check over all load cases is on the fork branch `claude/load-case-tools`, and there each value is the one of the contour, but for shells, where it reads both faces.
