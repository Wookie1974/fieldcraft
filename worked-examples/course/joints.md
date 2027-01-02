# A short session on joints

> **In the official release v0.11.0:** ✔ works as written. Both models made and solved with it. [All pages](../release.md)

45 minutes: 10 of talk, 20 of work, 15 to compare. For after session 5 or 7, or by itself with people who know the program a little. **Runs on the official release v0.11.0;** the files were made and solved with it. AI-assisted.

**The aim:** nobody glues two parts again without asking whether the real ones are glued.

**Teaches:** [Which joint should I use?](../trust/which-joint.md) Print that page and hand it out at the end, not before.

## The story

The foot of a column under a pipe bridge. Post and plate are steel, the plate lies on concrete, four anchors hold it down. The wind blows, and the bridge is empty. The same model twice:

| Download | |
|---|---|
| **[1-glued.fieldcraft](joints/1-glued.fieldcraft)** | the plate is glued to the concrete |
| **[2-touching.fieldcraft](joints/2-touching.fieldcraft)** | the plate only touches the concrete |

Half of the foot is drawn, cut along the wind. So all forces are half: 25 kN push down, and one windward anchor of two is there.

## By hand first

On paper, before anybody opens a file. The wind turns the foot with 110 kN m. 50 kN push it down. The two windward anchors stand 190 mm from the middle.

**How hard must the anchors pull at least?** The concrete helps most if it pushes at the very edge of the plate, 250 mm from the middle: (110,000 − 50 × 250) / (190 + 250) = **222 kN for both, 111 for one.**

Write it down. Less than that is impossible.

## The exercise

Half of the group takes the first file, half the second. Don't say what the difference is.

1. *File*, **Open**, the file
2. *Workspace*, **Model**, then Steps tab, **Solve**. One or two seconds
3. Evaluate tab, **Reactions**. Write down the Z force of the set *ground*
4. The concrete must carry the 25 kN and whatever the anchor pulls. So **anchor = reaction − 25 kN**
5. *Deformed* **Show**, *Scale* **30**, and look from the side

**Then put both numbers on the board beside the 111.**

| | Glued | Touching |
|---|---|---|
| Force under the concrete | 28.2 kN | 161.9 kN |
| **The anchor pulls** | **3.2 kN** | **136.9 kN** |
| By hand, at least | 111 kN | 111 kN |
| The plate's windward edge rises by | 0.015 mm | 1.24 mm |
| The program warns | no | no |

<details><summary><b>What has happened</b></summary>

In the first model the concrete **pulls the plate down**. Glue can do that, concrete under a steel plate cannot. So the anchor has nothing to do, and who sizes it from this result takes one that is forty times too weak.

The program has solved both rightly. It was told "glued" in one and "touching" in the other.

**What gives it away:**

- the calculation by hand: 3 is less than 111
- the picture: a foot that is being turned over must open on one side
- the stress across the joint: *Contours* **Stress ZZ**. Under the windward edge it is positive in the glued model. Positive means pulled

</details>

## Questions for the group

1. The bridge is full now, and 500 kN push down with hardly any wind. Is glued still wrong? *(No. The plate is pressed everywhere, and both models give the same.)*
2. The post stands on the plate. Glued or touching? *(Glued: it is welded.)*
3. A lid on a pot with pressure inside, held by eight screws? *(Touching, with the screws in the model and tightened first.)*
4. Which model is the careful one? *(Neither. Glued is too kind to the anchors. Touching is harder on the plate.)*
5. Where does the program glue without being asked? *(When it meshes parts that touch: Partitioned Mesh and Auto Hex. The reply lists the joints.)*

## For the trainer

- **Step 2 of the second file** is a nonlinear step with contact. If somebody builds it again: *Iterations per increment* must be 100, with the 16 it starts with it may stop.
- The reaction sum leaves out springs, and the anchor is a spring. Here that helps. In another model it looks like a missing force ([case 8](../trust/silent.md)).
- The plate slides on the concrete without friction, held at one point, and two very soft springs hold the post until it has touched. Without our changes it needs that. [Why](../job-foot/README.md#what-fieldcraft-could-not-do).
- The mesh is coarse, so that it solves at once. In [the full job](../job-foot/README.md) with finer meshes the anchor pulls 140 kN.
- `joints/make.py` writes both files, `joints/make.py check` prints every number of this page.
