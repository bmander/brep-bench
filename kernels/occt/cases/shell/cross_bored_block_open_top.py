"""A block bored two ways by equal crossing bores, shelled open at its top. The cube from (−5, −5, −5)
to (5, 5, 5), bored through by two holes of radius 2 along the x and y axes, which cross at its
middle. Shell it inward to a wall 0.5 thick, open at its top face, z = 5: every other face, the
bores' walls among them, is moved 0.5 inward along its normal, and the moved faces are extended or
trimmed where they meet, and run on to the opening."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused
from shell import face_through, shell

HALF = 5
BORE_RADIUS = 2
THICKNESS = 0.5


def bored(half, radius, axes):
    """The cube of half side `half` about the origin, bored through along each of `axes` in turn, the
    cylinders running past its faces."""
    solid = BRepPrimAPI_MakeBox(gp_Pnt(-half, -half, -half), gp_Pnt(half, half, half)).Shape()
    for axis in axes:
        start = gp_Pnt(*(-2 * half * a for a in axis))
        bore = BRepPrimAPI_MakeCylinder(gp_Ax2(start, gp_Dir(*axis)), radius, 4 * half).Shape()
        cut = BRepAlgoAPI_Cut(solid, bore)
        if not cut.IsDone():
            raise Refused(f"BRepAlgoAPI_Cut declined the bore along {axis}")
        solid = cut.Shape()
    return solid


def build():
    solid = bored(HALF, BORE_RADIUS, [(1, 0, 0), (0, 1, 0)])
    return shell(solid, [face_through(solid, (4, 4, HALF))], THICKNESS)
