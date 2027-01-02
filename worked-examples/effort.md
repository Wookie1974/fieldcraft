# What a job takes: mesh, time, memory, accuracy

*For estimating work and for finding a job to start from. Measured on 2 January 2027 by running the jobs' scripts again, one at a time, on a server with 12 processor threads and 32 GB. AI-assisted.*

- **Forms** counts what has to be created, meshed and solved for one model: every material, set, load, step, mesh and solve. In the app each is one form or one button. Reading the results is not counted. About a minute each is our guess; nobody has timed it.
- **Time and memory** are for one run of the largest model named here, with its meshing. They are the computer's, not yours.
- **Difference** is against the hand calculation, an exact solution or a test, away from sharp corners.

## Your time

**Computing is rarely the problem.** Most models solve in under a minute. The work is in the questions: what holds the part, what to leave out, the calculation by hand, the second mesh, the report. We have no honest number for that: nobody has done one of these jobs by hand and timed it.

## Solid parts

| Job | Elements | Mesh that was needed | Unknowns | Forms | Time | Memory | Difference |
|---|---|---|---|---|---|---|---|
| [Lifting bracket](job-bracket/README.md) | hex20 | one element through each wall, 25 mm, half that near the plate | 29,000 | 74 for 5 load cases | 5 s | 0.5 GB | stress 1 %, movement 1 % |
| [Stepped shaft](job-shaft/README.md) | tet10 | rounding: 1.2 mm, 4 or more along it; keyway 0.6 | 193,000 | 45 | 2 min | 5 GB | movement 1 %, roundings 1 to 5 % |
| [Motor bracket](job-motor/README.md) | tet10 | 10 mm; rounding 2 to 3 mm | 204,000 | 35 | 2.8 min | 4.5 GB | bending 3 %, frequency within the range by hand |
| [Post on a base plate](job-post/README.md) | hex20 | one through a 5 mm wall | 142,000 | 21 | 12 s | 2.6 GB | stress 0 %, movement 1 % |
| [Fan on a console](job-fan/README.md) | hex20 | coarse is enough | 14,000 | 15 | 1 s | 0.2 GB | 0.1 % |
| [Bracket on a truck](job-truck/README.md), shaken | hex20 | 8 mm, two through the thickness | 81,000 | 17 | 13 s | 1.6 GB | first frequency 6 to 12 % off a rough hand value |
| [Shelf under a shock](job-shock/README.md) | hex20 | one layer for the static step, two after a step in time | 18,000 | 17 | 2 s | 0.4 GB | force 0.5 % |
| [Hot arm](job-hot-arm/README.md) | hex20 | one through a 4 mm wall | 35,000 | 41 | 1 s | 0.5 GB | force 3 % |
| [Messy supplier file](job-cleanup/README.md) | hex20 | by the program | | 25 steps | 23 s, not measured again | | 0 to 2 % |

## Round parts, as a slice

| Job | Elements | Mesh that was needed | Unknowns | Forms | Time | Memory | Difference |
|---|---|---|---|---|---|---|---|
| [Hydraulic cylinder](job-cylinder/README.md) | quad8 | 8 along the rounding | 5,400 | 19 | 1 s | 0.1 GB | 0.1 %, bursting 0.5 % |
| [Hub on a shaft](job-hub/README.md), fit only | quad4 | 2 mm; finer for the stress | small | 20 | 1 s | | pressure 0.1 % |

## Thin parts in shells

