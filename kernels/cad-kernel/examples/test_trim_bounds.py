"""Bounds for trim-aware shell classification."""
import unittest

import numpy as np
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeWire,
                                BRepBuilderAPI_MakeFace)
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopAbs import TopAbs_FACE
from OCP.TopoDS import TopoDS

from sweep_solid import explore
from trim_bounds import active_poles, limit_extensions
from trim_panels import surface, pcurve


def panel(ring, rational=False):
    poles = np.zeros((4,3,3))
    poles[:,:,0] = np.array([0.,.3,.7,1.])[:,None]
    poles[:,:,1] = np.array([0.,.5,1.])
    poles[-1,-1,2] = 1.e5
    weights = np.ones((4,3))
    weights[0,0] = 1.2
    s = surface(1,1,[0.,0.,.3,.7,1.,1.],[0.,0.,.5,1.,1.],poles,
                weights if rational else [])
    return s,trim(s,ring)


def trim(s,ring):
    wire = BRepBuilderAPI_MakeWire()
    for a,b in zip(ring,ring[1:]+ring[:1]):
        pc = pcurve([0.,1.], np.array([a,b]))[1]
        wire.Add(BRepBuilderAPI_MakeEdge(pc,s).Edge())
    return BRepBuilderAPI_MakeFace(s,wire.Wire(),True).Face()


class TrimBounds(unittest.TestCase):
    def test_unused_poles(self):
        ring = [(.1,.1),(.9,.1),(.9,.3),(.6,.3),(.6,.9),(.1,.9)]
        for rational in (False,True):
            s,f = panel(ring,rational)
            self.assertFalse(active_poles(f)[-1,-1])
            points = [*ring,(.33,.43)]
            xyz = [s.Value(u,v).Coord() for u,v in points]
            limit_extensions(f)
            self.assertEqual(s.Pole(4,3).Z(),0.)
            np.testing.assert_array_equal([s.Value(u,v).Coord() for u,v in points],xyz)

    def test_continuation_past_end(self):
        ring = [(-.1,.1),(.2,.1),(.2,.9),(-.1,.9)]
        for rational in (False,True):
            _,f = panel(ring,rational)
            mask = active_poles(f)
            self.assertTrue(mask[:2].all())
            self.assertFalse(mask[2:].any())

    def test_all_uses_protected(self):
        from OCP.BRep import BRep_Builder
        from OCP.TopoDS import TopoDS_Compound
        s,first = panel([(.1,.1),(.9,.1),(.9,.3),(.6,.3),(.6,.9),(.1,.9)])
        second = trim(s,[(.71,.2),(.72,.2),(.72,.6),(.71,.6)])
        self.assertFalse(active_poles(first)[-1,-1])
        self.assertTrue(active_poles(second)[-1].all())
        shape = TopoDS_Compound()
        b = BRep_Builder()
        b.MakeCompound(shape)
        b.Add(shape,first)
        b.Add(shape,second)
        limit_extensions(shape)
        self.assertEqual(s.Pole(4,3).Z(),1.e5)

    def test_plane_uses_default_classifier(self):
        box = BRepPrimAPI_MakeBox(1.,2.,3.).Shape()
        f = TopoDS.Face_s(next(explore(box,TopAbs_FACE)))
        self.assertIsNone(active_poles(f))

    def test_curved_boundary_reaches_beyond_endpoint_polygon(self):
        # The top arc bows through the last v span. A polygon using just
        # the four vertices would miss the three poles along this rim.
        s,_ = panel([(.1,.1),(.6,.1),(.6,.3),(.1,.3)])
        wire = BRepBuilderAPI_MakeWire()
        for points in [[(.1,.1),(.6,.1)],[(.6,.1),(.6,.3)],
                       [(.6,.3),(.5,.65),(.2,.65),(.1,.3)],[(.1,.3),(.1,.1)]]:
            t = np.linspace(0.,1.,len(points))
            pc = pcurve(t,np.array(points))[1]
            wire.Add(BRepBuilderAPI_MakeEdge(pc,s).Edge())
        f = BRepBuilderAPI_MakeFace(s,wire.Wire(),True).Face()
        active = active_poles(f)
        self.assertTrue(active[:3,2].all())
        self.assertFalse(active[-1].any())
