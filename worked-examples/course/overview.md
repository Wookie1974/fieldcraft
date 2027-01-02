# What can you trust FieldCraft with?

> **In the official release v0.11.0:** ✔ works as written. Nothing to run. [All pages](../release.md)

FieldCraft is a free program that works out how a part bends, warms up or shakes before anybody builds it. It cuts the part into thousands of small blocks, the *elements*, and calculates from block to block. January 2027. AI-assisted.

## Today you can trust it with

| | Example | How close |
|---|---|---|
| **Solid parts under a steady load** | a bracket, a post, a shaft: how far it bends, how high the stress is | 1 to 3 %, in tight roundings 5 % |
| **Parts that shake** | a fan on a console: at which speed it shakes most, and how far | 1 % |
| **Thin sheet and tanks** | a channel, a water tank: stress, and the load at which a perfect wall would fold | 1 to 3 %, 5 to 6 % where the wall bends sharply |
| **Heat in solid parts** | an arm between a hot tank and a cold wall: how warm, and how hard it pushes | 1 to 3 % |
| **Round parts under pressure** | a cylinder: the stress, and the pressure at which it gives way | 1 % |

*Stress* is the force on each square millimetre of the material. Every steel has a stress above which it stays bent.

## Today you cannot trust it with

- **Welds, and how many years a part lasts.** You have to work these out beside the program.
- **Joints that hold by friction,** such as tightened bolts. The fix is written and waits to be taken in.
- **Frames of beams.** It shows how far they move but not the stress in them. And it cannot say when they fall over sideways.
- **Thin sheet that stays bent** or moves very far. The program refuses it.
- **Checking against a building or machine standard.** It knows none.

## The one thing to remember

**It can be wrong and not say so.** We know 76 such cases. The most common one: the blocks it starts with are too stiff, and a part that bends looks up to three times stiffer than it is. So today you will learn three habits:

1. **Choose blocks that can bend.** They are called *quadratic*.
2. **Work out one number by hand** before you press *Solve*.
3. **Make the blocks half as big once** and see whether the number stays.

## How do we know?

- **Exact answers.** For simple shapes the right answer is known from a formula. We compare with more than a hundred of them.
- **Measurements.** Real parts with gauges on them: a pipe elbow, a heated plate, a plate pressed until it buckled.
- **Twenty-three whole jobs,** done as for a client, each with a check by hand.
- **Two readers who did not know the program** followed the course. Every number came out as printed.

**What nobody has done yet:** no engineer has signed a real part with it, and nobody outside has checked our jobs. So treat its answer like a colleague's first draft: useful, and to be checked.

*For the trainer: [the proof behind each line](../trust/ready.md), [the 76 cases](../trust/silent.md), [what is missing](../gaps.md).*
