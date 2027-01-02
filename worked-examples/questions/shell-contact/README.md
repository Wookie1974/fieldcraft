# Shells that touch something: what it takes

Sheet metal on a bed, a vessel on its saddle, a bracket on a wall. 2 January 2027, develop 24a0926a. AI-assisted. **The shells are not handed in.** They are a trial on our fork, branch [`claude/shell-contact`](https://github.com/Wookie1974/fieldcraft/tree/claude/shell-contact).

**In short:** a shell that lies on a solid or on another shell, without friction and with small movements, needs about 130 lines on top of today's contact code. It gives the right answer in every case we could check. It also showed a fault that solids have today: a thin part that lifts off often does not solve. The cure is a few lines, and is now in our pull request [#2065](https://github.com/tangency-labs/fieldcraft/pull/2065).

## Who is next to it

| | |
|---|---|
| Steady loads, small movements | **nobody.** #1307 leaves contact of shells out |
| Steady loads, large movements | PR 1682 brings shells that turn far, and refuses contact for them |
| Impact | PR 2248 brings shells that touch, with friction. We follow its rules for sides, thickness and offset |
| The edge of a shell glued to a solid | #1722, PR 1894 |
| Beams in the same kind of step | PR 1677: it changes the same refusals, so whoever comes second must merge |

## What touches what

| Question | Answer in the trial |
|---|---|
| **Which side?** | The one you name. Side 1 is where the element's normal points, side 2 the other. Nothing is guessed |
| **Where is the surface?** | Half the thickness off the middle of the wall, with the section's offset counted in. So a 2 mm plate rests on a block when the middle of its wall is 1 mm above it |
| **What does the thickness do to the forces?** | Nothing. Without friction the pressure acts straight through the wall, and with small turns a point on its surface moves towards the other part exactly as the middle does. That is why this piece is small |
| **Which is main, which secondary?** | Both ways round work |
| **Where is this not exact?** | Where the two surfaces are not parallel: at the end of a saddle, say. The moment left out is the force times half the thickness times the sine of the angle between them |

**Friction is the next piece, and a bigger one.** It acts half a thickness off the middle, so it bends the wall, and the slip has to count the wall's turning. Force, moment, slip and the solver's own matrix must all get that arm. Until then it is refused.

**Still refused, each by name:** friction on a shell; large movements; a wall that yields; temperature; a second step that goes on from the first; curved shells of second order; ties; contact in an impact step. Shell on shell works too, [see below](#shells-on-shells).

## The checks

Steel, E 210,000 MPa. Plate, strip and tube were also turned by 63 degrees about a slanted axis, told in metres and in kN, and run with quads and triangles and with either part as main. Turning and units changed nothing in the digits shown; triangles, and the other part as main, up to half a per cent.

| Case | Known answer | Result |
|---|---|---|
| Plate of 2 mm resting on a block, 10 MPa on top, meshes that do not match | 10 MPa everywhere, no stress in the plate | 10.000000 at every node, in 18 variants, with the nodes in the middle, on the surface or between |
| Strip of 1 mm on a stiff bed, pressed down, pulled up at its end: it leaves the bed over 40 mm | end rises 0.12190 mm (beam on a stiff bed) | 98.6, 99.8, 100.0, 100.0 % with elements of 5, 2.5, 1.25, 0.6 mm |
| Tube of 2 mm, radius 50, in a cradle 0.3 mm wider, load on top | 0.2353 mm, [our own ring](ring.py) | 98.2, 100.6, 100.1, 99.9 % with 48, 90, 180, 360 elements round half of it |
| The same, its own weight | 0.2424 mm | 97.9, 100.8, 100.0, 99.8 % |
| The same in a cradle that fits exactly, load on top | 0.0660 mm | 103, 107, 102, 101 % |
| The same, its own weight | 0.0408 mm | 105, 111, 104, 101 % |
| [Vessel on a saddle](../../job-saddle/README.md#step-2b-the-vessel-only-lies-on-its-saddle) | force on the saddle; otherwise none | force right. Loose gives twice the stress of welded at the saddle's end |

The ring is a calculation of ours, without FieldCraft: 360 straight pieces that may not pass the cradle. Squeezed between two points it gives the textbook's 0.1488 P R³/EI and 0.3183 P R.

**Where it was weak: curved surfaces that fit exactly.** A mesh makes a round wall into flat facets. With 90 round half the tube a facet lies up to 0.008 mm inside the circle, and the tube itself moves only 0.066 mm. When the two meshes do not match, those little gaps are part of the answer. **So give both parts the same division round the bend,** or use finer elements. Solids have the same trouble.

## Shells on shells

Two flat shells may touch each other as well, each half its own thickness off its middle. All of this was run turned, in metres and in kN, with triangles, with either part as main, with normals the other way round, and finer.

| Case | By hand | Result |
|---|---|---|
| Two strips of 2 and 3 mm on each other, on two supports, pressure on the upper | both bend alike and share the load as their stiffness: 10.884 mm | 99.7 to 100.0 %; bending stress in both 99.6 to 100.2 % |
| Two strips clamped at one end, a force at the end of the upper | 2.1769 mm | 99.95 to 100.02 %. Stress at the clamp 95 to 99 %, as the elements there are 2.5 to 10 mm long |
| A tube of 2 mm in a tube of 3 mm, pressure inside | both grow 0.002451 mm | 99.9 to 100.0 % |
| the pressure between them | 0.577 of 1 MPa | 0.572 to 0.587 with quads. Triangles scatter: 0.53 to 0.67 |
| Two tubes of 2 mm pressed against each other along a line | 0.5317 mm | 183, 121, 105, 101 % with 24, 48, 96, 192 elements round half a tube |

- **Turn `line_search` on and give `max_iterations` 400.** Without them some of the strips did not solve: two thin parts that lie on each other leave the solver more to try out than one on a stiff bed. With both, every case solved.
- **Two round parts that touch along a line need a fine mesh there.** The facets beside the line stand off, and the solver averages that gap. With 48 elements round half a tube that is 0.1 mm, and the result is a fifth too large.
- The force between two strips that share a support cannot be read: at the support it may pass from one to the other or go straight down. Read the bending instead.

## What we met on the way

**1. A thin part that lifts off often does not solve, in solids too, on today's version.** The solver finds the edge of the contact by trying, a few nodes at a time. On the way the out-of-balance force rises and falls. Today it gives up after the second rise, or after 16 tries, and then halves the load, which cannot help: the edge lies at the same place for every load. The strip in hex8:

| Elements along the strip | Today | Today, with `max_iterations` 100 | With #2065 too |
|---|---|---|---|
| 20 | solves | solves | solves |
| 40 | 1 of 2 | solves | solves |
| 80 | neither | 1 of 2 | solves |
| 160 | neither | neither | solves |

*Two runs each, with either part as main.*

The cure, in [#2065](https://github.com/tangency-labs/fieldcraft/pull/2065): while contact nodes still open or close, do not give up because the force rises. Of 100 random strips 24 solve today, 53 with `max_iterations` 100, and all 100 with both. Of 369 other random contact jobs none is lost. A part that flies off for good still stops, after twice the time at most.

**Today, set `max_iterations` to 100** when a contact stops with "did not converge". It costs nothing where it is not needed.

**2. A part that does not touch yet has nothing to hold it.** A tube whose facet stops 0.01 mm above the cradle is "singular". A soft spring to the ground cures it: here 0.01 N/mm, a ten-thousandth of the tube's own stiffness.

**3. The sign of the offset is easy to get wrong, and nothing shows it.** It counts *against* the normal. Our own vessel had its saddle plate on the inside for a day. The app should draw shells with their thickness.

## Is it worth handing in?

Three pieces, in this order, each of use without the next:

1. **The cure** for parts that lift off: handed in, [#2065](https://github.com/tangency-labs/fieldcraft/pull/2065).
2. **The shell side without friction,** as here. To be settled first: PRs 1677 and 1682 change the same refusals.
3. **Friction,** once somebody needs it.

## Run it again

The scripts need a tool built from the branch, in `FC`.

| | |
|---|---|
| `plate_all.py`, `strip.py '{"max_iterations":100}'`, `tube.py`, `tube2.py` | the first six rows, seven minutes in all |
| `both.py` | shells on shells, two minutes |
| `solidstrip.py` | the strip in hex8, any version |
| `ring.py` | the ring by itself |
| `vessel.py 12`, `gaps.py` | the vessel; uses the model of the saddle job |
| `offs.py` | which way an offset counts |
