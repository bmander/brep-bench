"""Whole-cell tests for the optional tensor STEP pass."""
import unittest
import numpy as np
from scipy.interpolate import NdBSpline
from trim_sampling import KERNEL
from tensor_reduction import audit, candidate, restore


@unittest.skipUnless(hasattr(KERNEL, 'trim_tensor_bound'), 'build the release trim kernel')
class TensorReduction(unittest.TestCase):
    def test_tight_support_and_mixed_term(self):
        # 4 B_1^2(u) B_1^2(v) peaks at one. The four corners all vanish.
        t = np.repeat([0.,1.],3)
        z = dict(u=t,v=t,k=2,l=2,p=np.zeros((3,3,3)))
        altered = dict(z,p=z['p'].copy())
        altered['p'][1,1,2] = 4.
        a, b = audit(z,altered,None,1.,1.)
        self.assertAlmostEqual(a,np.sqrt(3))
        self.assertEqual(a,b)
        altered['p'][1,1,0] = np.nan
        with self.assertRaises(ValueError):
            audit(z,altered,None,1.,1.)

    def test_invalid_inputs(self):
        t = np.repeat([0.,1.],3)
        z = dict(u=t,v=t,k=2,l=2,p=np.zeros((3,3,3)))
        for fit in (dict(z,k=3),dict(z,u=t+1.),dict(z,p=z['p'][:2])):
            with self.assertRaises(ValueError):
                audit(z,fit,None,.001,.001)
        with self.assertRaises(ValueError):
            audit(z,z,None,.001,0.)
        with self.assertRaises(ValueError):
            audit(z,z,np.zeros((1,2,2)),.001,.001)

    def test_smooth_net(self):
        knots = np.repeat(np.linspace(0.,1.,7),[4,3,3,3,3,3,4])
        u,v = np.meshgrid(*([np.linspace(0.,1.,19)]*2),indexing='ij')
        p = np.stack([u,v,u*v],axis=2)
        z = dict(u=knots,v=knots,k=3,l=3,p=p)
        fit,(a,b) = candidate(z,None)
        self.assertLess(fit['p'].size,p.size//2)
        self.assertLess(max(a,b),.00002)
        uv = np.random.default_rng(73).random((501,2))
        actual = NdBSpline((fit['u'],fit['v']),fit['p'],(3,3))(uv)
        expected = np.column_stack([uv,uv[:,0]*uv[:,1]])
        self.assertLessEqual(np.linalg.norm(actual-expected,axis=1).max(),a+1.e-12)

    def test_local_restoration(self):
        grid = np.linspace(0.,1.,13)
        t = np.repeat(grid,[4]+[3]*11+[4])
        u = np.repeat(grid,[4]+[1]*11+[4])
        p = np.zeros((len(t)-4,len(t)-4,3))
        p[16,16,1] = 1.
        original = dict(u=t,v=t,k=3,l=3,p=p)
        approx = dict(original,u=u,v=u,p=np.zeros((len(u)-4,len(u)-4,3)))
        failed = np.zeros((24,24),bool)
        failed[10:12,10:12] = True
        changed = restore(original,approx,failed)
        self.assertLess(changed['p'].size,p.size)
        self.assertLess(audit(original,changed,None,.001,.001)[0],1.e-10)
