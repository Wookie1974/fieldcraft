# The smallest example for each open question

Six questions wait for a maintainer. Each has a model as small as we could make it, for `fieldcraft-cli run NAME.json --results`. [`make.py`](make.py) writes them and prints what comes out. AI-assisted.

| Issue | File | Shown on develop f849ffb0 | Right |
|---|---|---|---|
| [#2203](https://github.com/tangency-labs/fieldcraft/issues/2203) past yield | `2203.json` | 1,004 MPa in steel that yields at 250 | it collapses at three eighths of the load |
| #2203 bends far | `2203-turns.json` | 397 mm | 241 mm (Bisshopp and Drucker) |
| [#2274](https://github.com/tangency-labs/fieldcraft/issues/2274) no contact | `2274.json` | one block 3 mm inside the other, reaction 0 | they touch |
| [#2259](https://github.com/tangency-labs/fieldcraft/issues/2259) rib drawn as a beam | `2259.json` | sinks 0.29 mm | 0.09 mm |
| [#1908](https://github.com/tangency-labs/fieldcraft/issues/1908) curved tet10 | `1908.json` | an even stress is off by 0.9 % | exact |
| [#1939](https://github.com/tangency-labs/fieldcraft/issues/1939) warm pin in a ring | `1939.json`; `1939-right.json` with equal divisions | 0 N; 5,762 N | 5,758 N (Lamé) |
| [#2005](https://github.com/tangency-labs/fieldcraft/issues/2005) IPE 200 twisted | `2005.json` | 0.0237 rad | 0.0181 rad |

## Exact cases for a tightened bolt

[`882/bolt_cases.py`](882/bolt_cases.py) is for whoever builds the bolt pretension of [#882](https://github.com/tangency-labs/fieldcraft/issues/882): one bolt that is tightened and then pulled until the joint opens, and two bolts tightened one after the other. All forces are known by hand. Today the shank has to be cooled instead; that gives them within 0.3 %. The [random bolted joints](../trust/random/bolt.py) and the [measured joint](../job-bolt/README.md#step-1-what-does-the-bolt-take) go further.

[`1307/`](1307/README.md) holds cases for thin sheets with large movements, for [PR #1682](https://github.com/tangency-labs/fieldcraft/pull/1682): a round plate and a strip with exact values, a hemisphere, a slit ring and a real machine cover from fine brick meshes.
