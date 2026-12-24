"""Independent checks for batched QR, continuity and post-fit auditing."""
import unittest

import numpy as np
from scipy.interpolate import BSpline

import grouped_fit as fit
from tangent_transport import compare
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_group_qr'), 'build the release trim kernel')
class GroupedFit(unittest.TestCase):
    def test_weighted_projection(self):
        rng = np.random.default_rng(33)
        for k in (1, 3, 7, 10, 12):
            t = np.repeat([0., .1, .31, .47, .52, 1.], [k+1, 1, k, k, 1, k+1])
            x = fit.nodes(np.unique(t), 2*k+3)
            a = BSpline.design_matrix(x,t,k)
            b = rng.normal(size=(len(x), 11))
            w = 10**rng.uniform(-2., 0., size=len(x))
            q, cost = fit.solve(a, k+1, w, b)
            expected = np.linalg.lstsq(w[:,None]*a.toarray(), w[:,None]*b, rcond=None)[0]
            np.testing.assert_allclose(a@q, a@expected, atol=1.e-9, rtol=1.e-9)
            np.testing.assert_allclose(cost, np.sum((w[:,None]*(a@q-b))**2,axis=0),
                                       atol=1.e-11, rtol=1.e-11)

    def test_unobserved_and_bad_rows(self):
        a = BSpline.design_matrix([0.,0.,0.,0.],[0.,0.,.5,1.,1.],1)
        with self.assertRaises(ValueError):
            fit.solve(a,2,np.ones(4),np.ones((4,3)))
        with self.assertRaises(ValueError):
            fit.solve(a,2,np.array([1.,2.,0.,1.]),np.ones((4,3)))

    def test_adjacent_repeated_knots(self):
        k = 5
        rng = np.random.default_rng(9)
        t = np.repeat([0.,1.],k+1)
        p = rng.normal(size=(k+1,2,3))
        curve = BSpline(t,p,k)
        for x in (.1,.27,.31,.42,.81):
            curve = curve.insert_knot(x, k)
        z = dict(u=curve.t,v=np.array([0.,0.,1.,1.]),p=curve.c,k=k,l=1)
        q,bound,_ = next(fit.candidate(z,None,1.e-6,1.e-8))
        self.assertEqual(q['p'].shape, p.shape)
        self.assertLessEqual(bound, 1.e-6)
        np.testing.assert_allclose(q['p'],p,atol=1.e-7,rtol=0.)

    def test_joint_refinement_sees_narrow_peak(self):
        def chart(x):
            p = np.zeros((len(x),2,3))
            p[:,:,0] = np.array(x)[:,None]
            return dict(k=1,l=1,p=p,u=np.r_[0.,x,1.],v=np.array([0.,0.,1.,1.]))
        a = chart([0.,.27,.9,1.])
        b = chart([0.,.49999,.5,.50001,1.])
        def error():
            return compare(a,b,None,.001,.001,transport=False,joint=True)[0].max()
        self.assertLess(error(),1.e-12)
        b['p'][2,0,1] = .003
        self.assertGreater(error(),.001)
        with self.assertRaises(ValueError):
            compare(a,b,None,.001,.001,joint=True)

    def test_preserve_kink_and_seam(self):
        x = np.linspace(0.,1.,9)
        p = np.zeros((len(x),2,3))
        p[:,:,0] = abs(x[:,None]-.5)
        z = dict(k=1,l=1,p=p,u=np.r_[0.,x,1.],v=np.array([0.,0.,1.,1.]))
        q,_,_ = next(fit.candidate(z,None,1.e-6,1.e-8,periodic=True))
        self.assertIn(.5, q['u'])
        np.testing.assert_array_equal(q['p'][0],q['p'][-1])

    def test_correlated_moves_outside_control_box(self):
        from math import comb
        from grid_elimination import sweep
        # Two Chebyshev arcs of height .084 * tol. The signed jump of
        # the first differences requires 1.008 * tol in a uniform pole
        # box. The geometric fit can remove all twelve copies together.
        k, tol = 12, 1.e-5
        c = np.array([(-1)**j*comb(2*k,2*j)/comb(k,j) for j in range(k+1)])
        p = np.zeros((2*k+1,2,3))
        p[:,:,0] = np.r_[c,c[1:]][:,None]*.084*tol
        p[:,:,1] = [0.,1.]
        p[:,:,2] = np.linspace(0.,1.,len(p))[:,None]
        u = np.repeat([0.,.5,1.],[k+1,k,k+1])
        z = dict(u=u,v=np.array([0.,0.,1.,1.]),p=p,k=k,l=1)
        t,_ = sweep(u,k,p,np.full(p.shape[:2],tol))
        np.testing.assert_array_equal(t,u)
        q,bound,_ = next(fit.candidate(z,None,tol,1.e-8))
        self.assertEqual(len(q['p']),k+1)
        self.assertLessEqual(bound,tol)
        x = np.linspace(0.,1.,1025)
        error = BSpline(u,p,k)(x)-BSpline(q['u'],q['p'],k)(x)
        self.assertLessEqual(np.linalg.norm(error,axis=2).max(),bound)
