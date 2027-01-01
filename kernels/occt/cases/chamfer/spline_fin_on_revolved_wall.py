"""Chamfer the two spline-fin roots with equal 0.05 legs."""
from OCP.BRepFilletAPI import BRepFilletAPI_MakeChamfer

from bench import Refused, other_case


def build():
    fin = other_case("fillet/spline-fin-on-revolved-wall")
    body = fin.unrounded()
    chamfer = BRepFilletAPI_MakeChamfer(body)
    for edge in fin.root_edges(body):
        chamfer.Add(0.05, edge)
    chamfer.Build()
    if not chamfer.IsDone():
        raise Refused("the root chamfer was not built")
    return chamfer.Shape()
