"""A prism on a loop closed tangent at both ends. Two spline sides, lower through (0, 0),
(3, -0.4), (6, -0.4), (9, 0) and upper through (9, 2), (6, 2.4), (3, 2.4), (0, 2), closed at
each end by a composite cubic closure through an apex, (-1, 1) and (10, 1), tangent to both
sides and tangent-continuous at the apex. Extruded z 0 to 2."""
import math

from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakeWire
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism
from OCP.Geom import Geom_BezierCurve
from OCP.GeomAPI import GeomAPI_Interpolate
from OCP.gp import gp_Pnt, gp_Vec
from OCP.collections import HArray1_double, HArray1_gp_Pnt

from bench import Refused


def side(points):
    array = HArray1_gp_Pnt(1, len(points))
    for i, (x, y) in enumerate(points, 1):
        array.SetValue(i, gp_Pnt(x, y, 0))
    params = HArray1_double(1, len(points))
    for i, (x, y) in enumerate(points, 1):
        params.SetValue(i, abs(x - points[0][0]))
    interp = GeomAPI_Interpolate(array, params, False, 1e-10)
    interp.Perform()
    if not interp.IsDone():
        raise Refused("the side was not interpolated")
    return interp.Curve()


def unit(v):
    n = math.hypot(v.X(), v.Y())
    return (v.X() / n, v.Y() / n)


def bezier(poles):
    array = HArray1_gp_Pnt(1, len(poles))
    for i, (x, y) in enumerate(poles, 1):
        array.SetValue(i, gp_Pnt(x, y, 0))
    return BRepBuilderAPI_MakeEdge(Geom_BezierCurve(array)).Edge()


def closure_from(junction, tangent, apex, vertical):
    tx, ty = unit(tangent)
    return bezier([junction, (junction[0] + tx, junction[1] + ty),
                   (apex[0], apex[1] + vertical), apex])


def closure_to(apex, vertical, junction, tangent):
    tx, ty = unit(tangent)
    return bezier([apex, (apex[0], apex[1] + vertical),
                   (junction[0] - tx, junction[1] - ty), junction])


def build():
    lower = side([(0, 0), (3, -0.4), (6, -0.4), (9, 0)])
    upper = side([(9, 2), (6, 2.4), (3, 2.4), (0, 2)])
    def tangent(curve, u):
        point, vec = gp_Pnt(), gp_Vec()
        curve.D1(u, point, vec)
        return vec
    dl_end = tangent(lower, lower.LastParameter())
    dl_start = tangent(lower, lower.FirstParameter())
    du_end = tangent(upper, upper.LastParameter())
    du_start = tangent(upper, upper.FirstParameter())
    wire = BRepBuilderAPI_MakeWire()
    wire.Add(BRepBuilderAPI_MakeEdge(lower).Edge())
    wire.Add(closure_from((9, 0), dl_end, (10, 1), -1))
    wire.Add(closure_to((10, 1), 1, (9, 2), du_start))
    wire.Add(BRepBuilderAPI_MakeEdge(upper).Edge())
    wire.Add(closure_from((0, 2), du_end, (-1, 1), 1))
    wire.Add(closure_to((-1, 1), -1, (0, 0), dl_start))
    face = BRepBuilderAPI_MakeFace(wire.Wire(), True).Face()
    return BRepPrimAPI_MakePrism(face, gp_Vec(0, 0, 2)).Shape()
