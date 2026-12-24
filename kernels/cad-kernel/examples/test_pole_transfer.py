"""Bulk construction must preserve the whole OCCT surface record."""
import unittest
from unittest.mock import patch

import numpy as np

import pole_transfer as bulk
from trim_panels import _surface_by_row, surface


class GridTransfer(unittest.TestCase):
    def test_noncontiguous_mixed_degrees_and_repeated_knots(self):
        u = np.repeat([0., .4, .9, 1.], [4, 3, 2, 4])
        v = np.repeat([-1., .1, 1.], [3, 1, 3])
        p = np.random.default_rng(17).normal(size=(4, 9, 3)).transpose(1, 0, 2)
        ref = _surface_by_row(3, 2, u, v, p, [])
        actual = bulk.transfer(3, 2, u, v, p, _surface_by_row)
        self.assertIsNotNone(actual)
        self.assertEqual(bulk._bytes(ref), bulk._bytes(actual))

    def test_incompatible_stream_uses_reference_builder(self):
        u = np.r_[0., np.linspace(0., 1., 128), 1.]
        p = np.random.default_rng(15).normal(size=(128, 128, 3))
        with patch('pole_transfer._compatible', return_value=False) as check:
            result = surface(1, 1, u, u, p, [])
            check.assert_called_once()
        self.assertEqual(tuple(p[15, 70]), result.Pole(16, 71).Coord())

    def test_bad_dimensions_never_reach_reader(self):
        with patch('pole_transfer.BinTools_SurfaceSet') as reader:
            self.assertIsNone(bulk.transfer(2, 2, [0], [1], np.zeros((3, 3, 3)), _surface_by_row))
            reader.assert_not_called()

    def test_read_preserves_all_poles_and_returns_a_private_copy(self):
        u = np.r_[0., np.linspace(0., 1., 129), 1.]
        v = np.r_[0., 0., np.linspace(0., 2., 128), 2., 2.]
        p = np.random.default_rng(15).normal(size=(129, 129, 3))
        result = surface(1, 2, u, v, p, [])
        actual = bulk.read_poles(result)
        np.testing.assert_array_equal(p, actual)
        actual.fill(0.)
        with patch('pole_transfer._bytes', return_value=b'unknown'):
            np.testing.assert_array_equal(bulk.read_poles(result), p)
