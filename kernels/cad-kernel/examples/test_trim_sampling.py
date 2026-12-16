"""Compare the local Rust contractions and shell tests with OCCT."""
import unittest
from unittest.mock import patch

import numpy as np
from OCP.BRep import BRep_Builder
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopAbs import TopAbs_IN, TopAbs_OUT, TopAbs_SHELL
from OCP.TopoDS import TopoDS_Solid
from OCP.gp import gp_Pnt

import trim_sampling
from trim_panels import surface
from sweep_solid import ShellRays, explore, infinity, solid_structure


class TrimSampling(unittest.TestCase):
    @unittest.skipUnless(trim_sampling.KERNEL, 'build the trim_kernel release example')
    def test_surface_probes(self):
        rng = np.random.default_rng(643)
        for du,dv in [(1,9),(3,2),(8,8),(10,10)]:
            def knots(degree):
                return np.repeat([0.,.23,.73,1.],[degree+1,degree,1,degree+1])
            u,v = knots(du),knots(dv)
            shape = len(u)-du-1,len(v)-dv-1
            p = rng.normal(size=(*shape,3))
            # Non-contiguous input, endpoints, repeated knots and two
            # extrapolated coordinates handled individually by OCCT.
            uv = rng.uniform(size=(200,4))[:,::2]
            uv[:5] = [[0,0],[1,1],[.23,.73],[-.0001,.6],[.5,1.0001]]
            for w in ([],rng.uniform(.2,1.5,size=shape)):
                net = du,dv,u,v,p,w
                sheet = surface(*net)
                sampler = trim_sampling.TrimSampler()
                sampler.register(sheet,*net)
                expected = np.array([sheet.Value(*q).Coord() for q in uv])
                with self.subTest(du=du,dv=dv,rational=len(w)>0):
                    np.testing.assert_allclose(sampler.evaluate(sheet,uv),expected,
                                               atol=5.e-12,rtol=0.)

    def test_slab_intervals(self):
        rng = np.random.default_rng(679)
        boxes = np.sort(rng.normal(size=(91,2,3)),axis=1)
        args = rng.normal(size=3),rng.normal(size=(18,3)),boxes
        actual = trim_sampling.slabs(*args)
        with patch.object(trim_sampling,'KERNEL',None):
            np.testing.assert_array_equal(actual,trim_sampling.slabs(*args))
        self.assertIsNone(trim_sampling.slabs(args[0],[[0.,1.,1.]],boxes))

    def test_orientation_and_boundary(self):
        solid = BRepPrimAPI_MakeBox(gp_Pnt(-1.,-1.,-1.),2.,2.,2.).Shape()
        shell = next(explore(solid,TopAbs_SHELL))
        for part,exterior,interior in [(shell,TopAbs_OUT,TopAbs_IN),
                                       (shell.Reversed(),TopAbs_IN,TopAbs_OUT)]:
            rays = ShellRays(part)
            self.assertEqual(rays.classify(None),exterior)
            self.assertEqual(rays.classify(np.zeros(3)),interior)
            self.assertIsNone(rays.classify(np.array([1.,0.,0.])))
            self.assertEqual(rays.classify(np.zeros(3),exterior==TopAbs_IN),TopAbs_IN)
        with patch.object(ShellRays,'classify',return_value=None):
            self.assertEqual(infinity(solid,ShellRays(solid)),TopAbs_OUT)
        builder = BRep_Builder()
        reversed_part = TopoDS_Solid()
        builder.MakeSolid(reversed_part)
        builder.Add(reversed_part,shell.Reversed())
        with self.assertRaisesRegex(ValueError,'unbounded'):
            solid_structure(reversed_part)
