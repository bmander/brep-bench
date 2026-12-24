"""Clamped domain restriction, coverage and seam consistency."""
import unittest
import numpy as np
from scipy.interpolate import NdBSpline, BSpline

from rim_bands import layout, restrict, segment, fit
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_rim'), 'build the release trim kernel')
class RimBands(unittest.TestCase):
    def setUp(self):
        self.u = np.repeat([0., .1, .19, .35, .8, 1.], [4,1,2,3,1,4])
        self.v = np.repeat([0., .31, .6, .7, 1.], [3,1,1,2,3])
        p = np.random.default_rng(3).normal(size=(len(self.u)-4,len(self.v)-3,3))
        self.z = dict(u=self.u,v=self.v,k=3,l=2,p=p)
        self.rect = np.array([[.19,.8],[.31,.7]])

    def test_exact_cover_and_restriction(self):
        source = NdBSpline((self.u,self.v),self.z['p'],(3,2))
        x,y = (np.unique(t) for t in (self.u,self.v))
        mid = np.stack(np.meshgrid((x[1:]+x[:-1])/2,(y[1:]+y[:-1])/2),axis=-1)
        for axis in (0,1):
            charts = layout(self.z,self.rect,axis,[2,3,0,1])
            count = np.zeros(mid.shape[:2],dtype=int)
            for rect,i,j,prev in charts:
                self.assertEqual(charts[prev][2],i)
                self.assertEqual(charts[j][3],i)
                s = restrict(self.z,rect)
                count += np.all((mid>=rect[:,0]) & (mid<rect[:,1]),axis=-1)
                q = np.stack(np.meshgrid(*[np.linspace(a,b,17) for a,b in rect]),axis=-1)
                got = NdBSpline((s['u'],s['v']),s['p'],(3,2))(q)
                np.testing.assert_allclose(got,source(q),atol=1.e-12)
            count += np.all((mid>=self.rect[:,0]) & (mid<self.rect[:,1]),axis=-1)
            np.testing.assert_array_equal(count,1)

    def test_non_knot_vertex_on_trim(self):
        p = self.z['p'][:,0]
        start,stop = .035,.91
        t,q = segment(self.u,3,p,start,stop)
        x = np.linspace(start,stop,500)
        np.testing.assert_allclose(BSpline(t,q,3)(x),BSpline(self.u,p,3)(x),atol=1.e-12)

    def test_reject_bad_layout(self):
        for order in ([0,1,0,3],[1,0,3,2],[0,1,3,2]):
            with self.assertRaises(ValueError):
                layout(self.z,self.rect,0,order)
        with self.assertRaises(ValueError):
            layout(self.z,self.rect+.01,0,[0,1,2,3])
        with self.assertRaises(ValueError):
            fit(self.z,0.)

    def test_fitted_band(self):
        t = np.repeat(np.linspace(0.,1.,8),[4]+[3]*6+[4])
        u,v = np.meshgrid(*([np.linspace(0.,1.,22)]*2),indexing='ij')
        z = dict(u=t,v=t,k=3,l=3,p=np.stack((u,v,u*v),axis=2))
        c,bound = fit(z)
        self.assertLess(c['p'].size,z['p'].size)
        pts = np.random.default_rng(2).random((100,2))
        a = NdBSpline((t,t),z['p'],(3,3))(pts)
        b = NdBSpline((c['u'],c['v']),c['p'],(3,3))(pts)
        self.assertLessEqual(np.linalg.norm(a-b,axis=1).max(),bound+1.e-12)


class LineEnclosure(unittest.TestCase):
    def test_diagonal_dependency(self):
        from rim_bands import subdivide_line
        # u-v is identically zero along (t,t). Its rectangular hull
        # on each restricted interval has absolute bound b-a.
        bound = subdivide_line(0.,.031,lambda a,b:b-a)
        self.assertLessEqual(bound,.001)
        self.assertTrue(np.isinf(subdivide_line(0.,.031,lambda a,b:b-a,depth=4)))

    def test_rejection_is_local(self):
        from rim_bands import subdivide_line
        def defect(a,b):
            return .002 if a<=.93<=b else .00001
        self.assertTrue(np.isinf(subdivide_line(0.,1.,defect)))
        self.assertTrue(np.isinf(subdivide_line(0.,1.,lambda a,b:np.nan)))
