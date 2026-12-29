+++
title = "A ruled sheet tangent to a revolved wall along its generatrix"
tags = ["tangent", "ruled", "revolution", "spline", "union", "curved-edge"]

[volume]
value = 103.92713416821673
exact = "no closed form: cad-kernel and OCCT agree to 6e-13; the mean of their values"

[area]
value = 207.99971136997096
exact = "no closed form: cad-kernel and OCCT agree to 3e-11; the mean of their values"
+++

An annulus about the z axis: inner radius 2, and its outer wall a surface of revolution whose
generatrix is the cubic B-spline with control points (3, 0), (3.35, 1), (3.4, 2), (3.35, 3) and
(3, 4) in (radius, z) on clamped uniform knots, flat top and bottom at z = 4 and z = 0.

Against the wall stands a fin: the solid swept along y from y = 0 to y = 2 by the profile in the
plane y = 0 bounded below by z = 0 from x = 3 to x = 5, on the right by x = 5, above by z = 4,
and on the left by the same generatrix spline, x as a function of z. Behind it the fin
has a root, the block from (2.5, −1, 0) to (5, 0, 4), whose side x = 2.5 lies inside the annulus.
Unite the fin and its root with the annulus: the three are one solid, joined through the root.

The fin's left face is the ruled sheet the generatrix sweeps along y. It meets the revolved wall
along the generatrix itself, the curve in the plane y = 0, and there the two faces are tangent:
the sheet's tangent plane along that edge is spanned by the generatrix's tangent and the y
direction, which is also the wall's tangent plane there, the wall's circumferential direction
at y = 0 being y itself. The union is tangent along a curved edge that is neither a circle nor
a straight line, and for y > 0 the fin otherwise stands clear of the wall.
