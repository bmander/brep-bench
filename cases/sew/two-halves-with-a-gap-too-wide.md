+++
title = "Two halves of a block separated beyond the sewing tolerance"
tags = ["sew", "gap", "planar"]
requires = "sew/two-halves-with-a-gap"
refusal = "open"
+++

The pieces are the two halves of the same 10 × 10 × 10 block, cut at
x = 5 − gap/2 and x = 5 + gap/2. The gap here is 2.5e-6 and the tolerance is
1e-6. Attempt the same operation as for the narrower gap, with the same tolerance.
The operation should decline to make a single solid, or leave its faces open or in more than one
shell; either is a refusal, `"declined": "open"` in the runner's reply (SPEC.md, "A runner"). An
implementation reports what the operation did, and does not decide from the gap whether to try it.
