"""A cube bored by three holes that miss one another, hollowed until its cavity falls into seven. The
cube from (−6, −6, −6) to (6, 6, 6), bored through by holes of radius 1 parallel to the x axis along
y = 2, z = −2, to the y axis along z = 2, x = −2, and to the z axis along x = 2, y = −2. Hollow it to
a wall 1.75 thick with no opening: the sides move to x, y, z = ±4.25 and the holes' walls to cylinders
of radius 2.75, which run through one another and out past the moved sides."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused
from shell import hollow

HALF = 6
HOLE_RADIUS = 1
THICKNESS = 1.75
# each hole's start, clear of the cube, and its direction
HOLES = [((-7, 2, -2), (1, 0, 0)), ((-2, -7, 2), (0, 1, 0)), ((2, -2, -7), (0, 0, 1))]


def build():
    solid = BRepPrimAPI_MakeBox(gp_Pnt(-HALF, -HALF, -HALF), gp_Pnt(HALF, HALF, HALF)).Shape()
    for start, along in HOLES:
        hole = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(*start), gp_Dir(*along)), HOLE_RADIUS,
                                        2 * HALF + 2).Shape()
        cut = BRepAlgoAPI_Cut(solid, hole)
        if not cut.IsDone():
            raise Refused(f"BRepAlgoAPI_Cut declined the hole along {along}")
        solid = cut.Shape()
    return hollow(solid, THICKNESS)
