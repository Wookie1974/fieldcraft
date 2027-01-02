# What the program won't tell you

> **In the official release v0.11.0:** ✔ works as written. All five models made and solved with it. [All pages](../release.md)

Five models that look finished and are wrong. FieldCraft solves each without a word about it, the official release v0.11.0 and still our version with all our changes. They are the five of [the 17 that stay silent](../trust/rules.md#what-it-still-does-not-tell-you) that a beginner meets first. Two minutes each: open, solve, look, and work out one number. AI-assisted.

**The same five clicks for all.** Download the file (the link, then the *Download* button) and then:

1. *File*, **Open**, the file
2. *Workspace*, **Model**
3. Steps tab, **Solve**. It takes a second and shows the result
4. In the *Results* panel tick *Deformed* **Show**, take the tick off *Scale* **Auto**, write **1** and press Enter. Now you see the real movement
5. Write down what the program says. For the movement choose *Contours* **Displacement magnitude**. Then read on

**For the trainer:** let them answer the question before they open the box below it. One of these opens a session well, between the exercises.

---

## 1. Stronger than steel

**[1-yield.fieldcraft](five/1-yield.fieldcraft).** A bar of ordinary steel, 200 mm long, 10 × 10 mm, held at one end. 1,000 N push down on the other.

| The program shows | |
|---|---|
| Largest stress | 1,215 MPa |
| The end sinks | 15.2 mm |

**Question:** may this go into the report?

<details><summary><b>Answer</b></summary>

No. This steel stays bent from 250 or 355 MPa on, and at about 500 it breaks. The bar would fold long before. The program was asked for a *linear* step, and there the steel is elastic for ever: twice the load, twice the stress, without end.

By hand: 6 × 1,000 × 200 / 10³ = 1,200 MPa. So the program has solved it rightly. The question was wrong.

**Catch it:** write the yield stress on your sheet *before* you solve. Is the number in the legend higher, then it is no result.

</details>

## 2. Fifty MPa and already gone

**[2-buckling.fieldcraft](five/2-buckling.fieldcraft).** A strut, 500 mm long, 10 × 10 mm, held at one end, pressed along its length with 5,000 N. Two results stand in the *Browser* after the solve: click **Push** first.

| *Push* shows | |
|---|---|
| Largest stress | 53 MPa |
| It gets shorter by | 0.12 mm |

**Question:** a fifth of what the steel can take. Is it safe?

<details><summary><b>Answer</b></summary>

Click **Buckling**. λ = 0.35: it gives way sideways at 0.35 times this load, at 1,733 N. By hand (Euler): π² × 210,000 × 833 / (4 × 500²) = 1,727 N.

The step *Push* cannot know it. It only looks at how the straight strut is squeezed. Without the second step, which somebody has to ask for, nothing would have told you.

**Catch it:** is anything thin and pressed? A strut, a plate, the wall of a tank? Then add a *Buckling* step, always. λ below 1 means it has already failed, and by hand one wants far more than 1.

</details>

## 3. The strip that grows

**[3-bends-far.fieldcraft](five/3-bends-far.fieldcraft).** A strip of spring steel, 400 mm long and 2 mm thick, held at one end. 25 N push down on the other. Click **Linear** in the *Browser*.

| *Linear* shows | |
|---|---|
| The end sinks | 378 mm |
| Largest stress | 1,501 MPa |

**Question:** look at the picture at scale 1. How long is the strip now?

<details><summary><b>Answer</b></summary>

About 550 mm, from 400. Its end went straight down and did not come nearer, so the strip was stretched on paper. No strip does that.

Click **Large**: the same with *Nonlinear geometry*. The end sinks 254 mm and comes towards the wall, the largest stress is 1,140 MPa. The linear step was half as much again too far.

**Catch it:** look once at **scale 1**. The program draws the movement larger or smaller by itself. If you can see the part bend at scale 1, or if it got longer, take a nonlinear step with *Nonlinear geometry* on.

</details>

## 4. The stress that never settles

**[4-corner-coarse.fieldcraft](five/4-corner-coarse.fieldcraft)** and **[4-corner-fine.fieldcraft](five/4-corner-fine.fieldcraft).** An L-shaped sheet, held at the top, 1,000 N down on its arm. The same sheet twice, only the elements are eight times smaller in the second. Open both.

| | Coarse | Fine |
|---|---|---|
| Largest stress | 34.8 MPa | 82.9 MPa |
| Largest movement | 0.0664 mm | 0.0685 mm |

**Question:** the fine mesh is the better one. So is it 82.9?

<details><summary><b>Answer</b></summary>

No. With the next finer mesh it is 114, and so on without end. In a sharp inner corner the exact stress is infinite, so every mesh shows another number. Real parts have a radius there, or a weld.

What can be used: the movement, and the stress a little beside the corner. At 10 mm it is 12.2 and 11.3 MPa.

**Catch it:** where does the mark *Max* sit? In a sharp inner corner, under a single loaded node, at the edge of a support? Then the largest stress is no result. Draw the radius, or read beside it.

</details>

## 5. A block goes through a table

**[5-no-contact.fieldcraft](five/5-no-contact.fieldcraft).** A steel block stands on a steel table and is pressed down by 3 mm. Press **Reaction sums** in the *Results* panel too.

| The program shows | |
|---|---|
| Largest stress | 0 (the legend has numbers like 1.8e-10: that is nothing) |
| Force on the table | 0 N |
| The release adds a line, *loads and reactions differ by 3.4e-9* | that is rounding, and says nothing about the block |

**Question:** how hard does one have to push?

<details><summary><b>Answer</b></summary>

Very hard: 3 mm into solid steel would take many tonnes, and both would yield. The program says 0 N, because nobody told it that the two touch. At scale 1 the block stands 3 mm deep in the table.

For the program two parts are strangers until one joins them: glued (*tie*), or touching (*contact*). That they lie on each other in the drawing does not count.

**Catch it:** is the force you put in also the force that comes out? A part that is pressed and has no stress is the sign. And look from the side at scale 1.

</details>

---

## The five habits

1. The **yield stress** stands on my sheet before I solve.
2. Anything thin and pressed gets a **buckling** step.
3. I look once at **scale 1**.
4. I look where **Max** sits.
5. The **forces** that go in come out again.

**Checked:** the files were opened, solved and read in the program's own window by a script on 1 January 2027, on *develop*, and made, solved and partly clicked again on 2 January with the release v0.11.0; every number is as printed. [`five.py`](five/five.py) makes the files again and prints the numbers. Nobody has timed the two minutes with a hand on the mouse yet.
