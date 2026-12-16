"""Polynomial exchange chart reduction and its coefficient checks."""
import unittest
from unittest.mock import patch

import numpy as np
from scipy.interpolate import BSpline, NdBSpline

from compact_chart import _extraction, _halves, compact


def refine(breaks, k, poles):
    curve = BSpline(np.r_[[breaks[0]]*(k+1), [breaks[-1]]*(k+1)], poles, k)
    for t in breaks[1:-1]:
        curve = curve.insert_knot(t, k)
    return curve.t, curve.c


class CompactChart(unittest.TestCase):
    def test_nonuniform_extraction(self):
        # Verify the sparse colouring against independent knot insertion.
        breaks = np.array([0., .0001, .17, .52, .86, 1.])
        counts = np.array([7, 1, 5, 7, 3, 7])
        t, matrix = _extraction(breaks, counts, 7)
        original = BSpline(t, np.eye(matrix.shape[1]), 7)
        for x, n in zip(breaks[1:-1], counts[1:-1]):
            original = original.insert_knot(x, int(7-n)) if n < 7 else original
        np.testing.assert_allclose(matrix.toarray(), original.c, atol=1e-15)

    def test_midpoint_subdivision(self):
        p = np.random.default_rng(2).normal(size=(19, 3))
        s = BSpline(np.r_[[0.]*10, [.4]*9, [1.]*10], p, 9)
        split = s.insert_knot(.2, 9).insert_knot(.7, 9)
        np.testing.assert_allclose(_halves(9, 2) @ p,
                                   split.c[np.r_[0:19, 18:37]], atol=2e-14)

    def test_two_axes_preserve_a_tensor_patch(self):
        k = 8
        net = np.random.default_rng(1).normal(size=(9, 9, 3))
        u, p = refine(np.linspace(-.3, 2, 11), k, net)
        v, q = refine(np.linspace(-1, 1, 8), k, p.transpose(1, 0, 2))
        poles = q.transpose(1, 0, 2)
        a, b, r = compact(k, k, u, v, poles)
        self.assertLess(r.size, poles.size/4)
        xy = np.random.default_rng(4).uniform([-.3, -1], [2, 1], size=(1000, 2))
        delta = NdBSpline((a,b), r, (k,k))(xy) - NdBSpline((u,v), poles, (k,k))(xy)
        self.assertLess(np.max(np.linalg.norm(delta, axis=1)), 2e-8)

    def test_corner_keeps_full_multiplicity(self):
        k = 8
        u, p = refine(np.linspace(0, 1, 13), k, np.zeros((9, 3, 3)))
        v = [0.]*3 + [1.]*3
        p[48:, :, 2] = np.linspace(0, 1, len(p)-48)[:, None]
        a, _, r = compact(k, 2, u, v, p)
        self.assertEqual(np.count_nonzero(a == .5), k)
        self.assertLess(len(r), len(p))

    def test_bad_proposal_cannot_override_the_residual_check(self):
        k = 8
        u, p = refine(np.linspace(0, 1, 13), k, np.ones((9, 3, 3)))
        v = [0.]*3 + [1.]*3
        with patch('compact_chart.solveh_banded', side_effect=lambda _, rhs, **kw: rhs*0) as solve:
            a, _, r = compact(k, 2, u, v, p)
            self.assertTrue(solve.called)
            np.testing.assert_array_equal(a, u)
            np.testing.assert_array_equal(r, p)

    def test_existing_simple_knots_are_unchanged(self):
        k = 3
        t = np.r_[[0.]*4, .1, .7, [1.]*4]
        p = np.random.default_rng(5).normal(size=(6, 6, 3))
        u, v, r = compact(k, k, t, t, p)
        np.testing.assert_array_equal(t, u)
        np.testing.assert_array_equal(t, v)
        np.testing.assert_array_equal(p, r)
