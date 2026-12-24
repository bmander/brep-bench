"""Tests for changing the degree on a common refinement of both splines."""
import unittest
import numpy as np
from scipy.interpolate import BSpline
from trim_sampling import KERNEL
from span_degree import axis, lower
from test_step_condition import square


@unittest.skipUnless(hasattr(KERNEL,'trim_blossom'),'build release trim_kernel')
class SpanDegree(unittest.TestCase):
    def test_refine_only_where_required(self):
        # A small quartic bump on the first span. The other spans are flat.
        d = 10
        t = np.repeat([0.,.5,.75,1.],[d+1,d,d,d+1])
        p = np.zeros((3*d+1,2,3))
        r = np.arange(d+1)
        p[:d+1,:,2] = (.025*r*(r-1)*(d-r)*(d-1-r)/(d*(d-1)*(d-2)*(d-3)))[:,None]
        op,kn = axis(t,d,p,3)
        self.assertGreater(len(np.unique(kn)),4)
        np.testing.assert_array_equal(np.unique(kn[kn>=.5]),[.5,.75,1.])
        self.assertLess(op.shape[0],len(p))
        q = (op@p.reshape(len(p),-1)).reshape(-1,2,3)
        x = np.linspace(0.,1.,2001)
        self.assertLessEqual(np.max(abs(BSpline(t,p,d)(x)-BSpline(kn,q,3)(x))),4.e-5)

    def test_decline_discontinuous_or_uneconomic_fit(self):
        t = np.repeat([0.,.5,1.],6)
        self.assertIsNone(axis(t,5,np.zeros((12,2,3)),3))
        t = np.r_[np.zeros(6),np.arange(1.,6.),np.full(6,6.)]
        self.assertIsNone(axis(t,5,np.zeros((11,2,3)),3))

    def test_low_degree_support_preserved(self):
        from OCP.BRep import BRep_Tool
        f = square()
        self.assertIsNone(lower(f,BRep_Tool.Surface_s(f)))

    def test_full_bernstein_check_and_face_install(self):
        from OCP.BRep import BRep_Tool
        from OCP.BRepCheck import BRepCheck_Analyzer
        from compact_step import replace
        from trim_panels import surface
        f = square()
        t = np.repeat([0.,.5,1.],[11,10,11])
        a = np.linspace(0.,1.,21)
        x,y = np.meshgrid(a,a,indexing='ij')
        p = np.stack((x,y,np.zeros_like(x)),axis=2)
        p[5,5,2] = 1.e-6
        z = surface(10,10,t,t,p,[])
        replace(f,z,1.e-6)
        self.assertIsNone(lower(f,z,limit=1.e-10))
        changed,bound = lower(f,z)
        self.assertEqual((changed.UDegree(),changed.VDegree()),(3,4))
        self.assertLessEqual(bound,.00018)
        replace(f,changed,bound+1.e-6)
        self.assertTrue(BRepCheck_Analyzer(f).IsValid())
        for u in np.linspace(0.,1.,15):
            for v in np.linspace(0.,1.,15):
                self.assertLessEqual(BRep_Tool.Surface_s(f).Value(u,v).Distance(z.Value(u,v)),bound)

    def test_rejected_readback_retries_from_fresh_snapshot(self):
        import os
        import tempfile
        from pathlib import Path
        from unittest.mock import patch
        import compact_step
        import step_export
        from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
        target = Path(os.environ.get('CARGO_TARGET_DIR',Path(__file__).resolve().parents[1]/'target'))
        if not (target/'release/examples/compact_points').is_file():
            self.skipTest('build compact_points')
        calls = []
        original = step_export.validate

        def one_failure(*args, **kw):
            calls.append(1)
            if len(calls)==1:
                raise ValueError('simulated readback rejection')
            return original(*args, **kw)

        with tempfile.TemporaryDirectory() as folder, patch.dict(os.environ, BENCHY_COMPACT_STEP='packed'):
            out = Path(folder)/'box.step'
            shape = BRepPrimAPI_MakeBox(1.,2.,3.).Shape()
            with patch.object(step_export,'validate',side_effect=one_failure), \
                    patch.object(compact_step,'simplify_part',wraps=compact_step.simplify_part) as simplify:
                compact_step.export(shape, out)
            attempts = simplify.call_args_list
            self.assertEqual([a.kwargs['lower_grids'] for a in attempts],[True,False])
            self.assertFalse(attempts[0].args[0].IsSame(attempts[1].args[0]))
            self.assertTrue(out.is_file())
