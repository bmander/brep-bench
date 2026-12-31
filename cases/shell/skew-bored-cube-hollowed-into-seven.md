+++
title = "A cube bored by three holes that miss one another, hollowed until its cavity falls into seven"
tags = ["shell", "inward", "analytic", "cylinder", "ssi", "void", "closed", "self-intersection", "adversarial"]

[volume]
value = 1501.8897286105137
exact = "1728 − 36π − ∫ S(z) dz over [−17/4, 17/4] the cavity, S(z) the area of the square |x|, |y| ≤ 17/4 outside the strips |x + 2| < √(R² − (z − 2)²) and |y − 2| < √(R² − (z + 2)²) (each where its root is real) and the disk of radius R about (2, −2), R = 11/4 (Gauss quadrature between the slices where S changes form, mpmath at 20 digits)"

[area]
value = 1348.48663622
exact = "864 + 30π − dV/dt, V(t) the cavity's volume at a wall t thick, every face of it moving in at unit speed as the wall thickens: differenced from the volume's quadrature; OCCT agrees to 7e-11"
+++

The cube from (−6, −6, −6) to (6, 6, 6), bored right through by three holes of radius 1 that miss
one another: one parallel to the x axis along the line y = 2, z = −2; one parallel to the y axis
along z = 2, x = −2; and one parallel to the z axis along x = 2, y = −2. Each two axes pass 4 apart,
so 2 of material is left between any two holes, and each hole's axis is 4 from the nearest two of
the cube's sides beside it.

Hollow the solid to a wall 1.75 thick with no opening: every face stays as the outside, and each is
moved 1.75 inward along its normal, onto the surface offset 1.75 from it, to make the inside. The
moved faces are extended or trimmed where they meet one another.

The cube's sides move to the planes x, y, z = ±4.25, and the holes' walls to cylinders of radius
2.75 about the same three axes. Those now run through one another, each two of them, where the holes
were clear; and each runs out past two of the moved sides, its axis being 2.25 from them. The cavity
is the cube from (−4.25, −4.25, −4.25) to (4.25, 4.25, 4.25) outside all three cylinders of radius
2.75, and it is in seven pieces: a large one, three strips, one between each cylinder and the edge of
the moved cube it runs along, and three slivers, each of about 0.06 in volume.

The result is the bored cube less the seven voids: one solid bounded by eight shells, the outer one
facing out and the seven voids' facing in.

**As a set:**

$$K_1(6) \setminus K_{11/4}\bigl(\tfrac{17}{4}\bigr), \quad K_r(h) = [-h,h]^3 \setminus
\bigl(\{\,(y-2)^2+(z+2)^2 \le r^2\,\} \cup \{\,(z-2)^2+(x+2)^2 \le r^2\,\} \cup
\{\,(x-2)^2+(y+2)^2 \le r^2\,\}\bigr)$$
