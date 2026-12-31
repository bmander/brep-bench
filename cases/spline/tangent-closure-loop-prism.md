+++
title = "A prism on a loop closed tangent at both ends"
tags = ["spline", "tangent", "g1", "composite", "prism"]

[volume]
value = 53.90601808649749
exact = "no closed form: cad-kernel and OCCT, each built from this description alone, agree to 3e-14; the mean of their values"

[area]
value = 103.98186829830623
exact = "volume plus twice the loop perimeter: two parabolic side lengths in closed form and four cubic Bézier lengths by quadrature (#437)"
+++

A loop in the plane: two spline sides, the lower through (0, 0), (3, -0.4), (6, -0.4) and (9, 0),
the upper through (9, 2), (6, 2.4), (3, 2.4) and (0, 2), each the one cubic
polynomial in x through its four points, with no inner knot. The loop is closed at each end by a composite cubic curve of two segments meeting at an
apex, (-1, 1) at the left and (10, 1) at the right, tangent to the spline side it leaves, tangent
to the spline side it joins, and tangent-continuous at its apex, where its tangent is vertical.
Each closure segment is a cubic Bézier curve: from its junction, its first control point 1 unit
along the side's end tangent, its second control point 1 unit from the apex along the vertical,
to the apex.

Extrude the loop from z = 0 to z = 2.

The solid's side faces meet tangent along the upright edges over the four side-to-closure
junctions and over the two apexes: the boundary curve is tangent-continuous everywhere, though
its curvature jumps at the junctions. A kernel that smooths the junctions away, or splits a face
there, builds a different solid.
