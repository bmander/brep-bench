"""A tee of two unequal pipes, shelled from the solid tee. The run, a solid cylinder of radius 5 along
the x axis from x = −15 to 15, and the branch, one of radius 3 up the z axis from z = 0 to 15, united,
shelled inward to a wall 1 thick, open at its three flat ends. Along the saddle the sides meet in, the
solid is concave, and the moved sides are extended until they meet: the cavity is the cylinder of
radius 4 about the x axis and the one of radius 2 up the z axis, united."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused

RUN_RADIUS, RUN_LENGTH = 5, 30
BRANCH_RADIUS, BRANCH_HEIGHT = 3, 15
THICKNESS = 1


def tee(run_radius, branch_radius):
    run = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(-RUN_LENGTH / 2, 0, 0), gp.DX_s()), run_radius,
                                   RUN_LENGTH).Shape()
    branch = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, 0), gp.DZ_s()), branch_radius,
                                      BRANCH_HEIGHT).Shape()
    fuse = BRepAlgoAPI_Fuse(run, branch)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the tee")
    return fuse.Shape()


def build():
    # BRepOffsetAPI_MakeThickSolid declines the tee, its sides extended across the saddle; the
    # stated cavity is cut outright.
    cavity = tee(RUN_RADIUS - THICKNESS, BRANCH_RADIUS - THICKNESS)
    cut = BRepAlgoAPI_Cut(tee(RUN_RADIUS, BRANCH_RADIUS), cavity)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the cavity")
    return cut.Shape()
