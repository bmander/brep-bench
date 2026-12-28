"""A revolved annulus grown by a quarter. An annulus about the z axis: inner radius 2, its outer
wall a surface of revolution whose generatrix is the cubic spline through (3, 0), (3.35, 1),
(3.4, 2), (3.35, 3) and (3, 4) in (radius, z), flat top and bottom. Grow it by 0.25: every point
within 0.25 of the annulus."""
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakeWire
from OCP.BRepPrimAPI import BRepPrimAPI_MakeRevol
from OCP.GeomAPI import GeomAPI_Interpolate
from OCP.gp import gp_Ax1, gp_Dir, gp_Pnt
from OCP.collections import HArray1_gp_Pnt

from bench import Refused
from offset import offset

GROWTH = 0.25


def build():
    points = [(3, 0, 0), (3.35, 0, 1), (3.4, 0, 2), (3.35, 0, 3), (3, 0, 4)]
    array = HArray1_gp_Pnt(1, len(points))
    for i, (x, y, z) in enumerate(points, 1):
        array.SetValue(i, gp_Pnt(x, y, z))
    interp = GeomAPI_Interpolate(array, False, 1e-10)
    interp.Perform()
    if not interp.IsDone():
        raise Refused("the generatrix was not interpolated")
    wire = BRepBuilderAPI_MakeWire()
    wire.Add(BRepBuilderAPI_MakeEdge(gp_Pnt(2, 0, 0), gp_Pnt(3, 0, 0)).Edge())
    wire.Add(BRepBuilderAPI_MakeEdge(interp.Curve()).Edge())
    wire.Add(BRepBuilderAPI_MakeEdge(gp_Pnt(3, 0, 4), gp_Pnt(2, 0, 4)).Edge())
    wire.Add(BRepBuilderAPI_MakeEdge(gp_Pnt(2, 0, 4), gp_Pnt(2, 0, 0)).Edge())
    face = BRepBuilderAPI_MakeFace(wire.Wire(), True).Face()
    annulus = BRepPrimAPI_MakeRevol(face, gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(0, 0, 1))).Shape()
    return offset(annulus, GROWTH)
