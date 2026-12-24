"""Regression tests for fixed-boundary patch decomposition."""
import unittest

import numpy as np
from scipy.interpolate import NdBSpline

from patch_inlay import clear, gap, propose_tile, rectangle, tile
from trim_sampling import KERNEL


def loop(low, high):
    xy = np.array([[low,low],[low,high],[high,high],[high,low]])
    end = np.roll(xy,-1,axis=0)
    return np.stack([np.minimum(xy,end),np.maximum(xy,end),xy,end],axis=1)


@unittest.skipUnless(hasattr(KERNEL,'trim_inlay'), 'build the release trim kernel')
class InteriorPatch(unittest.TestCase):
    def setUp(self):
        knots = np.repeat(np.arange(21,dtype=float),[4]+[3]*19+[4])
        u,v = np.meshgrid(*([np.linspace(0.,1.,61)]*2),indexing='ij')
        self.z = dict(u=knots,v=knots,k=3,l=3,p=np.stack([u,v,u*v],axis=2))
        self.hull = loop(0.,20.)

    def test_full_knot_windows_and_seams(self):
        count,rect = rectangle(self.z,self.hull)
        np.testing.assert_array_equal(rect,[[1,19],[1,19]])
        self.assertEqual(count,53**2)
        changed = clear(self.z,rect)
        self.assertFalse(np.array_equal(self.z['p'],changed))
        x,y = np.meshgrid(np.linspace(0.,20.,61),np.linspace(0.,20.,61))
        uv = np.c_[x.ravel(),y.ravel()]
        outside = uv[((uv<=1)|(uv>=19)).any(axis=1)]
        def evaluate(p):
            return NdBSpline((self.z['u'],self.z['v']),p,(3,3))(outside)
        np.testing.assert_array_equal(evaluate(self.z['p']),evaluate(changed))
        a = tile(self.z,rect)
        c,bound,seam = propose_tile(a)
        self.assertLess(c['p'].size,a['p'].size)
        self.assertLessEqual(bound,.00012)
        self.assertLessEqual(seam,.00012)
        c['p'][0,0,0] += .01
        self.assertGreater(gap(a,c),.001)

    def test_avoid_hole(self):
        _,rect = rectangle(self.z,np.vstack([self.hull,loop(8.,12.)]))
        self.assertTrue(np.any(rect[:,1]<8.) or np.any(rect[:,0]>12.))
        self.assertIsNone(rectangle(self.z,np.vstack([self.hull,loop(.5,19.5)])))

    def test_reject_invalid_supports(self):
        for z in (dict(self.z,closed=True),dict(self.z,rational=True),
                  dict(self.z,k=4),dict(self.z,u=self.z['u'][::-1])):
            with self.assertRaises(ValueError):
                rectangle(z,self.hull)
        with self.assertRaises(ValueError):
            clear(self.z,[[0.,4.],[1.,10.]])
