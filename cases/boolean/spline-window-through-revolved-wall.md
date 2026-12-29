+++
title = "A spline window cut through a revolved wall"
tags = ["boolean", "cut", "spline", "revolution", "curved-edge", "seam"]
settled = false
+++

An annulus about the z axis: inner radius 2, and its outer wall a surface of revolution whose
generatrix is the cubic B-spline
with control points (3, 0), (3.35, 1), (3.4, 2), (3.35, 3) and (3, 4) in (radius, z) on clamped
uniform knots, flat top and bottom at z = 4 and z = 0.

Cut a window through the wall on the +x side, where the wall's seam lies: the solid swept along
x from x = 1, inside the bore, to x = 5 by the loop in the plane x = 1 whose sides are cubic
B-splines on clamped uniform knots, control points (y, z) = (-0.6, 1.2), (-0.2, 1.0), (0.2, 1.0),
(0.6, 1.2) below and (0.6, 2.8), (0.2, 3.0), (-0.2, 3.0), (-0.6, 2.8) above, closed by straight ends. Subtract
it from the annulus.

The window's rim on the outer wall is a closed curve lying on the revolved surface, crossing
its seam, neither planar nor a section by a plane; the window breaks into the bore, so the rim
on the inner cylindrical wall is a second closed curve. Nothing else changes.
