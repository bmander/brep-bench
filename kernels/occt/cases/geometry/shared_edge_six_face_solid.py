"""A six-face solid assembled on shared edges. Bottom rectangle (-3, -2, 0) to (3, 2, 0), top at
z = 3 with long edges bowed outward, cubic B-splines with control points (-3, ±2, 3),
(-1, ±2.6, 3), (1, ±2.6, 3), (3, ±2, 3), ruled long sides, planar short sides."""
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeWire
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.Geom import Geom_BSplineCurve
from OCP.gp import gp_Pnt
from OCP.collections import HArray1_double, HArray1_gp_Pnt, HArray1_int

from bench import Refused


def line_edge(a, b):
    return BRepBuilderAPI_MakeEdge(gp_Pnt(*a), gp_Pnt(*b)).Edge()


def bowed(poles):
    array = HArray1_gp_Pnt(1, 4)
    for i, p in enumerate(poles, 1):
        array.SetValue(i, gp_Pnt(*p))
    knots = HArray1_double(1, 2)
    knots.SetValue(1, 0.0)
    knots.SetValue(2, 1.0)
    mults = HArray1_int(1, 2)
    mults.SetValue(1, 4)
    mults.SetValue(2, 4)
    return BRepBuilderAPI_MakeEdge(Geom_BSplineCurve(array, knots, mults, 3)).Edge()


def build():
    bottom = BRepBuilderAPI_MakeWire()
    bottom.Add(line_edge((-3, -2, 0), (3, -2, 0)))
    bottom.Add(line_edge((3, -2, 0), (3, 2, 0)))
    bottom.Add(line_edge((3, 2, 0), (-3, 2, 0)))
    bottom.Add(line_edge((-3, 2, 0), (-3, -2, 0)))
    top = BRepBuilderAPI_MakeWire()
    top.Add(bowed([(-3, -2, 3), (-1, -2.6, 3), (1, -2.6, 3), (3, -2, 3)]))
    top.Add(line_edge((3, -2, 3), (3, 2, 3)))
    top.Add(bowed([(3, 2, 3), (1, 2.6, 3), (-1, 2.6, 3), (-3, 2, 3)]))
    top.Add(line_edge((-3, 2, 3), (-3, -2, 3)))
    loft = BRepOffsetAPI_ThruSections(True, True, 1e-6)
    loft.AddWire(bottom.Wire())
    loft.AddWire(top.Wire())
    loft.Build()
    if not loft.IsDone():
        raise Refused("the six-face solid was not built")
    return loft.Shape()
