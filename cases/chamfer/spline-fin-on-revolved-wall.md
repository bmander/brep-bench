+++
title = "A spline-sided fin on a revolved wall, its roots chamfered"
tags = ["chamfer", "spline", "revolution", "curved-edge", "concave", "union"]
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

Chamfer the two root edges where the fin's spline sides meet the revolved wall, with a leg of
0.05 on each face. Nothing else changes.

The chamfer is the ruled surface whose rulings lie in the planes square to the root edge. In each
such plane the ruling is the straight line between two points, each 0.05 in a straight line (the
chord, not the arc along the face) from the edge's point there: one on the spline side and one on
the revolved wall. The chamfer fills the corner between the two faces up to that surface.

Each chamfer ends flush with the fin's flat top and bottom, in the planes z = 1 and z = 3. The wall
slopes there, so the plane square to a root edge at its end leans out of those planes: the chamfer
runs on past the edge's end, along the curve where the wall meets the spline side continued upright,
and the planes z = 1 and z = 3 cut it off.

No ball rolls here, but the chamfer runs along the same root edges as the rounded twin's,
`fillet/spline-fin-on-revolved-wall`.

To check the root geometry in the exported STEP, run
`python3 harness/check_spline_fin.py chamfer path/to/result.step` with the optional OCCT Python
bindings. The checker samples the two leg endpoints and three points between them in seven
normal sections on each root, from near the bottom trim through the equator to near the top trim.
It reports the maximum distance to the exported boundary for each root in each section and
fails if any sample exceeds `1e-6`.
