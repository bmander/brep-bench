"""A ruled sheet tangent to a revolved wall along its generatrix. The spline-generatrix annulus
(inner radius 2, generatrix control points (3, 0), (3.35, 1), (3.4, 2), (3.35, 3), (3, 4) in
(radius, z)) united with a fin swept along y 0 to 2 whose left face is the generatrix swept
along y, tangent to the wall along the generatrix in the plane y = 0, and with the fin's root, the
block from (2.5, -1, 0) to (5, 0, 4), which joins it to the annulus."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakeWire
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakePrism, BRepPrimAPI_MakeRevol
from OCP.Geom import Geom_BSplineCurve
from OCP.gp import gp_Ax1, gp_Dir, gp_Pnt, gp_Vec
from OCP.collections import HArray1_double, HArray1_gp_Pnt, HArray1_int

from bench import Refused


def generatrix_edge(reverse=False):
    poles = [(3, 0, 0), (3.35, 0, 1), (3.4, 0, 2), (3.35, 0, 3), (3, 0, 4)]
    if reverse:
        poles = poles[::-1]
    array = HArray1_gp_Pnt(1, 5)
    for i, p in enumerate(poles, 1):
        array.SetValue(i, gp_Pnt(*p))
    knots = HArray1_double(1, 3)
    for i, t in enumerate((0.0, 1.0, 2.0), 1):
        knots.SetValue(i, t)
    mults = HArray1_int(1, 3)
    for i, m in enumerate((4, 1, 4), 1):
        mults.SetValue(i, m)
    return BRepBuilderAPI_MakeEdge(Geom_BSplineCurve(array, knots, mults, 3)).Edge()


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
        generatrix_edge(),
        line_edge((3, 0, 4), (2, 0, 4)),
        line_edge((2, 0, 4), (2, 0, 0)),
    ])
    annulus = BRepPrimAPI_MakeRevol(
        annulus_face, gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(0, 0, 1))).Shape()
    fin_face = face_of([
        line_edge((3, 0, 0), (5, 0, 0)),
        line_edge((5, 0, 0), (5, 0, 4)),
        line_edge((5, 0, 4), (3, 0, 4)),
        generatrix_edge(reverse=True),
    ])
    fin = BRepPrimAPI_MakePrism(fin_face, gp_Vec(0, 2, 0)).Shape()
    root = BRepPrimAPI_MakeBox(gp_Pnt(2.5, -1, 0), gp_Pnt(5, 0, 4)).Shape()
    rooted = BRepAlgoAPI_Fuse(fin, root)
    if not rooted.IsDone():
        raise Refused("the fin and its root did not unite")
    fuse = BRepAlgoAPI_Fuse(annulus, rooted.Shape())
    if not fuse.IsDone():
        raise Refused("the tangent fin and the annulus did not unite")
    return fuse.Shape()
