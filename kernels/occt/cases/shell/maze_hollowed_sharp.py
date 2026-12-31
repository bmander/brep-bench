"""A maze of rooms and passages, hollowed with every edge kept sharp. The block from the origin to
(16, 12, 10) less six boxes: a sealed room, a tunnel along x, a pocket from the top across the tunnel,
a groove along y across the top, a notch out of a corner of the top and a step out of an edge of the
bottom. Hollow it to a wall 1 thick with no opening, the moved faces extended until they meet along
every concave edge; between passages 2 apart the cavity closes."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.GeomAbs import GeomAbs_Intersection
from OCP.gp import gp_Pnt

from bench import Refused
from shell import hollow

SIZE = (16, 12, 10)
# each box, run 1 past the block where it reaches a side
CUTS = {
    "the room": ((2, 7, 3), (5, 10, 6)),
    "the tunnel": ((-1, 3, 2), (17, 5, 4)),
    "the pocket": ((7, 2, 2), (9, 6, 11)),
    "the groove": ((11, -1, 7), (13, 13, 11)),
    "the notch": ((-1, -1, 6), (3, 4, 11)),
    "the step": ((12, 8, -1), (17, 13, 4)),
}
THICKNESS = 1


def build():
    solid = BRepPrimAPI_MakeBox(*SIZE).Shape()
    for name, (low, high) in CUTS.items():
        cut = BRepAlgoAPI_Cut(solid, BRepPrimAPI_MakeBox(gp_Pnt(*low), gp_Pnt(*high)).Shape())
        if not cut.IsDone():
            raise Refused(f"BRepAlgoAPI_Cut declined {name}")
        solid = cut.Shape()
    return hollow(solid, THICKNESS, GeomAbs_Intersection)
