+++
title = "A tee of two unequal pipes, shelled from the solid tee"
tags = ["shell", "inward", "analytic", "cylinder", "ssi", "concave", "saddle", "sharp-edge"]

[volume]
value = 997.80558134598086
exact = "345π − I(5, 3) + I(4, 2), I(a, b) = 2∫√(a² − y²)√(b² − y²) dy over [−b, b], half of what the run and the branch carried through it have in common (tanh-sinh quadrature, mpmath at 30 digits)"
tex = '345\pi - I(5,3) + I(4,2),\quad I(a,b) = 2\int_{-b}^{b}\sqrt{a^2-y^2}\sqrt{b^2-y^2}\,dy'

[area]
value = 2065.1501072187545
exact = "713π − J(5, 3) − J(4, 2), J(a, b) = 2a∫√(b² − y²)/√(a² − y²) dy over [−b, b] + b∫√(a² − b² sin² t) dt over [0, 2π], the run's side inside the branch and the branch's inside the run (tanh-sinh quadrature, mpmath at 30 digits)"
tex = '713\pi - J(5,3) - J(4,2),\quad J(a,b) = 2a\int_{-b}^{b}\sqrt{\tfrac{b^2-y^2}{a^2-y^2}}\,dy + b\int_0^{2\pi}\sqrt{a^2-b^2\sin^2 t}\,dt'
+++

A tee of two solid cylinders united: the run, of radius 5, about the x axis from x = −15 to 15; and
the branch, of radius 3, about the z axis from z = 0 to z = 15, standing up out of the run. Their
sides meet in one closed saddle-shaped curve, which rises and falls between z = 4 (over y = ±3) and
z = 5 (over x = ±3). Shell the solid inward to a wall 1 thick, open at its three flat ends: a pipe
fitting.

The outside of the wall is the two cylinders' sides, unmoved, and the inside is each of them moved 1
inward along its normal, onto the cylinder of radius 4 about the x axis and the one of radius 2 about
the z axis. The moved sides are extended or trimmed where they meet one another, and run on until
they meet the surface of an opening, which is left as a rim between the outside and the inside.

Along the saddle the solid is concave, so the moved sides part there, and they are extended until
they meet, so that no round is added. The cavity is the union of the cylinder of radius 4 about the x
axis from x = −15 to 15 and the cylinder of radius 2 about the z axis from z = 0 to 15.

**As a set:**

$$T_{5,3} \setminus T_{4,2}, \quad T_{a,b} = \{\,y^2+z^2 \le a^2,\ |x| \le 15\,\} \cup
\{\,x^2+y^2 \le b^2,\ 0 \le z \le 15\,\}$$
