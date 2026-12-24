"""Paired trims and the conservative UV crossing filter."""
from unittest import TestCase, skipUnless
from unittest.mock import patch

import numpy as np
from scipy.interpolate import make_interp_spline

import trim_accel as fast
import trim_panels as panels
from trim_sampling import TrimSampler


def register(sampler, poles, weights=()):
    p = np.array(poles,dtype=float)
    du,dv = np.array(p.shape[:2])-1
    u,v = (np.repeat([0.,1.],k+1) for k in (du,dv))
    args = int(du),int(dv),u,v,p,list(weights)
    sheet = panels.surface(*args)
    sampler.register(sheet,*args)
    return sheet


class PairedTests(TestCase):
    def test_native_and_reference_refinement(self):
        sampler = TrimSampler()
        a = register(sampler,[[[x,y,0.] for y in (0.,1.)] for x in (0.,2.)])
        b = register(sampler,[[[x,y,y-.5] for y in (0.,1.)] for x in (0.,.5,1.8)])
        t = np.array([0.,.01,.3,1.])
        h = np.full_like(t,.5)
        left = a,t,np.c_[(t+.8*t*t)/2,h]
        right = b,t,np.c_[t,h]
        # The input chord parameter makes the two charts curve
        # differently between the original visits.
        left = a,np.sqrt(t),left[2]
        right = b,left[1],right[2]
        native = panels.refine(left,right,sampler=sampler)
        with patch.object(fast,'_correct',None):
            ref = panels.refine(left,right,sampler=sampler)
        self.assertGreater(len(native[0][1]),len(t))
        for before,after,expected in zip((left,right),native,ref):
            np.testing.assert_array_equal(after[1],expected[1])
            np.testing.assert_allclose(after[2],expected[2],rtol=0.,atol=2.e-12)
            np.testing.assert_array_equal(after[2][np.searchsorted(after[1],before[1])],before[2])

    @skipUnless(fast._correct,'build the native trim kernel')
    def test_rational_pair_and_individual_fallback(self):
        sampler = TrimSampler()
        a = register(sampler,[[[x,y,0.] for y in (0.,1.)] for x in (0.,1.)])
        b = register(sampler,[[[x,.5,y-.5] for y in (0.,1.)] for x in (0.,1.)],
                     [[1.,1.],[.8,.8]])
        calls = []
        def backup(x,r):
            calls.append(x.copy())
            return x
        batch = fast.correction(sampler,a,b,5.e-7,False,False,backup)
        seeds = np.array([[.5,.49,.5,.51],[10.,.5,10.,.5],[.25,.5,.2,.499]])
        original = seeds.copy()
        result = batch(seeds,np.ones(3))
        np.testing.assert_array_equal(seeds,original)
        np.testing.assert_array_equal(calls,seeds[1:2])
        for x in result[[0,2]]:
            self.assertLess(a.Value(*x[:2]).Distance(b.Value(*x[2:])),5.e-7/16)

    @skipUnless(fast._correct,'build the native trim kernel')
    def test_scaled_nearly_tangent_planes(self):
        rng = np.random.default_rng(74599)
        for smooth in (False,True):
            cutoff = .001 if smooth else 1.e-5
            for factor in (0.,.01,.5,.99,1.01,2.,100.):
                angle = 2*np.arctan(factor*cutoff)
                for _ in range(8):
                    R,_ = np.linalg.qr(rng.normal(size=(3,3)))
                    tangents = np.array([[1.,0.,0.],[0.,1.,0.],[1.,0.,0.],
                                         [0.,np.cos(angle),np.sin(angle)]]) @ R
                    lengths = 10**rng.uniform(-1,1,4)
                    u,v,p,q = tangents*lengths[:,None]
                    sampler = TrimSampler()
                    def patch(x,y):
                        return register(sampler,[[(i-.5)*x+(j-.5)*y for j in (0.,1.)] for i in (0.,1.)])
                    a,b = patch(u,v),patch(p,q)
                    def reject(x,r):
                        return np.full(4,np.nan)
                    solve = fast.correction(sampler,a,b,5.e-7,smooth,True,reject)
                    seeds = .5+rng.uniform(-.05,.05,(24,4))
                    # In normalized coordinates the plane equations are linear.
                    # Ten steps reduce to one projection onto the retained modes.
                    jac = np.stack([u,v,-p,-q],axis=1)
                    rhs = jac@(seeds-.5).T
                    steps = np.linalg.lstsq(jac/lengths,rhs,rcond=cutoff)[0]
                    oracle = seeds-steps.T/lengths
                    result = solve(seeds,np.full(len(seeds),100.))
                    valid = np.isfinite(result[:,0])
                    # The kernel only continues by one end span. Every
                    # returned station should use the same rank as LAPACK.
                    np.testing.assert_array_equal(valid,((oracle>=-1.)&(oracle<=2.)).all(axis=1))
                    diff = abs((result[valid]-oracle[valid])*lengths).max(initial=0.)
                    self.assertLess(diff,1.e-8,(smooth,factor))

    def test_missing_net_retries_from_original_seed(self):
        calls = []
        def backup(x,r):
            calls.append(r)
            return x
        batch = fast.correction(None,None,None,5.e-7,False,False,backup)
        seeds = np.zeros((2,4))
        np.testing.assert_array_equal(batch(seeds,[.1,.2]),seeds)
        self.assertEqual(calls,[.1,.2])


class ScreenTests(TestCase):
    def setUp(self):
        self.square = [(0.,0.),(1.,0.),(1.,1.),(0.,1.)]

    def curves(self,points):
        return [(make_interp_spline([0.,1.],[p,q],k=1),False)
                for p,q in zip(points,points[1:]+points[:1])]

    @skipUnless(fast._simple,'build the native trim kernel')
    def test_traversal_and_disconnected_joint(self):
        poly = self.curves(self.square)
        self.assertTrue(fast.simple_wire(poly))
        self.assertTrue(fast.simple_wire([(c,True) for c,_ in poly[::-1]]))
        poly[1] = poly[1][0],True
        self.assertFalse(fast.simple_wire(poly))

    def test_crossing_and_cubic_excursion(self):
        a,b,c,d = self.square
        self.assertFalse(fast.simple_wire(self.curves([a,c,b,d])))
        ring = self.curves(self.square)
        ring[0] = make_interp_spline([0.,.25,.75,1.],[a,(.25,1.2),(.75,1.2),b]),False
        self.assertFalse(fast.simple_wire(ring))

    def test_checked_lift_and_deferred_lift(self):
        sampler = TrimSampler()
        s = register(sampler,[[[x,y,0.] for y in (0.,1.)] for x in (0.,1.)])
        pairs = self.curves(self.square)
        curves = {(i,0):(s,np.array([0.,1.]),c.c) for i,(c,_) in enumerate(pairs)}
        wire = [dict(arc=i,side=0,reversed='false') for i in range(4)]
        cache = {}
        base = panels.panel(wire,curves,sampler=sampler,cache=cache)
        self.assertEqual(set(cache),set(curves))
        self.assertTrue(all(cache[k][0] is curves[k] for k in cache))
        if fast._simple:
            with patch.object(panels,'BRepLib') as builder:
                trial = panels.panel(wire,curves,sampler=sampler,cache=cache,screen=True)
                builder.BuildCurves3d_s.assert_not_called()
            for k in base:
                self.assertIsNone(cache[k][2])
                np.testing.assert_array_equal(base[k],trial[k])
