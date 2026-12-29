"""A loft through sections whose bump migrates. Sections at z 0, 2, 4: bottom segment, straight
sides to y = 2, top cubic B-spline with control points (-3, 2), (-1.5, 2+h1), (0, 2+h2),
(1.5, 2+h3), (3, 2), bump heights (1.2, 0.3, 0), (0.3, 1.2, 0.3), (0, 0.3, 1.2) migrating left
to right. Smooth loft, capped."""
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakeWire
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.Geom import Geom_BSplineCurve
from OCP.gp import gp_Pnt
from OCP.collections import HArray1_double, HArray1_gp_Pnt, HArray1_int

from bench import Refused

BUMPS = [(1.2, 0.3, 0.0), (0.3, 1.2, 0.3), (0.0, 0.3, 1.2)]


def line_edge(a, b):
    return BRepBuilderAPI_MakeEdge(gp_Pnt(*a), gp_Pnt(*b)).Edge()


def section(z, bumps):
    poles = [(3, 2, z), (1.5, 2 + bumps[2], z), (0, 2 + bumps[1], z),
             (-1.5, 2 + bumps[0], z), (-3, 2, z)]
    array = HArray1_gp_Pnt(1, 5)
    for i, p in enumerate(poles, 1):
        array.SetValue(i, gp_Pnt(*p))
    knots = HArray1_double(1, 3)
    for i, t in enumerate((0.0, 1.0, 2.0), 1):
        knots.SetValue(i, t)
    mults = HArray1_int(1, 3)
    for i, m in enumerate((4, 1, 4), 1):
        mults.SetValue(i, m)
    top = BRepBuilderAPI_MakeEdge(Geom_BSplineCurve(array, knots, mults, 3)).Edge()
    wire2 = BRepBuilderAPI_MakeWire()
    wire2.Add(line_edge((-3, 0, z), (3, 0, z)))
    wire2.Add(line_edge((3, 0, z), (3, 2, z)))
    wire2.Add(top)
    wire2.Add(line_edge((-3, 2, z), (-3, 0, z)))
    return wire2.Wire()


def build():
    loft = BRepOffsetAPI_ThruSections(True, False, 1e-6)
    for z, bumps in zip((0, 2, 4), BUMPS):
        loft.AddWire(section(z, bumps))
    loft.Build()
    if not loft.IsDone():
        raise Refused("the loft through the migrating-bump sections was not built")
    return loft.Shape()
