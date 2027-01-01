+++
title = "Two halves of a block, sewn across a gap"
tags = ["sew", "gap", "parameterized", "planar"]

[params]
gap = {value = 0.0000005, range = [0, 0.000001], closed = "both", draw = {log = [0.0000001, 0.000001]}}

[volume]
value = 1000.0
formula = "1000"
exact = "10³, the block the halves make, the gap within the sewing tolerance"

[area]
value = 600.0
formula = "600"
exact = "6·10²"
+++

A block 10 × 10 × 10, from (0, 0, 0) to (10, 10, 10), presented as two halves: the half
x ≤ 5 − gap/2 and the half x ≥ 5 + gap/2, to be sewn into one solid across the facing planes
x = 5 ∓ gap/2.

Omit the two faces at the gap and sew the ten remaining faces. The sewing tolerance
is 1e-6, and the gap is never wider. At gap = 0 the halves meet exactly. At any
other gap the sewn solid is still the block, one solid, the facing planes identified: two solids
returned as one is wrong. The public instance is gap = 5e-7; the case is graded at other gaps too
(SPEC.md, "A parameterized case"), and its implementations read `gap` from `BREP_BENCH_PARAMS`.
