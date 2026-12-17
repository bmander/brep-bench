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
from trim_panels import interior_profile, bounded_step, report_crossings, surface, source_cycles
from sweep_solid import ShellRays, explore, infinity, solid_structure


class ChartBoundary(unittest.TestCase):
    def test_coedge_roundoff_at_repeated_knot(self):
        from scipy.interpolate import BSpline
        # Piecewise quadratic with a derivative jump at the middle.
        curve = BSpline([0.,0.,0.,.5,.5,1.,1.,1.], [2.,1.,0.,2.,4.], 2)
        self.assertIs(interior_profile(curve,.2,.8),curve)
        for lo,hi,inside in [(.5-2.e-9,.9,.6),(.1,.5+2.e-9,.4)]:
            chart = interior_profile(curve,lo,hi)
            xs = np.linspace(min(.5,inside),max(.5,inside),17)
            np.testing.assert_allclose(chart(xs),curve(xs),atol=1.e-12)
            self.assertAlmostEqual(chart(.5,nu=1),curve(inside,nu=1))

    def test_skew_tangents_reoptimize_the_free_coordinate(self):
        # The unconstrained solution moves along u alone. At u = 1
        # the projection onto the v tangent still removes half the
        # squared error. Coordinate-wise clipping loses this correction.
        jac = np.array([[1., 1.], [0., 1.], [0., 0.]])
        bounds = np.array([[0., 1.], [0., 1.]])
        delta = np.array([2.e-7, 0., 0.])
        for order in [[0, 1], [1, 0]]:
            uv = np.array([1., .5])[order]
            result = bounded_step(uv, jac[:, order], delta, bounds)
            np.testing.assert_allclose(result[order], [1., .5000001], rtol=0., atol=1.e-15)

    def test_corner_and_interior(self):
        jac = np.eye(3, 2)
        bounds = np.array([[0., 1.], [0., 1.]])
        delta = np.array([-2.e-7, 2.e-7, 1.e-8])
        corner = np.array([0., 1.])
        np.testing.assert_array_equal(bounded_step(corner, jac, delta, bounds), corner)
        mid = np.array([.5, .5])
        np.testing.assert_allclose(bounded_step(mid, jac, delta, bounds), mid+delta[:2])


class WireDiagnostics(unittest.TestCase):
    def test_closed_bow_tie_identifies_the_two_crossing_arcs(self):
        from io import StringIO
        from OCP.BRepBuilderAPI import BRepBuilderAPI_MakePolygon, BRepBuilderAPI_MakeFace
        from OCP.gp import gp_Pln, gp_Dir
        from OCP.TopAbs import TopAbs_EDGE

        polygon = BRepBuilderAPI_MakePolygon()
        for x,y in [(0,0),(1,1),(0,1),(1,0)]:
            polygon.Add(gp_Pnt(x,y,0))
        polygon.Close()
        plane = gp_Pln(gp_Pnt(),gp_Dir(0,0,1))
        face = BRepBuilderAPI_MakeFace(plane,polygon.Wire(),True).Face()
        edges = dict(enumerate(explore(face,TopAbs_EDGE)))
        with patch('sys.stderr',new_callable=StringIO) as log:
            report_crossings({0:face},edges,[[dict(source='Plane')]])
        self.assertRegex(log.getvalue(),r'Plane between arcs (0 2|2 0)')


class PeriodicLoops(unittest.TestCase):
    def test_rings_crossing_the_angular_cut(self):
        def ring(u, v):
            return [dict(kind='Boundary', u1=a % (2*np.pi), v1=b, t1=1.)
                    for a,b in [(u-.2,v-.2),(u+.2,v-.2),(u+.2,v+.2),
                                (u-.2,v+.2),(u-.2,v-.2)]]

        source = 'End(1)'
        # The raw angle range of the first loop appears to contain
        # the second. They actually lie on opposite sides of the cylinder.
        wires = {i:[dict(source=source, arc=str(i), side='0', reversed='false')]
                 for i in (0,1)}
        traces = {0:ring(0.,0.), 1:ring(np.pi,0.)}
        self.assertEqual(source_cycles(wires,traces,{source}), ([],set()))
        traces[1] = [dict(row, u1=(row['u1']-np.pi)*.5 % (2*np.pi),
                          v1=row['v1']*.5) for row in traces[1]]
        self.assertEqual(source_cycles(wires,traces,{source}), ([[0,1]],set()))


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
