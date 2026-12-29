+++
title = "A revolved annulus grown by a quarter"
tags = ["offset", "grow", "revolution", "spline", "round-join"]
settled = false
+++

An annulus about the z axis: inner radius 2, and its outer wall a surface of revolution whose
generatrix is the cubic spline, parameterized by z, through (3, 0), (3.35, 1), (3.4, 2), (3.35, 3) and (3, 4) in
(radius, z), its one inner knot at z = 2 (the "not-a-knot" spline), so that at height z its radius
is 3.4 − 0.05·|z − 2|³, flat top and bottom at z = 4 and z = 0. Grow it by 0.25: every point within 0.25 of
the annulus.

The grown solid is itself a solid of revolution. Its meridian profile is the annulus's profile
grown by 0.25 in the meridian plane, round joins at the corners, and the part of the profile
nearest the axis comes to radius 1.75. The grown outer wall is the offset of the revolved wall,
itself a surface of revolution whose generatrix is the offset of the spline generatrix in the
meridian plane.

**As a set:**

$$A \oplus B_{0.25}$$

where A is the annulus.
