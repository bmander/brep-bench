+++
title = "A loft through sections whose bump migrates"
tags = ["loft", "spline", "sections", "curvature"]

[volume]
value = 57.15
exact = "the section area A is quadratic in z, so its integral is 2(A(0) + 4 A(2) + A(4))/3"

[area]
value = 93.340619817098
exact = "40 for the bottom and two straight sides, plus the two end section areas and quadrature of the top surface Jacobian over each knot span"
+++

A loft from z = 0 to z = 4 through three sections, each a loop in its plane: the bottom the
segment from (-3, 0) to (3, 0), the sides the segments up to y = 2 at x = ±3, and the top a
cubic B-spline on clamped uniform knots with control points (-3, 2), (-1.5, 2 + h₁), (0, 2 + h₂),
(1.5, 2 + h₃), (3, 2), where the bump heights (h₁, h₂, h₃) are (1.2, 0.3, 0) at z = 0,
(0.3, 1.2, 0.3) at z = 2 and (0, 0.3, 1.2) at z = 4: the bump, and with it the section's
curvature concentration, migrates from the left of the top edge to the right as z rises.

The loft is one smooth surface over each edge of the loop, capped by the section planes at z = 0
and z = 4. It joins the points of the three sections at equal curve parameter, the top edges all
on the same knots and each segment uniform along its length, and through each such three points it
runs as the one curve quadratic in z: S(u, z) = S₀(u)(z − 2)(z − 4)/8 − S₂(u)z(z − 4)/4 +
S₄(u)z(z − 2)/8, where S₀, S₂ and S₄ are the sections at z = 0, 2 and 4.
