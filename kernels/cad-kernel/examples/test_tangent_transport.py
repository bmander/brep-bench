"""Bounds for slides, shape changes and cells adjacent to trimming curves."""
import unittest

import numpy as np

from tangent_transport import compare, domain
from trim_sampling import KERNEL


def rectangle(u,v,x,y):
    q=np.array([[u,v],[x,v],[x,y],[u,y]])
    p=np.roll(q,-1,axis=0)
    return np.stack([np.minimum(q,p),np.maximum(q,p),q,p],axis=1)


@unittest.skipUnless(hasattr(KERNEL,'trim_transport_window'),'build the release trim kernel')
class Transport(unittest.TestCase):
    def setUp(self):
        # x(u)=u+0.2u(1-u) stays inside the same half in neither
        # direction at the middle. Instead use two separate quadratic
        # pieces with a shared, stationary middle point.
        u=np.repeat([0.,.5,1.],[3,2,3])
        v=np.repeat([0.,1.],2)
        p=np.zeros((5,2,3))
        p[:,:,0]=np.linspace(0.,1.,5)[:,None]
        p[:,1,1]=1.
        self.src=dict(u=u,v=v,k=2,l=1,p=p)
        self.dst=dict(self.src,p=p.copy())
        self.dst['p'][1::2,:,0]+=.025

    def test_crossing_half_cell(self):
        moved,fixed,lim=compare(self.src,self.dst,None,.01,.001)
        self.assertTrue((moved<=lim).all())
        self.assertTrue((moved<=fixed).all())

    def test_interior_slide_and_normal(self):
        # Cubic perturbation vanishes at 0, 1/2 and 1, so the
        # correspondence stays in each half independently.
        z=dict(self.src,k=3,u=np.repeat([0.,1.],4),p=self.src['p'][:4].copy())
        z['p'][:,:,0]=np.linspace(0.,1.,4)[:,None]
        q=dict(z,p=z['p'].copy())
        q['p'][1,:,0]+=.03
        q['p'][2,:,0]-=.03
        for a,b in [(z,q),(q,z)]:
            moved,fixed,lim=compare(a,b,None,.004,.001)
            self.assertTrue((fixed>lim).any())
            self.assertTrue((moved<=lim).all())
        moved,fixed,_=compare(z,q,rectangle(0.,0.,1.,1.),.004,.001)
        np.testing.assert_array_equal(moved,fixed)
        q['p'][:,:,2]+=.01
        moved,_,lim=compare(z,q,None,.004,.001)
        self.assertTrue((moved>lim).all())

    def test_periodic_cover(self):
        x,y,active,rim=domain(self.src,rectangle(.91,.1,1.1,.9),True)
        self.assertTrue(rim[[0,-1]].all())
        self.assertFalse(active[1:-1].any())
        with self.assertRaises(ValueError):
            compare(self.src,self.dst,None,.01,.001,periodic=True)

    def test_invalid(self):
        for q in [dict(self.src,p=self.src['p']*np.nan),dict(self.src,k=4),
                  dict(self.src,u=self.src['u']+.01)]:
            with self.assertRaises(ValueError):
                compare(self.src,q,None,.01,.001)

    def test_internal_jump(self):
        t=np.repeat([0.,.4,1.],3)
        z=dict(self.src,u=t,p=np.zeros((6,2,3)))
        with self.assertRaises(ValueError):
            compare(z,z,None,.01,.001)

    def test_nonuniform_knot_and_reference(self):
        t=np.array([0.,0.,.1,1.,1.])
        p=np.zeros((3,2,3))
        p[:,:,0]=np.array([0.,.1,1.])[:,None]
        p[:,1,1]=1.
        src=dict(self.src,u=t,k=1,p=p)
        q=dict(src,p=p.copy())
        q['p'][1,:,0]+=.003
        best,fixed,lim=compare(src,q,None,.0005,.0001)
        self.assertTrue((fixed>lim).any())
        self.assertTrue((best<=lim).all())
        no_shift=compare(src,q,None,.0005,.0001,transport=False)[0]
        np.testing.assert_array_equal(fixed,no_shift)
        # A trim at the neighbor boundary must prevent borrowing.
        best,_,lim=compare(src,q,rectangle(.1,.1,.9,.8),.0005,.0001)
        self.assertTrue((best>lim).any())
