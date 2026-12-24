"""STEP exchange tests with geometry independent of the boat."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import numpy as np
from OCP.BRep import BRep_Tool as B
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakeWire
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepLib import BRepLib
from OCP.gp import gp_Vec
from OCP.STEPControl import STEPControl_Reader
from OCP.IFSelect import IFSelect_RetDone

import step_condition as sc
from exchange_checks import native_graph
from step_export import write_step
from trim_panels import surface, pcurve


def square(width=1.):
    t = np.r_[0.,0.,1.,1.]
    net = np.array([[[0.,0.,0.], [0.,1.,0.]], [[1.,0.,0.], [1.,1.,0.]]])
    s = surface(1,1,t,t,net,[])
    ring = np.array([[0.,0.], [width,0.], [width,1.], [0.,1.], [0.,0.]])
    builder = BRepBuilderAPI_MakeWire()
    for a,b in zip(ring,ring[1:]):
        _, c = pcurve([0.,1.],np.array([a,b]))
        builder.Add(BRepBuilderAPI_MakeEdge(c,s).Edge())
    f = BRepBuilderAPI_MakeFace(s,builder.Wire(),True).Face()
    assert BRepLib.BuildCurves3d_s(f,1.e-7)
    return f


class StepCondition(unittest.TestCase):
    def test_compatible_vertices_are_unchanged(self):
        f = square()
        s = B.Surface_s(f)
        self.assertEqual(sc.condition(f), (0,0,0.))
        self.assertEqual(B.Surface_s(f),s)

    @unittest.skipUnless(hasattr(sc.KERNEL,'trim_blossom'),'build release trim_kernel')
    def test_budget_and_shared_endpoints(self):
        f = square()
        s = B.Surface_s(f)
        p = s.Pole(1,1)
        s.SetPole(1,1,p.Translated(gp_Vec(0.,0.,4.e-7)))
        self.assertEqual(sc.condition(f,budget=1.e-7), (0,0,0.))
        self.assertEqual(B.Surface_s(f),s)
        count, scaled, bound = sc.condition(f)
        self.assertEqual((count,scaled),(1,0))
        self.assertAlmostEqual(bound,4.e-7,places=14)
        self.assertLess(B.Surface_s(f).Pole(1,1).Distance(p),1.e-14)
        self.assertTrue(BRepCheck_Analyzer(f).IsValid())

    def test_redistribution_with_fixed_endpoint(self):
        # Minimum Euclidean norm gives (1.128, 0.564) on this axis.
        # Moving along the kernel permits a solution in the unit balls.
        a = np.array([[2./3.,1./3.]])
        d = np.array([[.94,0.,0.]])
        self.assertGreater((np.linalg.pinv(a) @ d)[0,0],1.)
        q = sc.bounded_solution(a,d,1.)
        self.assertIsNotNone(q)
        self.assertLessEqual(np.linalg.norm(q,axis=1).max(),1.)
        np.testing.assert_allclose(a@q,d,atol=1.e-14)
        self.assertIsNone(sc.bounded_solution(a,2.*d,1.))

    def test_inconsistent_constraints_are_rejected(self):
        f = square()
        rows,_ = sc.endpoints(f)
        rows[0,-1] += 8.e-7
        self.assertIsNone(sc.corrections(B.Surface_s(f),rows,f,2.e-6))

    def test_small_edge_preserves_parameter_and_spatial_coordinates(self):
        f = square(3.e-5)
        graph = native_graph(f)
        s = B.Surface_s(f)
        rows, _ = sc.endpoints(f)
        self.assertEqual(sc.condition(f),(0,1,0.))
        after, _ = sc.endpoints(f)
        np.testing.assert_array_equal(after[:,:2],rows[:,:2]*128.)
        np.testing.assert_array_equal(after[:,2:],rows[:,2:])
        for u,v in [(0.,0.),(1.e-5,.55),(3.e-5,1.)]:
            self.assertLess(s.Value(u,v).Distance(B.Surface_s(f).Value(128*u,128*v)),1.e-14)
        with tempfile.TemporaryDirectory() as tmp:
            path = str(Path(tmp)/'small.step')
            write_step(f,path)
            reader = STEPControl_Reader()
            self.assertEqual(reader.ReadFile(path),IFSelect_RetDone)
            self.assertTrue(reader.TransferRoots())
            back = reader.OneShape()
            self.assertTrue(BRepCheck_Analyzer(back).IsValid())
            self.assertEqual(native_graph(back),graph)

    def test_rollback_after_local_check(self):
        f = square(3.e-5)
        rows,_ = sc.endpoints(f)
        with patch.object(sc, 'BRepCheck_Analyzer') as check:
            check.return_value.IsValid.side_effect = [False, True]
            self.assertEqual(sc.condition(f), (0,0,0.))
        np.testing.assert_array_equal(sc.endpoints(f)[0], rows)
        self.assertTrue(BRepCheck_Analyzer(f).IsValid())
