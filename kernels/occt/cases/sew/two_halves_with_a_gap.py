"""Two open halves of a 10-cube, sewn at a tolerance of 1e-6."""
from OCP.BRep import BRep_Tool
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeSolid, BRepBuilderAPI_Sewing
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopAbs import TopAbs_FACE, TopAbs_SHELL
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt

from bench import Refused, face_through
from params import param

SEWING_TOLERANCE = 1e-6


def build():
    return sew_halves(param("gap", 5e-7))


def sew_halves(gap):
    left_end = 5 - gap / 2
    right_end = 5 + gap / 2
    halves = [BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(left_end, 10, 10)).Shape(),
              BRepPrimAPI_MakeBox(gp_Pnt(right_end, 0, 0), gp_Pnt(10, 10, 10)).Shape()]
    sewing = BRepBuilderAPI_Sewing(SEWING_TOLERANCE)
    for half, x in zip(halves, (left_end, right_end)):
        interface = face_through(half, (x, 5, 5))
        faces = TopExp_Explorer(half, TopAbs_FACE)
        while faces.More():
            face = faces.Current()
            if not face.IsSame(interface):
                sewing.Add(face)
            faces.Next()

    sewing.Perform()
    shells = TopExp_Explorer(sewing.SewedShape(), TopAbs_SHELL)
    if sewing.NbFreeEdges() or not shells.More():
        raise Refused(f"the halves are {gap} apart and did not sew: "
                      f"{sewing.NbFreeEdges()} free edges", declined="open")
    shell = TopoDS.Shell(shells.Current())
    shells.Next()
    if shells.More() or not BRep_Tool.IsClosed_s(shell):
        raise Refused(f"the halves are {gap} apart and did not sew into one closed shell",
                      declined="open")
    return BRepBuilderAPI_MakeSolid(shell).Solid()
