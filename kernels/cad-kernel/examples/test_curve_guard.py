"""Trim restriction, seam wrapping and independent geometric checks."""
import unittest

import numpy as np

from curve_guard import check, jobs
from tangent_transport import compare
from trim_sampling import KERNEL


def loop(*curves):
    n=len(curves)
    p=np.zeros((n,13,2))
    b=np.zeros((n,4,2))
    counts=np.zeros(n,dtype=np.uint8)
    for j,c in enumerate(curves):
        c=np.array(c)
        p[j,:len(c)]=c
        counts[j]=len(c)
        b[j]=[c.min(0),c.max(0),c[0],c[-1]]
    return dict(b=b,p=p,counts=counts)


@unittest.skipUnless(hasattr(KERNEL,'trim_curve_guard'),'build the release trim kernel')
class CurveGuard(unittest.TestCase):
    def setUp(self):
        # Tensor bump u(1-u)v(1-v) vanishes along the four trim lines.
        t=np.repeat([0.,1.],3)
        p=np.zeros((3,3,3))
        p[:,:,0]=np.linspace(0.,1.,3)[:,None]
        p[:,:,1]=np.linspace(0.,1.,3)
        self.z=dict(k=2,l=2,p=p,u=t,v=t)
        self.fit=dict(self.z,p=p.copy())
        self.fit['p'][1,1,2]=.0002
        self.arcs=loop([(0,0),(1,0)],[(1,0),(1,1)],[(1,1),(0,1)],[(0,1),(0,0)])

    def test_bump_allowed_only_interior(self):
        a,q=self.z,self.fit
        old,_,limit=compare(a,q,self.arcs['b'],.0001,1.e-8,transport=False)
        self.assertTrue(np.any(old>limit))
        err,rim,bad=check(a,q,self.arcs,.0001,1.e-8)
        self.assertFalse(bad.any())
        self.assertGreaterEqual(err.max(),.00005)
        self.assertEqual(rim.max(),0.)
        self.assertTrue(check(a,q,self.arcs,.00004,1.e-8)[2].any())

    def test_bowed_edge(self):
        arcs=loop([(0,0),(.5,.8),(1,0)],[(1,0),(1,1)],[(1,1),(0,1)],[(0,1),(0,0)])
        _,rim,bad=check(self.z,self.fit,arcs,.0001,1.e-8)
        self.assertTrue(bad.any())
        self.assertGreaterEqual(rim.max(),.000048)

    def test_periodic_copies(self):
        x=np.array([0.,.5,1.])
        arcs=loop([(.9,.25),(1.1,.25)])
        i,j,p,c=jobs(arcs,x,x,True)
        self.assertEqual(set(i),{0,1})
        self.assertTrue((j==0).all())
        self.assertTrue((c==2).all())
        self.assertAlmostEqual(p[i==0,0,0].item(),-.2)
        self.assertAlmostEqual(p[i==1,0,0].item(),.8)

    def test_no_false_diagonal_on_extrapolation_box(self):
        a=loop([(0.,0.),(1.,1.)])
        a['counts'][0]=0
        i,j,p,c=jobs(a,np.array([0.,1.]),np.array([0.,1.]),False)
        self.assertEqual(c[0],0)
        np.testing.assert_allclose(p[0,:2],[[0.,0.],[1.,1.]])
        self.arcs['p'][0,0]=.2
        with self.assertRaises(ValueError):
            check(self.z,self.fit,self.arcs,.0001,1.e-8)

    def test_random_polynomial_restrictions(self):
        from curve_guard import trace_bounds
        from math import comb
        rng=np.random.default_rng(42)
        def basis(t,k):
            return np.array([comb(k,j)*(1-t)**(k-j)*t**j for j in range(k+1)]).T
        for k,l,d in [(2,3,3),(7,5,4),(10,10,7),(12,2,12)]:
            p=rng.normal(size=(k+1,l+1,3))
            arc=rng.uniform(.12,.81,size=(d+1,2))
            grid=np.array([0.,1.])
            e=trace_bounds(grid,grid,p,np.zeros_like(p),k,l,loop(arc),100.,False)
            u,v=(basis(np.linspace(0.,1.,301),d)@arc).T
            residual=np.einsum('ia,ib,abd->id',basis(u,k),basis(v,l),p)
            self.assertLessEqual(np.linalg.norm(residual,axis=1).max(),e.item()+1.e-12)

    def test_reject_bad_layout_and_mismatched_winding(self):
        from curve_guard import trace_bounds
        x=np.array([0.,1.])
        p=np.zeros((2,2))
        with self.assertRaises(ValueError):
            trace_bounds(x,x,p,p,1,1,self.arcs,1.,False)
        self.arcs['p'][0,0]=[.5,0.]
        with self.assertRaises(ValueError):
            jobs(self.arcs,x,x,False)
