"""Span removal on synthetic charts independent of Benchy."""
import unittest
from unittest.mock import patch
import numpy as np
from scipy.interpolate import BSpline

from compact_step import replace, surface
from span_merge import merge_axis, merged
from test_step_condition import square
from trim_sampling import KERNEL


def knots(n, degree):
    return np.r_[0., np.repeat(np.linspace(0., 1., n+1), degree), 1.]


@unittest.skipUnless(hasattr(KERNEL, 'trim_blossom'), 'build release trim_kernel')
class SpanMerge(unittest.TestCase):
    def test_preserve_kink_and_merge_flat_neighbors(self):
        k = 5
        t = knots(8, k)
        x = np.linspace(0., 1., 41)
        p = np.stack([x, abs(x-.5), 1.-x], axis=1)[:, None, :]
        nt, q = merge_axis(t, k, p, np.full((16, 1), 1.e-7))
        np.testing.assert_array_equal(nt, knots(2, k))
        a = np.linspace(0., 1., 137)
        np.testing.assert_allclose(BSpline(t, p, k)(a), BSpline(nt, q, k)(a), atol=1.e-12)

    def test_odd_span_tail_survives(self):
        t = knots(3, 3)
        p = np.zeros((10, 1, 3))
        p[-2, 0, 0] = 2.
        nt, q = merge_axis(t, 3, p, np.full((6, 1), 1.e-6))
        np.testing.assert_array_equal(np.unique(nt), [0., 2./3., 1.])
        self.assertAlmostEqual(q[-2, 0, 0], 2.)

    def test_final_face_and_rejection(self):
        from OCP.BRepCheck import BRepCheck_Analyzer
        f = square()
        t = knots(4, 5)
        x, y = np.meshgrid(*[np.linspace(0., 1., 21)]*2, indexing='ij')
        p = np.stack((x, y, np.zeros_like(x)), axis=2)
        p[4, 4, 2] = 1.e-6
        s = surface(5, 5, t, t, p, [])
        replace(f, s, 1.e-6)
        self.assertIsNone(merged(f, s, 36))
        with patch('span_merge.ex.audit', side_effect=[.0003, .00022]):
            self.assertIsNone(merged(f, s, 441))
        z, edge, bound = merged(f, s, 441)
        self.assertEqual((z.NbUPoles(), z.NbVPoles()), (6, 6))
        self.assertLessEqual(edge, bound)
        for i, j in zip(x.flat, y.flat):
            self.assertLessEqual(s.Value(i, j).Distance(z.Value(i, j)), bound)
        replace(f, z, edge + 1.e-6)
        self.assertTrue(BRepCheck_Analyzer(f).IsValid())

    def test_periodic_check_covers_full_period(self):
        # The cylinder-like ring is a degree-elevated square with a
        # full-height seam. Keep every corner, merge each straight side.
        from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace
        t = knots(8, 3)
        x = np.linspace(0., 4., 25)
        u, v = np.meshgrid(x, np.linspace(0., 1., 25), indexing='ij')
        poles = np.stack((np.interp(u, range(5), [0, 1, 1, 0, 0]),
                          np.interp(u, range(5), [0, 0, 1, 1, 0]), v), axis=2)
        s = surface(3, 3, t, t, poles, [])
        s.SetUPeriodic()
        face = BRepBuilderAPI_MakeFace(s, 1.e-7).Face()
        q, edge, bound = merged(face, s, 600)
        self.assertTrue(q.IsUPeriodic())
        self.assertEqual(edge, bound)
        self.assertLess(bound, 1.e-10)
        for u in np.linspace(-1., 2., 80):
            self.assertAlmostEqual(q.Value(u, .3).Distance(s.Value(u, .3)), 0.)

    def test_pins_preserve_a_whole_original_span(self):
        t = knots(8, 3)
        p = np.zeros((25, 1, 3))
        p[7, 0, 2] = 1.e-6
        allowance = np.full((16, 1), 1.e-4)
        plain, _ = merge_axis(t, 3, p, allowance)
        self.assertEqual(len(np.unique(plain)), 2)
        nt, q = merge_axis(t, 3, p, allowance, [.29])
        self.assertTrue(np.isin([.25, .375], nt).all())
        x = np.linspace(.25, .375, 36)
        np.testing.assert_allclose(BSpline(t, p, 3)(x), BSpline(nt, q, 3)(x), atol=1.e-14)

    def test_protect_endpoints_if_joint_solve_cannot_fit_them(self):
        t = knots(8, 3)
        x, y = np.meshgrid(*[np.linspace(0., 1., 25)]*2, indexing='ij')
        p = np.stack((x, y, np.zeros_like(x)), axis=2)
        # A corner at u=.31 lies in a span different from the perturbation.
        # An interpolation across both spans can nevertheless move it.
        p[18, 0, 2] = 2.e-6
        f = square(.31)
        s = surface(3, 3, t, t, p, [])
        replace(f, s, 1.e-6)
        import span_merge
        with patch('step_condition.corrections', return_value=None), \
                patch('span_merge.fit', wraps=span_merge.fit) as fits:
            q, _, _ = merged(f, s, 625)
        self.assertEqual(fits.call_count, 2)
        self.assertLess(q.Value(.31, 0.).Distance(s.Value(.31, 0.)), 1.e-7)

    def test_readback_failure_retries_degree_only_on_fresh_copy(self):
        import os
        import tempfile
        from pathlib import Path
        from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
        import compact_step
        import step_export

        target = Path(os.environ.get('CARGO_TARGET_DIR', Path(__file__).resolve().parents[1]/'target'))
        if not (target/'release/examples/compact_points').is_file():
            self.skipTest('build compact_points')
        original = step_export.validate
        calls = []

        def reject_first(*args, **kw):
            calls.append(1)
            if len(calls) == 1:
                raise ValueError('unwanted healing')
            return original(*args, **kw)

        with tempfile.TemporaryDirectory() as folder, patch.dict(os.environ, BENCHY_COMPACT_STEP='packed'):
            out = Path(folder)/'box.step'
            shape = BRepPrimAPI_MakeBox(1., 2., 3.).Shape()
            with patch.object(step_export, 'validate', side_effect=reject_first), \
                    patch.object(compact_step, 'simplify_part', side_effect=[{0}, set()]) as simplify:
                compact_step.export(shape, out)
            tries = simplify.call_args_list
            self.assertEqual([(a.kwargs['lower_grids'], a.kwargs['merge_spans']) for a in tries],
                             [(True, True), (True, False)])
            self.assertFalse(tries[0].args[0].IsSame(tries[1].args[0]))
            self.assertTrue(out.is_file())

    def test_graph_change_only_reverts_the_implicated_merge(self):
        import os
        import tempfile
        from pathlib import Path
        from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
        import compact_step
        import step_export

        target = Path(os.environ.get('CARGO_TARGET_DIR', Path(__file__).resolve().parents[1]/'target'))
        if not (target/'release/examples/compact_points').is_file():
            self.skipTest('build compact_points')
        original = step_export.validate
        calls = []

        def added_edge(*args, **kw):
            wires, pairs, extra = original(*args, **kw)
            if not calls:
                extra[2] += 1
            calls.append(1)
            return wires, pairs, extra

        with tempfile.TemporaryDirectory() as folder, patch.dict(os.environ, BENCHY_COMPACT_STEP='packed'):
            shape = BRepPrimAPI_MakeBox(1., 2., 3.).Shape()
            with patch.object(step_export, 'validate', side_effect=added_edge), \
                    patch.object(compact_step, 'simplify_part', side_effect=[{1, 2}, {1}]) as simplify:
                compact_step.export(shape, Path(folder)/'box.step')
            first, retry = simplify.call_args_list
            self.assertFalse(first.args[0].IsSame(retry.args[0]))
            self.assertTrue(retry.kwargs['merge_spans'])
            self.assertTrue(retry.kwargs['lower_grids'])
            self.assertEqual(retry.kwargs['ordinary'], {2})
