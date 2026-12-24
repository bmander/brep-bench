import unittest
from math import comb

import numpy as np
from scipy.interpolate import BSpline

from removal_projection import constraints, project, prune
from terminal_hull import radius, restricted_rows
from trim_sampling import KERNEL


class RemovalTests(unittest.TestCase):
    @unittest.skipUnless(hasattr(KERNEL, 'trim_removal_scores'), 'build the release trim kernel')
    def test_weighted_projection_matches_each_direct_solve(self):
        x = np.linspace(0, 1, 181)
        w = .4 + x*x
        b = np.random.default_rng(677).normal(size=(len(x), 8))
        for k in (1, 3, 5, 10):
            t = np.r_[np.zeros(k+1), .11, [.34]*k, [.51]*max(1,k-1), .87, np.ones(k+1)]

            def direct(knots):
                a = BSpline.design_matrix(x, knots, k)
                p = np.linalg.lstsq(a.toarray()*w[:,None], b*w[:,None], rcond=None)[0]
                return a, p, a @ p - b

            a, p, residual = direct(t)
            ids, scores = project(t, k, a, w, p, residual)
            self.assertEqual(len(ids), 4)
            expected = [abs(direct(np.delete(t, j))[2]).max() for j in ids]
            np.testing.assert_allclose(scores, expected, atol=2e-10, rtol=0)

    @unittest.skipUnless(hasattr(KERNEL, 'trim_removal_scores'), 'build the release trim kernel')
    def test_polynomial_and_unattainable_budget(self):
        t = np.r_[np.zeros(3), np.linspace(0., 1., 20), np.ones(3)]
        x = np.linspace(0., 1., 200)
        b = np.stack([x, x*x, x**3], axis=1)
        simple = prune(t, 3, x, b, 1e-10)
        np.testing.assert_equal(simple, np.repeat([0., 1.], 4))
        np.testing.assert_equal(prune(t, 3, x, np.sin(100*b), 1e-10), t)

    def test_invalid(self):
        for knots in ([0, 0, .1, .4, 1, 1, 1], [0, 0, 0, .2, .2, .2, 1, 1, 1]):
            with self.assertRaises(ValueError):
                constraints(np.array(knots), 2)

    def test_terminal_hulls(self):
        t = [0, 0, 0, .4, 1, 1, 1]
        c = np.array([0., 4., -1., 1.])
        for lo, hi in ((-.01, .08), (.4, 1.02)):
            i, rows = restricted_rows(t, 2, lo, hi)
            s = np.linspace(0., 1., 51)
            b = np.array([comb(2,j)*s**j*(1-s)**(2-j) for j in range(3)])
            values = b.T @ np.array(rows, dtype=float) @ c[i:i+3]
            np.testing.assert_allclose(values, BSpline(t,c,2)(lo+s*(hi-lo)), atol=1e-13)
        with self.assertRaises(ValueError):
            restricted_rows(t, 2, .3, .41)
        line = restricted_rows([0,0,1,1], 1, 0, 1)
        self.assertEqual(radius(line,line,lambda i,j: (3*i,4*j,0),(0,0,0)),5.)

    @unittest.skipUnless(hasattr(KERNEL, 'trim_removal_scores'), 'build the release trim kernel')
    def test_contact_grid_preserves_affine_band(self):
        from contact_reduction import reduce_band
        u = np.repeat([.23, .92], 11)
        v = np.repeat([-1., 3.], 11)
        x, y = np.meshgrid(np.linspace(*u[[0,-1]], 11), np.linspace(-1., 3., 11), indexing='ij')
        p = np.stack([x,y,x-2*y], axis=2)
        small = reduce_band(u, v, p)
        self.assertEqual(small['p'].shape, (6,11,3))
        np.testing.assert_allclose(BSpline(small['u'],small['p'],5)(x[:,0]), p, atol=1e-12)
        with self.assertRaises(ValueError):
            reduce_band(u, v, p, budget=-1.)
