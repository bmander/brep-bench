"""Checks for component fitting on sparse, possibly aliased stencils."""
import unittest

import numpy as np
from scipy.sparse import csr_matrix, vstack
from scipy.sparse.csgraph import connected_components

from curve_guard import check
from joint_fit import block_update, components, local_precision, lp
from tangent_transport import domain
from test_curve_guard import loop
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_fit_blocks'), 'build the release trim kernel')
class Blocks(unittest.TestCase):
    def test_graph_partition(self):
        rng = np.random.default_rng(677)
        for n in (1, 2, 9, 127):
            a = csr_matrix((rng.random((n, 151)) < .012).astype(int))
            # Small test oracle. The actual implementation avoids forming
            # this potentially dense product.
            _, labels = connected_components(a @ a.T, directed=False)
            expected = {tuple(np.flatnonzero(labels == k)) for k in set(labels)}
            self.assertEqual({tuple(ix) for ix in components(a)}, expected)

    def test_separable_optimum(self):
        # Interleaved rows, disconnected supports and a spare pole.
        a = csr_matrix([[.2, 0., 0., .8, 0.], [0., .5, .5, 0., 0.],
                        [.9, 0., 0., .1, 0.], [0., 0., 1., 0., 0.]])
        rhs = np.array([[.7, 0.], [-1., 0.], [0., 1.], [.3, 0.]])
        widths = np.array([.02, .1, .01, .2])
        update = block_update(a, rhs, widths, 5., 2)
        self.assertTrue(np.all(abs(a @ update - rhs) <= widths[:, None] + 1.e-9))
        for d in range(2):
            _, w = lp(a, rhs[:, d], widths, 5.)
            self.assertAlmostEqual(np.sum(abs(w)), np.sum(abs(update[:, d])))
        np.testing.assert_array_equal(update[-1], [0., 0.])

    def test_cut_merges_blocks_and_exhausts_budget(self):
        a = csr_matrix(np.eye(2))
        self.assertIsNotNone(block_update(a, np.ones((2, 1)), np.zeros(2), 2., 1))
        joined = vstack([a, csr_matrix([[.5, .5]])])
        self.assertIsNone(block_update(joined, np.ones((3, 1)), np.zeros(3), 2., 2))
        self.assertIsNotNone(block_update(joined, np.ones((3, 1)), np.zeros(3), 2., 3))
        # A previously satisfied site still constrains its shared poles.
        self.assertIsNone(block_update(joined, np.array([[1.], [1.], [0.]]),
                                       np.zeros(3), 2., 3))

    def test_zero_row_and_invalid_data(self):
        a = csr_matrix([[0.], [1.]])
        self.assertIsNone(block_update(a, np.ones((2, 1)), np.zeros(2), 2., 2))
        ans = block_update(a, np.array([[0.], [1.]]), np.zeros(2), 2., 1)
        np.testing.assert_allclose(ans, [[1.]])
        with self.assertRaises(ValueError):
            block_update(a, np.array([[np.nan], [0.]]), np.zeros(2), 2., 1)

    def test_tiny_and_duplicate_weights(self):
        # A duplicate entry can arise when periodic copies become one pole.
        a = csr_matrix(([.5, .5, 1.e-12, 1.], [0, 0, 1, 1], [0, 3, 4]), shape=(2, 2))
        update = block_update(a, np.array([[1.], [-1.]]), np.zeros(2), 2., 1)
        np.testing.assert_allclose(update, [[1.], [-1.]])
        self.assertEqual(a.nnz, 4)

    def test_local_precision_rechecks_trim(self):
        t = np.repeat([0., 1.], 3)
        p = np.zeros((3, 3, 3))
        p[0, 0, 2] = .000000326
        p[1, 1, 2] = .000000288
        z = dict(u=t, v=t, k=2, l=2, p=p)
        arcs = loop([(0, 0), (1, 0)], [(1, 0), (1, 1)],
                    [(1, 1), (0, 1)], [(0, 1), (0, 0)])
        g = domain(z, arcs['b'], False)
        trace = []
        trial, _, _ = local_precision(z, z, arcs, g, .0001, 2.e-8,
                                      observe=lambda *x: trace.append(x))
        self.assertGreater(trace[0][-1], 0)
        self.assertEqual(trace[-1][-1], 0)
        self.assertFalse(check(z, trial, arcs, .0001, 2.e-8)[2].any())
        self.assertEqual(p[0, 0, 2], .000000326)
