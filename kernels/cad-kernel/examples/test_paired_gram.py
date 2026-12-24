"""Compare factored sample equations with a full tensor design."""
import unittest

import numpy as np
from scipy.interpolate import BSpline

from grouped_fit import nodes
from paired_gram import normal_matrix, refit
from test_curve_guard import loop
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL, 'trim_gram_pairs'), 'build the release trim kernel')
class PairedGram(unittest.TestCase):
    def test_nonseparable_mask(self):
        def axis(t,k,n):
            x = nodes(np.unique(t),n)
            return BSpline.design_matrix(x,t,k),n,k+1
        a = axis([0.,0.,0.,.2,.2,.4,1.,1.,1.],2,4)
        b = axis([0.,0.,.7,1.,1.],1,3)
        w = np.array([[1.,.25],[0.,1.],[1.,0.]])
        full = np.kron(a[0].toarray(),b[0].toarray())
        sample = np.repeat(np.repeat(w,a[1],axis=0),b[1],axis=1).ravel()
        expected = full.T @ (sample[:,None]*full)
        np.testing.assert_allclose(normal_matrix(a,b,w).toarray(),expected,
                                   rtol=1.e-13,atol=1.e-14)
        with self.assertRaises(ValueError):
            normal_matrix(a,b,-w)

    def test_reject_inadequate_resolution(self):
        b = loop([[0,0],[1,0]],[[1,0],[1,1]],[[1,1],[0,1]],[[0,1],[0,0]])['b']
        t = np.array([0.,0.,.5,1.,1.])
        q = t[[0,1,3,4]]
        x,y = np.meshgrid([0.,.5,1.],[0.,.5,1.],indexing='ij')
        z = dict(u=t,v=t,k=1,l=1,p=np.stack([x,y,x*y],axis=2))
        result = refit(z,q,q,b)
        self.assertIsNotNone(result)
        np.testing.assert_allclose(result['p'],z['p'][::2,::2])
        z['p'][1,1,2] += .1
        self.assertIsNone(refit(z,q,q,b))
        with self.assertRaises(ValueError):
            refit(z,q,q,b,damping=0.)

    def test_extrapolation_stays_in_its_own_strip(self):
        from paired_gram import compare_local
        from tangent_transport import compare
        t = np.repeat([0.,1.],4)
        z = dict(u=t,v=t,k=3,l=3,p=np.zeros((4,4,3)))
        q = dict(z,p=z['p'].copy())
        q['p'][-1,-1,0] = .0001
        for end,expected in [(.2,True), (1.,False)]:
            path = [[0,0],[1,0],[1,1],[end,1],[end,1.4],[0,1.4],[0,0]]
            b = loop(*[[x,y] for x,y in zip(path,path[1:]) if x!=y])['b']
            raw,_,lim = compare(z,q,b,.0002,.0002,transport=False)
            self.assertTrue(np.any(raw>lim))
            err,lim = compare_local(z,q,b,.0002,.0002)
            self.assertEqual(np.all(err<=lim),expected)

    def test_restore_half_cells_and_cap_multiplicity(self):
        from paired_gram import _restore
        t = np.repeat([0.,.2,.5,.8,1.],[4,3,2,1,4])
        small = np.repeat([0.,1.],4)
        first = _restore(small,t,np.array([2,3]))
        np.testing.assert_array_equal(first,np.repeat([0.,.2,.5,1.],[4,2,2,4]))
        np.testing.assert_array_equal(_restore(first,t,np.array([1,4])),t)

    def test_independent_proposals_and_coupled_fit(self):
        from paired_gram import adaptive_refit
        b = loop([[0,0],[1,0]],[[1,0],[1,1]],[[1,1],[0,1]],[[0,1],[0,0]])['b']
        t = np.r_[0.,0.,np.linspace(0.,1.,9),1.,1.]
        g = (t[1:-2]+t[2:-1])/2
        x,y = np.meshgrid(g,g,indexing='ij')
        z = dict(u=t,v=t,k=2,l=2,p=np.stack([x,y,x*y],axis=2))
        result = adaptive_refit(z,b)
        self.assertIsNotNone(result)
        self.assertEqual(result['p'].shape,(3,3,3))
        for opts in (dict(scale=0.),dict(retries=-1),dict(max_poles=0)):
            with self.assertRaises(ValueError):
                adaptive_refit(z,b,**opts)
        with self.assertRaises(ValueError):
            adaptive_refit(dict(z,w=np.ones_like(x)),b)
