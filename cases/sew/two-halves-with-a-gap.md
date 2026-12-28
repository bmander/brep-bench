+++
title = "Two halves of a block, sewn across a gap"
tags = ["sew", "gap", "refusal", "parameterized", "planar"]

[params]
gap = {value = 0.001, range = [0, 0.1], closed = "both", draw = {log = [0.0000001, 0.1]}}

[volume]
value = 1000.0
formula = "1000"
exact = "10³, the block the halves make when the gap is within tolerance and they are sewn"

[area]
value = 600.0
formula = "600"
exact = "6·10²"
+++

A block 10 × 10 × 10, from (0, 0, 0) to (10, 10, 10), presented as two halves: the half
x ≤ 5 − gap/2 and the half x ≥ 5 + gap/2, to be sewn into one solid across the facing planes
x = 5 ∓ gap/2.

At gap = 0 the halves meet exactly. For a gap within the sewing tolerance the sewn solid is the
block, the facing planes identified. For a gap beyond a sewing tolerance of 1e-6 the correct answer is a refusal
naming the gap: a solid healed across a gap it was not told to close, or two solids returned as
one, is wrong. The public instance is gap = 0.001; the case is graded at other gaps too
(SPEC.md, "A parameterized case"), and its implementations read `gap` from `BREP_BENCH_PARAMS`.
