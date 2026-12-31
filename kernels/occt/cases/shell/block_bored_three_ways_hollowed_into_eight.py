"""A block bored three ways, hollowed until its cavity falls into eight. The cube from (−5, −5, −5)
to (5, 5, 5), bored through by three holes of radius 2 along the x, y and z axes, which cross at its
middle. Hollow it to a wall 1.75 thick with no opening: the sides move to x, y, z = ±3.25 and the
bores' walls to cylinders of radius 3.75, wider than the box between the moved sides, so that a
small void is left in each of that box's eight corners and nothing between them."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut

from bench import Refused, other_case

HALF = 5
BORE_RADIUS = 2
THICKNESS = 1.75
AXES = [(1, 0, 0), (0, 1, 0), (0, 0, 1)]


def build():
    # OCCT's offset finds two of the eight voids and calls the solid valid; the stated cavity, the
    # moved box less the moved bores, is cut outright.
    bored = other_case("shell/cross-bored-block-open-top").bored
    cavity = bored(HALF - THICKNESS, BORE_RADIUS + THICKNESS, AXES)
    cut = BRepAlgoAPI_Cut(bored(HALF, BORE_RADIUS, AXES), cavity)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the cavity")
    return cut.Shape()
