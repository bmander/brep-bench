import unittest
import numpy as np
from local_seam import CellSpeeds, LocalMetric, fit_trim
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_seam'), 'build the release trim kernel')
class LocalTests(unittest.TestCase):
    def setUp(self):
        self.chart = dict(u=np.array([0.,0.,.5,1.,1.]), v=np.array([0.,0.,1.,1.]),
                          k=1, l=1, p=np.array([[[x,y,0.] for y in (0.,2.)]
                                               for x in (0.,.5,50.5)]))
        self.cells = CellSpeeds(self.chart)
        self.t = np.array([0.,0.,1.,1.])

    def test_tube_crosses_velocity_jump(self):
        for end, speed in ((.49,1.), (.49999,100.)):
            p = np.array([[.2,.1],[end,.2]])
            b = self.cells.bounds(self.t,1,p,.000075)
            np.testing.assert_allclose(b.speeds,[[speed,2.]])

    def test_out_of_domain(self):
        p = np.array([[-.3,.1],[.2,.2]])
        self.assertIsNone(self.cells.bounds(self.t,1,p,.000075))

    def test_stationary_chart_still_requires_tube(self):
        metric = LocalMetric(np.zeros((1,2)),np.full(2,.00001),.0001)
        self.assertGreater(metric.cost(np.array([[.00002,0.]]))[0], .0001)

    def test_repeated_knots_and_endpoints(self):
        t = np.repeat([0.,.1,1.], [3,2,3])
        points = np.array([[.1,.1],[.11,.11],[.12,.12],[.21,.21],[.3,.3]])
        b = self.cells.bounds(t,2,points,.000075)
        u,k,q,e = fit_trim(t,2,points,.000075,b)
        self.assertLess(len(q),len(points))
        self.assertLessEqual(e,.000075)
        np.testing.assert_array_equal(points[[0,-1]],q[[0,-1]])
        with self.assertRaises(ValueError):
            fit_trim(t,2,points,.0001,b)

    def test_invalid_speed(self):
        with self.assertRaises(ValueError):
            LocalMetric(np.array([[-1.,0.]]), np.ones(2), .0001)

    def test_subdivision_hulls_and_extrapolation(self):
        from trim_subdivision import refine_arcs
        net = np.array([[0.,0.],[.5,2.],[1.,0.]])
        extra = np.array([[1.,0.],[1.1,.1],[1.,0.],[1.1,.05]])
        arcs = dict(counts=np.array([3,0],dtype=np.uint8),
                    b=np.stack([np.zeros_like(extra),extra]),
                    p=np.stack([net,np.zeros_like(net)]))
        boxes = refine_arcs(arcs,3)
        np.testing.assert_array_equal(boxes[0], extra)
        np.testing.assert_array_equal(boxes[1:-1,3],boxes[2:,2])
        self.assertEqual(boxes[1:,1,1].max(),1.)
        for i,box in enumerate(boxes[1:]):
            t = np.linspace(i/8,(i+1)/8,41)
            xy = np.c_[t,4*t*(1-t)]
            self.assertTrue((xy >= box[0]).all() and (xy <= box[1]).all())
