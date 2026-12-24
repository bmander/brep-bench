"""Round-trip knot insertion and rational comparison checks."""
import unittest

import numpy as np
from scipy.interpolate import BSpline, NdBSpline
from scipy.sparse import eye

import grid_elimination as grid
import projective_grid as rat
from seam_reduction import rational_radius
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_eliminate'), 'build the release trim kernel')
class GridReduction(unittest.TestCase):
    def test_reinsert_to_original_grid(self):
        rng=np.random.default_rng(13)
        for k in (1,2,5,8,10,12):
            t=np.repeat([0.,1.],k+1)
            original=BSpline(t,rng.normal(size=(k+1,4,3)),k)
            refined=original
            for knot in (.021,.37,.59,.61,.82):
                refined=refined.insert_knot(knot,k)
            t,p=refined.t,refined.c
            removed=0
            for _ in range(10):
                before=BSpline(t,p,k)
                reduced,q=grid.sweep(t,k,p,np.full(p.shape[:2],1.e-8))
                if len(t)==len(reduced):break
                removed+=len(t)-len(reduced)
                after=BSpline(reduced,q,k)
                xx=np.linspace(0.,1.,401)
                np.testing.assert_allclose(before(xx),after(xx),atol=1.e-8,rtol=0.)
                t,p=reduced,q
            self.assertGreater(removed,0)

    def test_single_transverse_obstruction(self):
        p=np.zeros((3,4,3))
        p[1,2,2]=1.
        t=np.array([0.,0.,.5,1.,1.])
        knots,q=grid.sweep(t,1,p,np.full((3,4),.49))
        np.testing.assert_array_equal(knots,t)
        np.testing.assert_array_equal(p,q)
        knots,q=grid.sweep(t,1,p,np.full((3,4),.51))
        self.assertEqual(len(q),2)
        np.testing.assert_allclose(q[:,2,2],.5)

    def test_invalid_inputs(self):
        p=np.zeros((3,2,3))
        t=np.array([0.,0.,.5,1.,1.])
        b=np.ones((3,2))
        for v,w in [(t,-b),(t,b*np.nan),(t[::-1],b),(t[1:],b)]:
            with self.assertRaises(ValueError):
                grid.sweep(v,1,p,w)

    def test_trimming_and_crop(self):
        x=np.linspace(0.,1.,11)
        z=dict(k=1,l=1,u=np.r_[0.,x,1.],v=np.array([0.,0.,1.,1.]),
               p=np.zeros((11,2,3)))
        z['p'][:,:,0]=x[:,None]
        p=np.array([[.21,.1],[.64,.1],[.64,.7],[.21,.7]])
        q=np.roll(p,-1,axis=0)
        boxes=np.stack([np.minimum(p,q),np.maximum(p,q),p,q],axis=1)
        fit,bound,rim=next(grid.candidate(z,boxes,1.e-5,1.e-8))
        self.assertEqual(fit['u'][0],x[2])
        self.assertEqual(fit['u'][-1],x[7])
        self.assertLessEqual(bound,1.e-5)
        self.assertLessEqual(rim,1.e-8)


@unittest.skipUnless(hasattr(KERNEL, 'trim_projected_cells'), 'build the release trim kernel')
class Projective(unittest.TestCase):
    def setUp(self):
        # Homogeneous X=v with W=1+v. The Cartesian function is rational.
        v=np.linspace(0.,1.,19)
        w=np.tile(1.+v,(2,1))
        p=np.zeros((2,19,3))
        p[:,:,0]=v/w
        p[1,:,1]=1.
        self.z=dict(k=1,l=18,p=p,w=w,u=np.array([0.,0.,1.,1.]),v=np.repeat([0.,1.],19))

    def test_degree_eighteen(self):
        q,e=rat.candidate(self.z,None,2,1.e-8)
        self.assertEqual(q['p'].shape,(2,3,3))
        self.assertLess(e,1.e-8)
        uv=np.random.default_rng(739).random((150,2))
        def value(z):
            h=NdBSpline((z['u'],z['v']),rat.homogeneous(z),(z['k'],z['l']))(uv)
            return h[:,:3]/h[:,3:]
        self.assertLessEqual(np.linalg.norm(value(q)-value(self.z),axis=1).max(),e+1.e-12)

    def test_rational_denominator(self):
        q=dict(self.z,w=self.z['w'].copy())
        q['w'][:,7]=100.
        self.assertGreater(rat.cells(self.z,q,None).max(),.01)
        q['w'][0,0]=0.
        with self.assertRaises(ValueError):
            rat.cells(self.z,q,None)

    def test_collapsed_control_hull(self):
        a=eye(2,format='csr')
        p=np.zeros((2,2,3))
        p[1,1,2]=.0005
        w=np.array([[2.,3.],[4.,.25]])
        self.assertAlmostEqual(rational_radius(a,a,p,w),.0005)
        w[0,0]=-1.
        self.assertTrue(np.isinf(rational_radius(a,a,p,w)))
