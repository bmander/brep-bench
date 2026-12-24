"""Regression cases for common-parameter seam simplification."""
import unittest
import numpy as np
from scipy.interpolate import BSpline
from seam_reduction import compare, reduce_curve, support_bounds
from seam_step import simplify, serialize, CURVE, POINT, floats, knots
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_seam'), 'build the release trim kernel')
class SeamReduction(unittest.TestCase):
    def test_high_degree_and_retained_corner(self):
        # Two straight segments with a turn, raised to degree 14.
        v = np.linspace(0., 1., 15)
        a = np.zeros((29, 3))
        a[:15, 0] = v
        a[14:, 0] = 1.
        a[14:, 1] = v
        t = np.repeat([0., .35, 1.], [15,14,15])
        u,k,b,gap = reduce_curve(t,14,a,1.e-7)
        self.assertLess(len(b), len(a))
        self.assertLess(gap, 1.e-10)
        grid = np.linspace(0., 1., 501)
        np.testing.assert_allclose(BSpline(t,a,14)(grid), BSpline(u,b,k)(grid), atol=1.e-10)
        np.testing.assert_array_equal(a[[0,-1]], b[[0,-1]])

    def test_independent_span_bounds(self):
        rng = np.random.default_rng(281)
        for p in (3,7,11,14):
            x = np.array([0., .002, .26, .52, .88, 1.])
            t = np.r_[np.zeros(p), x, np.ones(p)]
            a = rng.normal(size=(len(t)-p-1,3))
            u = np.r_[np.zeros(6), .26, .52, .52, np.ones(6)]
            b, err = compare(t,p,a,u,5)
            for j in range(len(x)-1):
                g = np.linspace(x[j],x[j+1],101)
                d = np.abs(BSpline(t,a,p)(g)-BSpline(u,b,5)(g))
                self.assertTrue(np.all(d <= err[j+p]+1.e-12))

    def test_parameter_distance_is_scaled(self):
        t = np.array([0.,0.,1.,1.])
        net = np.array([[[0.,0.,0.],[0.,1.,0.]],[[100.,0.,0.],[100.,1.,0.]]])
        box = support_bounds(net,(1,1),(t,t))
        np.testing.assert_allclose(box.speed,[100.,1.])
        p = np.zeros((12,2))
        p[4,0] = 1.e-5
        knots0 = np.repeat([0.,1.],12)
        self.assertIsNone(reduce_curve(knots0,11,p,1.e-6,box))
        p[4,0] = -1.e-9
        self.assertIsNone(reduce_curve(knots0,11,p,1.e-6,box))

    def test_rewrite_private_points_only(self):
        t = np.repeat([0.,1.],15)
        pts = np.linspace([1.e-9,0.,0.],[1.,2.,3.],15)
        data = b'\nDATA;\n'+serialize(1,t,14,pts)+b'\nENDSEC;'
        import io
        output = simplify(data,io.StringIO())
        self.assertLess(len(output),len(data))
        c = CURVE.search(output)
        u = knots(c[4],c[5])
        p = np.array([floats(m[2]) for m in POINT.finditer(output)])
        self.assertLess(compare(t,14,pts,u,int(c[2]),p)[1].max(),1.e-12)
        shared = data.replace(b'ENDSEC;', b"#17=VERTEX_POINT('',#2);\nENDSEC;")
        self.assertEqual(simplify(shared,io.StringIO()),shared)

    def test_imported_line_outside_clamped_knot(self):
        from OCP.TopoDS import TopoDS_Edge, TopoDS_Face
        from OCP.TopAbs import TopAbs_REVERSED
        from OCP.BRep import BRep_Builder
        from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeVertex
        from OCP.gp import gp_Pnt, gp_Pnt2d, gp_Dir2d
        from OCP.Geom2d import Geom2d_Line
        from trim_panels import surface
        from seam_reduction import collapsed_line_bound
        net = np.array([[[0.,0.,0.],[0.,1.,0.]],[[2.,0.,0.],[2.,1.,0.]]])
        t = np.array([0.,0.,1.,1.])
        f = TopoDS_Face()
        edge = TopoDS_Edge()
        builder = BRep_Builder()
        builder.MakeFace(f, surface(1,1,t,t,net,[]), 1.e-7)
        builder.MakeEdge(edge)
        builder.Degenerated(edge,True)
        v = BRepBuilderAPI_MakeVertex(gp_Pnt(2.,.4,0.)).Vertex()
        builder.Add(edge,v)
        builder.Add(edge,v.Oriented(TopAbs_REVERSED))
        line = Geom2d_Line(gp_Pnt2d(1.,.4),gp_Dir2d(1.,0.))
        builder.UpdateEdge(edge,line,f,1.e-7)
        builder.Range(edge,f,0.,2.e-8)
        gap = collapsed_line_bound(f,edge)
        self.assertTrue(4.e-8 <= gap < 4.01e-8, gap)
        builder.Range(edge,f,0.,.01)
        self.assertTrue(np.isinf(collapsed_line_bound(f,edge)))
