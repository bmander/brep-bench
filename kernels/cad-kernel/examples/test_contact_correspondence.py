"""The correction is only a proposal. Test the witness independently."""
import unittest

import numpy as np

from contact_correspondence import boundary_root, predict, seam_witness
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_contact_boundary'), 'build the release trim kernel')
class Contact(unittest.TestCase):
    def test_moving_jets(self):
        rng = np.random.default_rng(65)
        g, u, v, t, r = rng.normal(size=(5,64,3))
        a = rng.normal(size=(64,2))
        g[:,2] = 1 - (a*g[:,:2]).sum(1)
        steps = predict(g,a,u,v,t,r)
        for i in range(len(g)):
            # Differentiate the 3-coordinate lift and solve by SVD.
            lift = np.eye(3)[:,:2] - np.outer(np.r_[a[i],1],g[i,:2])
            J = np.column_stack([u[i],v[i],t[i]]) @ lift
            np.testing.assert_allclose(steps[i],np.linalg.lstsq(J,r[i],rcond=None)[0],
                                       rtol=1.e-9,atol=1.e-11)

    def test_boundary_rechecks_equation_and_orientation(self):
        class Plane:
            sign = 1
            def velocity(self,t):
                return np.zeros((len(t),2))
            def evaluate(self,q):
                return None,q[:,2]-2*q[:,0],np.tile([-2.,0.,1.],(len(q),1))
        p = Plane()
        start = np.array([[.5001,.5,1.0002]])
        q,ok = boundary_root(p,start,np.zeros(3),np.ones(3))
        self.assertTrue(ok[0])
        np.testing.assert_allclose(q,[[.5,.5,1.]])
        p.sign = -1
        self.assertFalse(boundary_root(p,start,np.zeros(3),np.ones(3))[1][0])


class Adjacent(unittest.TestCase):
    def test_curved_trim_and_nonzero_distance(self):
        p = np.zeros((2,13,2))
        p[0,:3] = [[0,0],[.5,0],[1,1]]
        a = dict(p=p, counts=np.array([3,0],dtype=np.uint8))
        def world(x):
            return np.c_[x,np.zeros(len(x))]
        targets = np.array([[.3,.09,.002],[1.,1.,0.]])
        d,x = seam_witness(a,world,targets)
        np.testing.assert_allclose(x,targets[:,:2],atol=1.e-7)
        np.testing.assert_allclose(d,[.002,0.],atol=1.e-10)
        a['counts'][:] = 0
        self.assertTrue(np.isinf(seam_witness(a,world,targets)[0]).all())

    def test_invalid_branch(self):
        a = dict(p=np.zeros((1,13,2)),counts=np.array([2],dtype=np.uint8))
        d,x = seam_witness(a,lambda v: np.full((len(v),3),np.nan),np.zeros((1,3)))
        self.assertTrue(np.isinf(d[0]))
        self.assertTrue(np.isnan(x).all())
