+++
title = "A maze of rooms and passages, hollowed with every edge kept sharp"
tags = ["shell", "inward", "planar", "concave", "sharp-edge", "void", "closed", "degenerate"]

[volume]
value = 1178
exact = "1589 − 411: the unit cells of the maze, less those with all 26 cells about them in the maze too"
tex = '1589 - 411'

[area]
value = 1970
exact = "1250 outside + 720 inside, in unit squares"
tex = '1250 + 720'
+++

The block from the origin to (16, 12, 10), less six boxes:

| | from | to |
|---|---|---|
| a room, sealed within | (2, 7, 3) | (5, 10, 6) |
| a tunnel along x, clean through | (0, 3, 2) | (16, 5, 4) |
| a pocket from the top down across the tunnel | (7, 2, 2) | (9, 6, 10) |
| a groove along y across the top | (11, 0, 7) | (13, 12, 10) |
| a notch out of a corner of the top | (0, 0, 6) | (3, 4, 10) |
| a step out of an edge of the bottom | (12, 8, 0) | (16, 12, 4) |

Hollow the solid to a wall 1 thick with no opening: every face, the sealed room's and the passages'
among them, stays as the outside, and each is moved 1 into the material along its normal to make the
inside. The moved faces are extended or trimmed where they meet one another, and wherever they part,
along every concave edge and at every concave corner, they are extended until they meet, so that no
round is added and every edge of the cavity is straight and sharp.

Several of the walls between the passages are just 2 thick (the pocket and the groove, 2 apart; the
room, 2 from the block's side x = 0 and its back y = 12; the tunnel, 2 above the bottom), so the
faces on their two sides, moved 1 each, meet in one plane, and the cavity closes there: the material
is solid through, with no slit left in it.

The cavity is the set of the points whose axis-aligned cube of side 2, centred on them, lies in the
material. It is one void of volume 411, and the result is one solid bounded by three shells: the
outside, the sealed room's and the cavity's.

**As a set:**

$$M \setminus \bigl(M \ominus [-1,1]^3\bigr), \quad M = \bigl([0,16]\times[0,12]\times[0,10]\bigr)
\setminus \bigcup_i B_i, \quad A \ominus C = \{\, p : p + C \subseteq A \,\}$$

with $B_i$ the six boxes.
