## What is missing in v0.11.0, and what to do

| Missing | Until then |
|---|---|
| Buckling of shells (*Buckling* refuses them, and beams) | model the thin part in hex20 bricks, one layer thick, as the [stiffened plate](plate/README.md) does |
| *Fatigue* | read the stress and use the curve of your standard by hand, as in [session 8](course/README.md#session-8-one-whole-job-and-what-you-may-sign) |
| A temperature typed as a formula | let the program work the temperature out: a step *Coupled temperature–displacement* with the hot and the cold faces, as the [heated plate](heated-plate/README.md) |
| Stiffness, conduction or expansion that change with temperature | two solves, with the values for cold and for hot, to see how much it matters |
| *Mass Properties* | the weight: a step with *Gravity*, and its reactions ([how](runway/README.md#build-it-in-the-app)) |
| The warning when a new mesh has moved a set of typed numbers | make sets by clicking faces and bodies, never by typing numbers, in a part that is meshed again |
| Values at a point for an earlier increment: *Probe* gives the last one, whatever *Frame* says | move the slider *Increment* and read the picture and its legend, or *Path* |
| A material library inside the *Material* form | type the values, and the stress-free temperature with them |
| Opening files saved by a newer version | save the file with the oldest version that has to read it. Newer ones open older files |

## How it was checked

The release was downloaded from its page, its checksum compared, and run on our server. The examples and jobs: their scripts on v0.11.0 and on develop 24a0926a, output compared line by line. The clicks: by a script that presses the words on the screen, in the window built from the release's own source, 1500 × 940 points. **Nobody has done them on a Windows computer yet.** The screen there should be the same, but that is not checked.

`marks.py` writes this page and the line at the top of each page.
