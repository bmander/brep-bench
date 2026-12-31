+++
title = "A block bored three ways, hollowed until its cavity falls into eight"
tags = ["shell", "inward", "analytic", "cylinder", "ssi", "tricylinder", "void", "closed", "adversarial"]

[volume]
value = 709.863223846287383
exact = "1000 + 64√2 − 120π − 8V₁, V₁ = ∫ S(z) dz over [k, h] one void, S(z) the area of { m ≤ x, y ≤ h, x² + y² ≥ R² }, m = max(k, √(R² − z²)) (√ nothing past z = R); h = 13/4, R = 15/4, k = √(R² − h²) = √14/2 (tanh-sinh quadrature, mpmath at 30 digits)"

[area]
value = 797.968969225225882
exact = "600 + 96π − 96√2 + 24(S(h) + C), C = ∫ (h − R·max(cos t, sin t))R dt over [acos(h/R), asin(h/R)] one void's share of a moved bore's wall, S, h and R as for the volume (tanh-sinh quadrature, mpmath at 30 digits)"
+++

The cube from (−5, −5, −5) to (5, 5, 5), bored right through by three holes of radius 2, along the
x, y and z axes, which cross at the cube's middle: the solid of
`shell/block-bored-three-ways-open-top`. Hollow it to a wall 1.75 thick with no opening: every face
stays as the outside, and each is moved 1.75 inward along its normal, onto the surface offset 1.75
from it, to make the inside. The moved faces are extended or trimmed where they meet one another.

The cube's sides move to the planes x, y, z = ±3.25, and the bores' walls to cylinders of radius
3.75 about the same three axes. The cylinders are wider than the box between the moved sides, so
nothing is left of the cavity over the middle of an edge of that box, and what remains is one small
void in each of its eight corners, where all three cylinders are cleared at once: the points with x,
y and z each between −3.25 and 3.25, and the squares of each two of them summing to at least
3.75². Each void is bounded by three planes and three cylinders and reaches in along its diagonal as
far as (±2.652, ±2.652, ±2.652), 3.75/√2.

The result is the bored cube less the eight voids: one solid bounded by nine shells, the outer one
facing out and the eight voids' facing in. A void left out, or eight taken for one, shows in the
volume.

**As a set:**

$$K_2(5) \setminus K_{15/4}\bigl(\tfrac{13}{4}\bigr), \quad K_r(h) = [-h,h]^3 \setminus
\bigl(\{\,y^2+z^2 \le r^2\,\} \cup \{\,x^2+z^2 \le r^2\,\} \cup \{\,x^2+y^2 \le r^2\,\}\bigr)$$
