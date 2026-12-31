+++
title = "A cross of two equal pipes, shelled from the solid cross"
tags = ["shell", "inward", "analytic", "cylinder", "ssi", "concave", "sharp-edge"]

[volume]
value = 1371.126699605155
exact = "540π − 976/3: the crosses of radius 5 and 4, each 2πr²·30 − 16r³/3"
tex = '540\pi - \tfrac{976}{3}'

[area]
value = 2850.01740140620927
exact = "1116π − 656: the crosses' sides, each 4πr·30 − 16r², and four rims, 9π each"
tex = '1116\pi - 656'
+++

Two solid cylinders of radius 5 and length 30 that cross at right angles, united: the first along the
x axis, from x = −15 to 15, the second along the y axis, from y = −15 to 15 (the solid of
`boolean/steinmetz-union`). Shell it inward to a wall 1 thick, open at all four of its flat ends:
a pipe fitting.

The outside of the wall is the cylinders' sides, unmoved, and the inside is each of them moved 1
inward along its normal, onto the cylinder of radius 4 about the same axis. The moved sides are
extended or trimmed where they meet one another, and run on until they meet the surface of an
opening, which is left as a rim between the outside and the inside.

The sides meet in two ellipses, in the planes x = y and x = −y, and along both the solid is concave.
There the moved sides part, and they are extended until they meet, so that no round is added: they
meet in the two ellipses of the cylinders of radius 4, in the same two planes. The cavity is the
union of the cylinders of radius 4 and length 30 about the two axes.

**As a set:**

$$X_5 \setminus X_4, \quad X_r = \{\,y^2+z^2 \le r^2,\ |x| \le 15\,\} \cup
\{\,x^2+z^2 \le r^2,\ |y| \le 15\,\}$$
