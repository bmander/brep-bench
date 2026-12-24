"""Regression tests for the optional trimmed grid reduction."""
import unittest

import numpy as np

from masked_removal import reduce
from tangent_transport import compare
from test_curve_guard import loop
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_removal_scores'), 'build the release trim kernel')
class MaskedRemoval(unittest.TestCase):
    def setUp(self):
        # A triangular active region gives different masks along both axes.
        self.boxes = loop(*[
            [[0,0],[1,0]], [[0,1],[0,0]],
            *[[[1-x,x],[.95-x,x+.05]] for x in np.arange(20)/20]
        ])['b']
        t = np.r_[np.zeros(3),np.linspace(0.,1.,13),np.ones(3)]
        g = np.array([np.mean(t[i:i+3]) for i in range(1,len(t)-3)])
        x,y = np.meshgrid(g,g,indexing='ij')
        self.src = dict(u=t,v=t,k=3,l=3,p=np.stack([x,y,3*x-y],axis=2))

    def test_constrained_fit(self):
        result = reduce(self.src, self.src, self.boxes)
        self.assertIsNotNone(result)
        self.assertLess(result['p'].size, self.src['p'].size)
        errs, _, limits = compare(self.src, result, self.boxes, .00065, .00018,
                                  transport=False)
        self.assertTrue(np.all(errs <= limits))

    def test_checks_against_original(self):
        # The candidate is perfectly reducible but already displaced.
        q = dict(self.src,p=self.src['p']+[0,0,.003])
        self.assertIsNone(reduce(self.src, q, self.boxes))

    def test_invalid_budget(self):
        with self.assertRaises(ValueError):
            reduce(self.src, self.src, self.boxes, inner=1.e-5, edge=1.e-4)
