"""A spline-sided fin on a revolved wall, its roots rounded. An annulus about the z axis: inner
radius 2, its outer wall a surface of revolution whose generatrix is the cubic spline in z through
(3, 0), (3.35, 1), (3.4, 2), (3.35, 3) and (3, 4) in (radius, z), its one inner knot at z = 2, flat
top and bottom. A fin stands out of the wall: plan profile x 2.5 to 5, each side the cubic in x
through (2.5, ±0.3), (3.5, ±0.45), (4.5, ±0.45), (5, ±0.3), extruded z 1 to 3 and united with the annulus. Round the two root edges
where the fin's spline sides meet the revolved wall, to radius 0.05."""
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakePolygon, BRepBuilderAPI_MakeWire,
                                BRepBuilderAPI_Transform)
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism, BRepPrimAPI_MakeRevol
from OCP.GeomAPI import GeomAPI_Interpolate
from OCP.gp import gp_Ax1, gp_Dir, gp_Pnt, gp_Trsf, gp_Vec
from OCP.collections import HArray1_double, HArray1_gp_Pnt
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

from bench import Refused

RADIUS = 0.05


def spline_edge(points, parameters, start, end):
    """The cubic spline through `points` at the increasing `parameters`, its derivatives at its ends
    `start` and `end`. GeomAPI_Interpolate puts a knot at every point and would choose its own end
    derivatives; given the described curve's, the spline through the points is that curve."""
    array = HArray1_gp_Pnt(1, len(points))
    for i, (x, y, z) in enumerate(points, 1):
        array.SetValue(i, gp_Pnt(x, y, z))
    at = HArray1_double(1, len(parameters))
    for i, t in enumerate(parameters, 1):
        at.SetValue(i, t)
    interp = GeomAPI_Interpolate(array, at, False, 1e-10)
    interp.Load(gp_Vec(*start), gp_Vec(*end), False)
    interp.Perform()
    if not interp.IsDone():
        raise Refused("the spline through the given points was not interpolated")
    return BRepBuilderAPI_MakeEdge(interp.Curve()).Edge()


def line_edge(a, b):
    return BRepBuilderAPI_MakeEdge(gp_Pnt(*a), gp_Pnt(*b)).Edge()


def face_of(edges):
    wire = BRepBuilderAPI_MakeWire()
    for edge in edges:
        wire.Add(edge)
    return BRepBuilderAPI_MakeFace(wire.Wire(), True).Face()


def fin_side(sign):
    """One side of the fin at z = 1, by x: its slope dy/dx is 0.125 at x = 2.5 and -0.4375 at 5."""
    points = [(2.5, sign * 0.3, 1), (3.5, sign * 0.45, 1), (4.5, sign * 0.45, 1), (5, sign * 0.3, 1)]
    return spline_edge(points, [2.5, 3.5, 4.5, 5], (1, sign * 0.125, 0), (1, sign * -0.4375, 0))


def build():
    annulus_face = face_of([
        line_edge((2, 0, 0), (3, 0, 0)),
        # by z: the radius is 3.4 - 0.05|z - 2|^3, so its slope is 0.6 at z = 0 and -0.6 at z = 4
        spline_edge([(3, 0, 0), (3.35, 0, 1), (3.4, 0, 2), (3.35, 0, 3), (3, 0, 4)],
                    [0, 1, 2, 3, 4], (0.6, 0, 1), (-0.6, 0, 1)),
        line_edge((3, 0, 4), (2, 0, 4)),
        line_edge((2, 0, 4), (2, 0, 0)),
    ])
    annulus = BRepPrimAPI_MakeRevol(
        annulus_face, gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(0, 0, 1))).Shape()
    fin_face = face_of([
        fin_side(-1),
        line_edge((5, -0.3, 1), (5, 0.3, 1)),
        fin_side(1),
        line_edge((2.5, 0.3, 1), (2.5, -0.3, 1)),
    ])
    fin = BRepPrimAPI_MakePrism(fin_face, gp_Vec(0, 0, 2)).Shape()
    fuse = BRepAlgoAPI_Fuse(annulus, fin)
    if not fuse.IsDone():
        raise Refused("the fin and the annulus did not unite")
    body = fuse.Shape()
    fillet = BRepFilletAPI_MakeFillet(body)
    explorer = TopExp_Explorer(body, TopAbs_EDGE)
    roots = 0
    seen = set()
    while explorer.More():
        edge = TopoDS.Edge(explorer.Current())
        curve = BRepAdaptor_Curve(edge)
        mid = curve.Value(0.5 * (curve.FirstParameter() + curve.LastParameter()))
        key = (round(mid.X(), 6), round(mid.Y(), 6), round(mid.Z(), 6))
        if (abs(mid.X() - 3.35) < 0.3 and abs(mid.Y()) > 0.3 and abs(mid.Z() - 2) < 1.1
                and key not in seen):
            seen.add(key)
            fillet.Add(RADIUS, edge)
            roots += 1
        explorer.Next()
    if roots != 2:
        raise Refused(f"found {roots} root edges, not the two where the fin meets the wall")
    fillet.Build()
    if not fillet.IsDone():
        raise Refused("the root round was not built")
    return fillet.Shape()
