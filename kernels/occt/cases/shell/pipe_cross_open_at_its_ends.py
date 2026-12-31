"""A cross of two equal pipes, shelled from the solid cross. Two solid cylinders of radius 5 and
length 30 crossing at right angles, along the x axis and the y axis, united, shelled inward to a wall
1 thick, open at all four flat ends. Along the two ellipses the sides meet in, the solid is concave,
and the moved sides are extended until they meet: the cavity is the two cylinders of radius 4 about
the same axes, united."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused

RADIUS = 5
LENGTH = 30
THICKNESS = 1


def cross(radius):
    along_x = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(-LENGTH / 2, 0, 0), gp.DX_s()), radius,
                                       LENGTH).Shape()
    along_y = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, -LENGTH / 2, 0), gp.DY_s()), radius,
                                       LENGTH).Shape()
    fuse = BRepAlgoAPI_Fuse(along_x, along_y)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the crossed cylinders")
    return fuse.Shape()


def build():
    # BRepOffsetAPI_MakeThickSolid throws (Standard_NoSuchObject) on the crossed ellipses; the
    # stated cavity is cut outright.
    cut = BRepAlgoAPI_Cut(cross(RADIUS), cross(RADIUS - THICKNESS))
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the cavity")
    return cut.Shape()
