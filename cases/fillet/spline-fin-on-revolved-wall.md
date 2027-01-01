+++
title = "A spline-sided fin on a revolved wall, its roots rounded"
tags = ["fillet", "spline", "revolution", "curved-edge", "concave", "union"]
settled = false
+++

An annulus about the z axis: inner radius 2, and its outer wall a surface of revolution whose
generatrix is the cubic spline, parameterized by z, through (3, 0), (3.35, 1), (3.4, 2), (3.35, 3)
and (3, 4) in (radius, z), its one inner knot at z = 2 (the "not-a-knot" spline: a single cubic from
z = 0 to 2 and another from z = 2 to 4, their first two derivatives equal there). At height z its
radius is therefore 3.4 − 0.05·|z − 2|³. The annulus has a flat top and bottom at z = 4 and z = 0.
The wall bulges out to radius 3.4 at its middle height and comes back to radius 3 at both ends.

A fin stands out of the wall: in plan its profile runs from x = 2.5 to x = 5, each of its two sides
the one cubic polynomial in x through its four points, (2.5, ±0.3), (3.5, ±0.45), (4.5, ±0.45) and
(5, ±0.3), with no inner knot:
y = ±(0.3 + 0.15(x − 2.5) − 0.075(x − 2.5)(x − 3.5) − 0.05(x − 2.5)(x − 3.5)(x − 4.5)).
The profile is closed by straight ends, extruded from z = 1 to z = 3 and united with the annulus.
The fin's root starts inside the annulus, so each spline side crosses the revolved wall and meets it
along a curved edge that is neither a circle nor a generatrix, bowing with the wall's bulge between
z = 1 and z = 3.

Round the two root edges where the fin's spline sides meet the revolved wall, to radius 0.05.
Nothing else changes.

The round is the surface a ball of radius 0.05 sweeps as it rolls along each root edge touching
both the spline side and the revolved wall. The ball's centre runs at distance 0.05 from each
face, so its path lies on the offset of the revolved wall, itself a surface of revolution whose
generatrix is the offset of the wall's generatrix in the meridian plane.

Each round ends flush with the fin's flat top and bottom, in the planes z = 1 and z = 3. The wall
slopes there, so the ball's section at the end of a root edge leans out of those planes: the ball
rolls on past the edge's end, touching the wall and the spline side continued upright, and the
planes z = 1 and z = 3 cut the round off.

To check the actual root geometry at z = 2, run
`python3 harness/check_spline_fin.py fillet path/to/result.step` with the optional OCCT Python bindings.
