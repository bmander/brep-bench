"""A block bored three ways by equal crossing bores, shelled open at its top. The cube from
(−5, −5, −5) to (5, 5, 5), bored through by three holes of radius 2 along the x, y and z axes, which
cross at its middle. Shell it inward to a wall 1 thick, open at its top face, z = 5, with the mouth
of the bore along z in its middle: every other face, the bores' walls among them, is moved 1 inward
along its normal, and the moved faces are extended or trimmed where they meet, and run on to the
opening."""
from bench import other_case
from shell import face_through, shell

HALF = 5
BORE_RADIUS = 2
THICKNESS = 1


def build():
    bored = other_case("shell/cross-bored-block-open-top").bored
    solid = bored(HALF, BORE_RADIUS, [(1, 0, 0), (0, 1, 0), (0, 0, 1)])
    return shell(solid, [face_through(solid, (4, 4, HALF))], THICKNESS)