| Job | Elements | Mesh that was needed | Unknowns | Forms | Time | Memory | Difference |
|---|---|---|---|---|---|---|---|
| [Sheet-metal channel](job-channel/README.md) | quad4 | 2 to 4 mm on a 40 mm flange | 122,000 | 18 | 5 s | 1 GB | stress 2 %, movement 2 % |
| [Machine cover](job-cover/README.md) | quad4, hex20 to compare | shells 20 mm; 10 for the stress | bricks: 225,000 | 32 | bricks 50 s; shells 10 s | bricks 3.9 GB | 2 % |
| [Water tank](job-tank/README.md) | quad4 | a sixtieth of the height, **8 mm at the foot** | 125,000 | 10 | 3 s | 2.4 GB | hoop 1 %, foot 6 % |
| [Frame under a pump](job-frame/README.md) | quad4 | 10 mm on an 80 mm tube | 110,000 | 80 for 15 solves | 24 s | 3.6 GB | foot forces 7 to 10 % |
| [Platform](job-platform/README.md) | quad4 | 25 mm; 15 at a corner | 153,000 | 56 for 8 solves | 29 s | 1.8 GB | buckling 4 to 9 % |
| [Hot pipe](job-pipe/README.md) | quad4 and beams | **48 round the pipe** in the elbow | 83,000 | 16 | 22 s | 1.7 GB | forces 3 to 5 % |
| [Vessel on saddles](job-saddle/README.md) | quad4; nozzle in hex20 | 10 mm at the saddle; nozzle 3 mm | nozzle 109,000 | 26 | 3 s | 1.8 GB | wall 2 %; saddle only the order |

## Parts that touch

**Plan ten times as much here.** Few unknowns, but every load step is solved many times, and a wrong start gives no result at all.

| Job | Elements | Mesh that was needed | Unknowns | Forms | Time | Memory | Difference |
|---|---|---|---|---|---|---|---|
| [Lug on a pin](job-lug/README.md) | hex8, good bending | 60 round half the hole; 96 for the pressure | 50,000 | 18 | 6 s | 0.5 GB | pressure 3 %, stress beside it 0.5 % |
| [Hanger on two bolts](job-bolt/README.md) ◇ | hex8, good bending | three or more layers in the flange | 7,700 | 42 | 1 min | 0.3 GB | see the page |
| [Column foot](job-foot/README.md) ◇ | hex20 | 20 to 30 mm | 18,000 | 29 | 30 s; twice as fine 13 min | 0.6 GB | edge pressure 2 to 3 % |
| [Flange with a gasket](job-flange/README.md), glued ◇ | tet10 | 8 mm | 202,000 | 40 | 2.5 min | 5.8 GB | two kinds of model within 8 %; simple ring theory 1.8 times too high |
| [Hub, turned until it slips](job-hub/README.md) ◇ | hex8, good bending | 32 round the shaft | 21,000 | 52 | 7 min | 0.8 GB | see the page |
| [Snap-fit hook](job-clip/README.md) ◇ | hex8, good bending | 24 along, 4 through | 1,400 | 21 | 22 s | 0.1 GB | force 1 to 2 %, push 10 % |

*Good bending* is the switch *Incompatible modes*. **◇** ran with a tool built from our branches, not with the official release. What the release does there: [the list](release.md). The channel, the tank and the platform ran on *develop*, for the buckling or the quad mesh.

## Which one to start from

| Your part | Start from |
|---|---|
| Milled or cast, from a STEP file | [motor bracket](job-motor/README.md) |
| Turned | [shaft](job-shaft/README.md), or as a slice the [cylinder](job-cylinder/README.md) |
| Folded sheet | [cover](job-cover/README.md) |
| Welded from plates and tubes | [frame](job-frame/README.md); the weld itself in the [lifting bracket](job-bracket/README.md) |
| On bolts that may open or slip | [column foot](job-foot/README.md), [hanger](job-bolt/README.md) |
| With a motor or fan on it | [fan](job-fan/README.md), [motor bracket](job-motor/README.md) |
| Hot on one side | [hot arm](job-hot-arm/README.md) |
| Under pressure | [vessel](job-saddle/README.md), [cylinder](job-cylinder/README.md) |

## Four rules from the table

1. **Up to 100,000 unknowns in hex20 or 200,000 in shells: seconds, and under 4 GB.** Any office computer does that.
2. **Tetrahedra cost more,** in time and in memory: 370,000 unknowns took 11 GB and 7 minutes. Above the limit the program refuses and says so.
3. **A rounding needs four elements along it.** The rest of the part can be five times coarser.
4. **A difference above 5 % was most often the hand calculation,** not the mesh: a held end that gives way, a neighbour that helps, a factor for the wrong shape. Find out which before you trust either.
