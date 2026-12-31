+++
title = "A block bored two ways by equal crossing bores, shelled open at its top"
tags = ["shell", "inward", "analytic", "cylinder", "ssi"]

[volume]
value = 291.935094575001609
exact = "1139/6 + 65π/2: the block less its bores, 1000 − 80π + 128/3, less the cavity, 9·9·(19/2) − (225/2)π + 250/3"
tex = '\tfrac{1139}{6} + \tfrac{65\pi}{2}'

[area]
value = 1183.2654523130833
exact = "778 + 129π"
tex = '778 + 129\pi'
+++

The cube from (−5, −5, −5) to (5, 5, 5), bored right through by two holes of radius 2, one along the
x axis and one along the y axis, which cross at the cube's middle. The bores' walls meet in two
ellipses, in the planes x = y and x = −y, which cross each other at (0, 0, 2) and (0, 0, −2); each
bore's wall is left in two parts. Shell the solid inward to a wall 0.5 thick, open at its top face,
z = 5.

The outside of the wall is the solid's other faces, the bores' walls among them, unmoved, and the
inside is each of them moved 0.5 inward along its normal, onto the surface offset 0.5 from it. The
moved faces are extended or trimmed where they meet one another, and run on until they meet the
surface of the opening. So the bores' walls are moved to cylinders of radius 2.5 about the same two
axes, which again meet in two ellipses, in the same two planes.

The cavity is the box from (−4.5, −4.5, −4.5) to (4.5, 4.5, 5) outside both cylinders of radius 2.5:
one void, running under, over and round the two tubes left about the bores. The result is the bored
cube less that cavity, one solid.

**As a set:**

$$K_2\bigl([-5,5]^3\bigr) \setminus K_{5/2}\bigl([-\tfrac92,\tfrac92]^2\times[-\tfrac92,5]\bigr),
\quad K_r(A) = A \setminus \bigl(\{\,y^2+z^2 \le r^2\,\} \cup \{\,x^2+z^2 \le r^2\,\}\bigr)$$

<details>
<summary>Derivation</summary>

Two cylinders of radius r crossing at right angles have 16r³/3 in common, bounded by 8r² of each. A
box holding both, bored by them over lengths a and b, has the volume of the box less
πr²(a + b) − 16r³/3, and bores' walls of area 2πr(a + b) − 16r².

The area is the cube's 600 less the bores' four mouths, 16π, and less the opening, 81; the bores'
walls, 80π − 64; and the cavity's: the moved bores' walls, 90π − 100, the floor, 81, and the four
sides, 4·9·9.5 less four mouths of radius 2.5, 25π.

</details>
