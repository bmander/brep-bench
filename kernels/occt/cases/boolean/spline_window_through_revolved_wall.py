"""A spline window cut through a revolved wall. An annulus about z, inner radius 2, outer wall a
surface of revolution with spline generatrix through (3, 0), (3.35, 1), (3.4, 2), (3.35, 3),
(3, 4) in (radius, z). Cut a window through the wall on the +x side: a spline-loop prism swept
along x from 1 to 5, loop sides through (y, z) (-0.6, 1.2), (-0.2, 1.0), (0.2, 1.0), (0.6, 1.2)
and (0.6, 2.8), (0.2, 3.0), (-0.2, 3.0), (-0.6, 2.8), breaking into the bore."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakeWire
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism, BRepPrimAPI_MakeRevol
from OCP.Geom import Geom_BSplineCurve
from OCP.gp import gp_Ax1, gp_Dir, gp_Pnt, gp_Vec
from OCP.collections import HArray1_double, HArray1_gp_Pnt, HArray1_int

from bench import Refused


def spline_edge(points):
    # cubic B-spline on clamped uniform knots, the points its control points
    n = len(points)
    array = HArray1_gp_Pnt(1, n)
    for i, p in enumerate(points, 1):
        array.SetValue(i, gp_Pnt(*p))
    knots = HArray1_double(1, n - 2)
    for i in range(1, n - 1):
        knots.SetValue(i, float(i - 1))
    mults = HArray1_int(1, n - 2)
    for i in range(1, n - 1):
        mults.SetValue(i, 4 if i in (1, n - 2) else 1)
    curve = Geom_BSplineCurve(array, knots, mults, 3)
    return BRepBuilderAPI_MakeEdge(curve).Edge()


def line_edge(a, b):
    return BRepBuilderAPI_MakeEdge(gp_Pnt(*a), gp_Pnt(*b)).Edge()


def face_of(edges):
    wire = BRepBuilderAPI_MakeWire()
    for edge in edges:
        wire.Add(edge)
    return BRepBuilderAPI_MakeFace(wire.Wire(), True).Face()


def build():
    annulus_face = face_of([
        line_edge((2, 0, 0), (3, 0, 0)),
        spline_edge([(3, 0, 0), (3.35, 0, 1), (3.4, 0, 2), (3.35, 0, 3), (3, 0, 4)]),
        line_edge((3, 0, 4), (2, 0, 4)),
        line_edge((2, 0, 4), (2, 0, 0)),
    ])
    annulus = BRepPrimAPI_MakeRevol(
        annulus_face, gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(0, 0, 1))).Shape()
    window_face = face_of([
        spline_edge([(1, -0.6, 1.2), (1, -0.2, 1.0), (1, 0.2, 1.0), (1, 0.6, 1.2)]),
        line_edge((1, 0.6, 1.2), (1, 0.6, 2.8)),
        spline_edge([(1, 0.6, 2.8), (1, 0.2, 3.0), (1, -0.2, 3.0), (1, -0.6, 2.8)]),
        line_edge((1, -0.6, 2.8), (1, -0.6, 1.2)),
    ])
    window = BRepPrimAPI_MakePrism(window_face, gp_Vec(4, 0, 0)).Shape()
    cut = BRepAlgoAPI_Cut(annulus, window)
    if not cut.IsDone():
        raise Refused("the window was not cut")
    return cut.Shape()
