# Portal frame, 30 m span

**Source:** *Steel Buildings in Europe, Single-Storey Steel Buildings, Part 4: Detailed Design of
Portal Frames*, Appendix D (steelconstruction.info, SBE_SS4).

**Task.** Pinned bases, 6 m to the eaves, 5° roof, frames 7.2 m apart. IPE 500 columns, IPE 450
rafters, haunches 3.02 m long cut from IPE 550. Load 1.35 G + 1.5 S: 9.59 kN/m on the roof plus
1.35 times self-weight, and 0.6 kN sideways at each eaves.

**Models.** Beams on the centre lines with the book's section properties, the haunch in 16
steps from its Table 2 (`beam.py`). Shells of all flanges, webs, haunch plates and stiffeners,
without root fillets (`shell.py`).

| | Book | Beams | Shells |
|---|---|---|---|
| Vertical reaction, kN | 168 | 167.2 / 167.7 | 165.9 / 166.3 (roof load only between the columns) |
| Horizontal reaction, kN | 116 | 121.7 / 122.9 | 123.7 / 124.9 |
| Column moment at the haunch, kNm | 610 / 616 | 642 / 648 | |
| Rafter moment at the eaves, kNm | 693 / 701 | 730 / 737 | |
| Rafter moment at the haunch end, kNm | 292 / 298 | 329 / 335 | |
| Largest sagging moment, kNm | 356 | 307 | |
| Eaves sway under 0.84 kN per column, mm | 1.6 | 1.36 | 1.34 |

**Differences.** The frame has one unknown, the thrust; every moment follows from it by statics.
- An independent virtual-work calculation (`own.py`) gives 122.28 kN, FieldCraft's beams 122.28 kN
  on average.
- Without any haunch the thrust is 113.5 kN and the sway 1.66 mm. The book's 116 kN and 1.6 mm lie
  close to that. A uniform haunch would need I ≈ 430 × 10⁶ mm⁴, a quarter more than the plain
  rafter, while the book's Table 2 has 2005 × 10⁶ mm⁴ at the column. The book does not say how its
  program modelled the haunch. Its eaves moment is about 5 % low and its sagging moment 16 % high.
- Shells sink 252 mm at the apex, beams of the same plates 275 mm. Centre-line beams ignore the size
  of the knee. With a rigid knee they give 238 mm, so the shells lie between, as they should.
