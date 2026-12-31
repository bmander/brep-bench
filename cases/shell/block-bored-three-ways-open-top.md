+++
title = "A block bored three ways by equal crossing bores, shelled open at its top"
tags = ["shell", "inward", "analytic", "cylinder", "ssi", "tricylinder"]

[volume]
value = 538.906767146217838
exact = "424 − 152√2 + 105π: the block less its bores, 1000 + 64√2 − 120π, less the cavity, 576 + 216√2 − 225π"
tex = '424 - 152\sqrt2 + 105\pi'

[area]
value = 1106.49982579345086
exact = "888 − 312√2 + 210π"
tex = '888 - 312\sqrt2 + 210\pi'
+++

The cube from (−5, −5, −5) to (5, 5, 5), bored right through by three holes of radius 2, along the
x, y and z axes, which cross at the cube's middle. Each two bores' walls meet in arcs of two
ellipses, and all three meet at the eight points (±√2, ±√2, ±√2). Shell the solid inward to a wall 1
thick, open at its top face, z = 5: the square with the mouth of the bore along z in its middle.

The outside of the wall is the solid's other faces, the bores' walls among them, unmoved, and the
inside is each of them moved 1 inward along its normal, onto the surface offset 1 from it. The moved
faces are extended or trimmed where they meet one another, and run on until they meet the surface of
the opening. So the bores' walls are moved to cylinders of radius 3 about the same three axes, each
two again meeting in arcs of two ellipses and all three at the eight points (±3/√2, ±3/√2, ±3/√2).

The cavity is the box from (−4, −4, −4) to (4, 4, 5) outside all three cylinders of radius 3: one
void. The result is the bored cube less that cavity, one solid. The opening leaves two rims in the
plane z = 5, the square one between sides 10 and 8 and the round one between radii 2 and 3.

**As a set:**

$$K_2\bigl([-5,5]^3\bigr) \setminus K_3\bigl([-4,4]^2\times[-4,5]\bigr),
\quad K_r(A) = A \setminus \bigl(\{\,y^2+z^2 \le r^2\,\} \cup \{\,x^2+z^2 \le r^2\,\} \cup
\{\,x^2+y^2 \le r^2\,\}\bigr)$$

<details>
<summary>Derivation</summary>

Three cylinders of radius r crossing at right angles have 8(2 − √2)r³ in common, bounded by
8(2 − √2)r² of each, and each two have 16r³/3, bounded by 8r² of each. By inclusion and exclusion a
box holding them, bored by them over lengths that sum to L, has the volume of the box less
πr²L − 16r³ + 8(2 − √2)r³, and bores' walls of area 2πrL − 48r² + 24(2 − √2)r² = 2πrL − 24√2 r².
L is 30 for the cube and 8 + 8 + 9 = 25 for the cavity.

The area is the cube's 600 less six mouths of radius 2, 24π, and less the opening, 64 − 9π; the
bores' walls, 120π − 96√2; and the cavity's: the moved bores' walls, 150π − 216√2, the floor,
64 − 9π, and the four sides, 288 less four mouths of radius 3, 36π.

</details>
