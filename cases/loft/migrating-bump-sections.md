+++
title = "A loft through sections whose bump migrates"
tags = ["loft", "spline", "sections", "curvature"]
settled = false
+++

A loft from z = 0 to z = 4 through three sections, each a loop in its plane: the bottom the
segment from (-3, 0) to (3, 0), the sides the segments up to y = 2 at x = ±3, and the top a
cubic B-spline on clamped uniform knots with control points (-3, 2), (-1.5, 2 + h₁), (0, 2 + h₂),
(1.5, 2 + h₃), (3, 2), where the bump heights (h₁, h₂, h₃) are (1.2, 0.3, 0) at z = 0,
(0.3, 1.2, 0.3) at z = 2 and (0, 0.3, 1.2) at z = 4: the bump, and with it the section's
curvature concentration, migrates from the left of the top edge to the right as z rises.

The loft is the smooth surface through the three section loops, capped by the section planes at
z = 0 and z = 4. No single parameterisation of the top edge suits all three sections: a loft
that matches sections by parameter alone shears the bump sideways, and one that refits sections
to a common knot vector must say what it did to the section curves.
