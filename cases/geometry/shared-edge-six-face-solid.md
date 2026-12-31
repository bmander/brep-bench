+++
title = "A six-face solid assembled on shared edges"
tags = ["assembly", "shared-edge", "spline", "sew"]

[volume]
value = 77.4
exact = "height 3 times the mean of the end section areas, 24 and 27.6, since the width at fixed x is linear in z"

[area]
value = 111.99320423094012
exact = "no closed form: cad-kernel and OCCT agree to 3e-14; the mean of their values"
+++

A solid with six faces: a bottom rectangle from (-3, -2, 0) to (3, 2, 0), a top face at z = 3
whose boundary is the same rectangle with its long edges bowed outward, the cubic B-splines on
clamped uniform knots with control points (-3, ±2, 3), (-1, ±2.6, 3), (1, ±2.6, 3), (3, ±2, 3),
and four side faces joining corresponding bottom and top edges, the long sides ruled surfaces
through the bowed top edges, the short sides planar trapezoids. Each ruling of a long side joins
the points of its bottom and top edges with the same x, so it lies in a plane x = constant.

The twelve edges are each shared by exactly two faces as one definition: the solid is assembled
topologically on those shared edges, with no geometric sewing step and no tolerance widening.
A kernel that must sew may still pass by result, but the exported solid must be one closed
shell whose every edge is shared by exactly two faces.
