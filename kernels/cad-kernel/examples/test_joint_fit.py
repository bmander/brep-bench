"""Regression checks for signed pole corrections and adaptive constraints."""
import unittest

import numpy as np
from scipy.sparse import csr_matrix

from curve_guard import check
from joint_fit import joint, lp
from test_curve_guard import loop
from trim_sampling import KERNEL


class Slabs(unittest.TestCase):
    def test_signed_correction_with_different_widths(self):
        # The first row alone can be fit with one pole. The second
        # requires the other pole to move in the opposite direction.
        a = csr_matrix([[1., 0., 0.], [.5, 0., .5]])
        rows, change = lp(a.copy(), np.array([1., 0.]), np.array([.01, .1]), 2.)
        np.testing.assert_array_equal(rows, [0, 2])
        np.testing.assert_allclose(change, [.99, -.79], atol=1.e-7)

    def test_contradictory_rows(self):
        a = csr_matrix([[1.], [1.]])
        self.assertIsNone(lp(a, np.array([1., 0.]), np.array([.01, .1]), 2.))


@unittest.skipUnless(hasattr(KERNEL, 'trim_curve_guard'), 'build the release trim kernel')
class JointFit(unittest.TestCase):
    def setUp(self):
        t = np.repeat([0., 1.], 3)
        p = np.zeros((3, 3, 3))
        p[:, :, 0] = np.linspace(0., 1., 3)[:, None]
        p[:, :, 1] = np.linspace(0., 1., 3)
        self.z = dict(u=t, v=t, k=2, l=2, p=p)
        self.q = dict(self.z, p=p.copy())
        self.q['p'][1, 1, 2] = .002
        self.arcs = loop([(0, 0), (1, 0)], [(1, 0), (1, 1)],
                         [(1, 1), (0, 1)], [(0, 1), (0, 0)])

    def test_interior_cut_and_trim_recheck(self):
        self.q['p'][0, 0, 2] = .00003
        trace = []
        fit = joint(self.z, self.q, self.arcs, .0001, 2.e-8, report=trace)
        self.assertIsNotNone(fit)
        self.assertGreater(trace[0][1], 0)
        self.assertGreater(trace[-1][0], trace[0][0])
        self.assertEqual(trace[-1][1:], (0, 0))
        self.assertFalse(check(self.z, fit, self.arcs, .0001, 2.e-8)[2].any())
        self.assertEqual(self.q['p'][0, 0, 2], .00003)

    def test_no_initial_trim_violation(self):
        trace = []
        fit = joint(self.z, self.q, self.arcs, .0001, 2.e-8, report=trace)
        self.assertEqual(trace[0][0], 0)
        self.assertIsNotNone(fit)

    def test_no_acceptance_when_constraint_limit_exhausted(self):
        self.assertIsNone(joint(self.z, self.q, self.arcs, .0001, 2.e-8, max_rows=1))

    def test_periodic_correction(self):
        self.z['ends'] = (-1., 2.)
        self.z['p'][-1] = self.z['p'][0]
        self.q['p'][0, 1, 1] += .0002
        self.q['p'][-1] = self.q['p'][0]
        fit = joint(self.z, self.q, self.arcs, .0001, 2.e-8)
        self.assertIsNotNone(fit)
        np.testing.assert_array_equal(fit['p'][0], fit['p'][-1])
