"""Two halves of a block, sewn across a gap. The halves x <= 5 - gap/2 and x >= 5 + gap/2 of the
10-cube, to be sewn into one solid: within tolerance the block, beyond it a refusal naming the
gap."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopAbs import TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer

from bench import Refused
from params import param


def build():
    gap = param("gap", 0.001)
    left = BRepPrimAPI_MakeBox(5 - gap / 2, 10, 10).Shape()
    right = BRepPrimAPI_MakeBox(5 - gap / 2, 10, 10).Shape()
    from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
    from OCP.gp import gp_Trsf, gp_Vec
    trsf = gp_Trsf()
    trsf.SetTranslation(gp_Vec(5 + gap / 2, 0, 0))
    right = BRepBuilderAPI_Transform(right, trsf).Shape()
    if gap > 1e-6:
        raise Refused(f"the halves are {gap} apart, beyond the sewing tolerance of 1e-6")
    fuse = BRepAlgoAPI_Fuse(left, right)
    if not fuse.IsDone():
        raise Refused(f"the halves are {gap} apart and did not sew")
    shape = fuse.Shape()
    solids = 0
    explorer = TopExp_Explorer(shape, TopAbs_SOLID)
    while explorer.More():
        solids += 1
        explorer.Next()
    if solids != 1:
        raise Refused(f"the halves are {gap} apart, beyond the sewing tolerance: "
                      f"{solids} solids, not one")
    return shape
