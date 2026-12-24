from unittest import TestCase
from unittest.mock import patch

import numpy as np

import contact_folds as cf
import fold_network as fn


def parabola(q):
    # g = v - (t-1/2)^2 - 1/2, the fold is the u axis at v=t=1/2.
    u,v,t = q.T
    x = t-.5
    z = 0*x
    return np.c_[v-x*x-.5,-2*x],np.stack([np.c_[z,z+1,-2*x],np.c_[z,z,z-2]],axis=1)


class FoldTest(TestCase):
    def test_fold_probes_require_contact_between_knots(self):
        from contact_chart import chart_nodes
        x = np.array([0.,.4,1.])
        uv = np.array([[.4,.6],[1.,1.]])
        def plane(u,v):
            return np.c_[u,v,u+v]
        def tensor(a,b,k):
            # A linear polynomial has Greville control values.
            ku,kv = [chart_nodes(t,k)[1] for t in (a,b)]
            u,v = [np.convolve(t[1:-1],np.ones(k)/k,'valid') for t in (ku,kv)]
            world = plane(np.repeat(u,len(v)),np.tile(v,len(u)))
            return k,k,ku,kv,world.reshape(len(u),len(v),3),[]
        target = plane(*uv.T)
        result = cf.adaptive_fold(tensor,plane,x,uv,target)
        np.testing.assert_array_equal(np.unique(result[2]),x)
        self.assertEqual(result[4].shape,(15,57,3))
        def missed(u,v):
            points = plane(u,v)
            points[:,2] += .1*np.sin(np.pi*v)
            return points
        self.assertIsNone(cf.adaptive_fold(tensor,missed,x,uv,target))
        self.assertIsNone(cf.adaptive_fold(tensor,lambda u,v:None,x,uv,target))

    def test_positive_and_negative_regions(self):
        params = np.array([[.1,.54,.3],[.1,.54,.7],[.9,.54,.7],[.9,.54,.3],[.1,.54,.3]])
        points = {i:fn.boundary_root(parabola,params[i],params[i+1],locked=0) for i in [0,2]}
        branches,cells = fn.decompose(parabola,params,points,.01)
        self.assertEqual(len(branches),1)
        loops = fn.circuits(params,branches,cells)
        for _,loop in loops:
            np.testing.assert_array_equal(loop[0],loop[-1])
        with self.assertRaises(ValueError):
            fn.circuits(params,branches,cells[:1])
        self.assertEqual(cells,[(-1,[(0,2,0)]),(1,[(2,0,2)])])
        for h in (0.,-.003,.003):
            q = fn.transverse_chart(parabola,branches[0],5.25,h)
            np.testing.assert_allclose(q,[.1525,.5+h*h/4,.5-h/2],atol=1.e-14)
        with self.assertRaises(ValueError):
            fn.transverse_chart(parabola,branches[0],5.25,1.)

    def test_fold_correction(self):
        jets = np.array([[.2,-.5,1.],[1.,0.,2.]])
        axis = np.cross(*jets)
        for kernel in (fn._correct,None):
            with patch.object(fn,'_correct',kernel):
                answer = fn.correction(jets,axis,[1.,2.])
                np.testing.assert_allclose(np.vstack([jets,axis])@answer,[1.,2.,0.],atol=1.e-14)
                self.assertIsNone(fn.correction(jets,jets[0],[1.,2.]))

    def test_mixed_time_roots(self):
        def evaluate(q):
            f,j = parabola(q)
            return None,f[:,0],j[:,0]
        u = np.array([.3,.4,.6])
        t = np.array([.4,.5,.6])
        v = .5+(t-.5)**2
        a = np.ones_like(t)
        for kernel in (cf._steps,None):
            with patch.object(cf,'_steps',kernel):
                q = cf.solve_section(evaluate,u,v-(t-.5),a,.5,1.,t+.01,(.3,.7))
                np.testing.assert_allclose(q,np.c_[u,v,t],atol=3.e-11)

    def test_conflicting_projection(self):
        q = np.array([[0.,0.,0.],[1.,.1,.5],[1.,.2,.6],[0.,0.,0.]])
        g = np.array([[0.,0.,1.],[0.,1.,-.2],[0.,-1.,-.3],[0.,0.,1.]])
        self.assertIsNone(cf.direction(q,g))

    def test_envelope_contains_vertical_segments(self):
        u = np.array([0.,.5,.5,.8,1.,.8,0.])
        v = np.array([0.,1.,-3.,1.,3.,-5.,0.])
        band = cf.envelope(np.linspace(0,1,32),u,v,.01)
        for a in np.linspace(0,1,30):
            lower,upper = band((1-a)*u[:-1]+a*u[1:]).T
            y = (1-a)*v[:-1]+a*v[1:]
            self.assertTrue(np.all((lower<y)&(y<upper)))
