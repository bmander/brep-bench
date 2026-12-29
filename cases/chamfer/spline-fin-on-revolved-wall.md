+++
title = "A spline-sided fin on a revolved wall, its roots chamfered"
tags = ["chamfer", "spline", "revolution", "curved-edge", "concave", "union"]
settled = false
+++

An annulus about the z axis: inner radius 2, and its outer wall a surface of revolution whose
generatrix is the cubic spline, parameterized by z, through (3, 0), (3.35, 1), (3.4, 2), (3.35, 3) and (3, 4) in
(radius, z), flat top and bottom at z = 4 and z = 0. The wall bulges out to radius 3.4 at its
middle height and comes back to radius 3 at both ends.

A fin stands out of the wall: in plan its profile runs from x = 2.5 to x = 5, its two sides the
cubic splines, parameterized by x, through (2.5, ±0.3), (3.5, ±0.45), (4.5, ±0.45) and (5, ±0.3), closed by straight
ends, extruded from z = 1 to z = 3 and united with the annulus. The fin's root starts inside the
annulus, so each spline side crosses the revolved wall and meets it along a curved edge that is
neither a circle nor a generatrix, bowing with the wall's bulge between z = 1 and z = 3.

Chamfer the two root edges where the fin's spline sides meet the revolved wall, with a leg of
0.05 on each face. Nothing else changes.

The chamfer is the flat ruled between the curve 0.05 from the root edge on the spline side and
the curve 0.05 from it on the revolved wall. No ball rolls here, but the wall-side curve is an
offset curve on a surface of revolution, so the case asks for the same offset read as the
rounded twin, fillet/spline-fin-on-revolved-wall.
