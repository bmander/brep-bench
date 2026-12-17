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
from trim_panels import section_pair, lift_rings, interior_profile, bounded_step, report_crossings, surface, source_cycles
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


class CommonSection(unittest.TestCase):
    def test_correct_both_supports_and_keep_original_visits(self):
        from scipy.interpolate import make_interp_spline
        # The intersection satisfies u = s + .8 s² and v = t = .5.
        # The same space curve has different speeds on its two supports.
        k = [0.,0.,1.,1.]
        a = surface(1,1,k,k,[[[x,y,0.] for y in (0.,1.)] for x in (0.,2.)],[])
        b = surface(2,1,[0.,0.,0.,1.,1.,1.],k,
                    [[[x,y,y-.5] for y in (0.,1.)] for x in (0.,.5,1.8)],[])
        s = np.array([0.,.01,.3,1.])
        h = np.full_like(s,.5)
        x,y = np.c_[(s+.8*s*s)/2,h],np.c_[s,h]
        sampler = trim_sampling.TrimSampler()
        left,right = section_pair((a,s,x),(b,s,y),sampler)
        _,t,u = left
        self.assertGreater(len(t),len(s))
        np.testing.assert_array_equal(t,right[1])
        for pair in np.c_[x,y]:
            self.assertTrue((np.c_[u,right[2]]==pair).all(1).any())
        probes = np.linspace(0.,1.,4097)
        def lift(curve):
            sheet,t,q = curve
            return sampler.evaluate(sheet,make_interp_spline(t,q)(probes))
        self.assertLess(np.linalg.norm(lift(left)-lift(right),axis=1).max(),1.e-6)


class PeriodicLoops(unittest.TestCase):
    def test_hole_on_swept_edge_uses_time_and_the_correct_period(self):
        def ring(coords):
            return [dict(kind='Crossing',u1=u,v1=0.,t1=t) for u,t in coords]
        wires = {i:[dict(source='Edge(3)',arc=str(i),side='0',reversed='false')]
                 for i in (0,1)}
        # Outer and inner rings start on opposite sides of the cut.
        # The inner ring is more than half a turn from the first vertex.
        outer = [(6.,0.),(0.,0.),(4.,0.),(4.,1.),(0.,1.),(6.,1.),(6.,0.)]
        inner = [(2.,.2),(3.,.2),(3.,.8),(2.,.8),(2.,.2)]
        traces = {0:ring(outer),1:ring(inner)}
        periods = {'Edge(3)':10.}
        self.assertEqual(source_cycles(wires,traces,edge_periods=periods),([[0,1]],set()))
        u = np.array([q[0] for q in outer+inner])
        lift = lift_rings(u,10.,[len(outer)])
        np.testing.assert_array_equal(lift[len(outer):],[12.,13.,13.,12.,12.])
        traces[1] = ring([(u,t+1.) for u,t in inner])
        self.assertEqual(source_cycles(wires,traces,edge_periods=periods),([],set()))

    def test_winding_is_not_a_disk(self):
        with self.assertRaisesRegex(ValueError,'unpaired winding'):
            lift_rings(np.array([0.,4.,8.,0.]),10.)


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
