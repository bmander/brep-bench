"""Paired inverse-curve regressions on small independent patches."""
from unittest import TestCase
from unittest.mock import patch

import numpy as np
from scipy.interpolate import make_interp_spline

import trim_accel
from moving_projection import Projection
from paired_section import paired_section
from test_trim_accel import register
from trim_panels import surface_derivative
from trim_sampling import TrimSampler


class PairedSections(TestCase):
    def test_curve_between_sparse_stations(self):
        sampler = TrimSampler()
        a = register(sampler,[[[x,y,0.] for y in (0.,1.)] for x in (0.,1.)])
        # B(u,v) = (u²,v,v-u). The two inverse images of the
        # intersection are (u²,u) and (u,u).
        b = register(sampler,[[[u*u if u!=.5 else 0.,v,v-u] for v in (0.,1.)]
                              for u in (0.,.5,1.)])
        for direction in (1,-1):
            u = np.array([.2,.48,.95])[::direction]
            t = np.arange(3.)
            left,right = (a,t,np.c_[u*u,u]),(b,t,np.c_[u,u])
            for axis in (0,4):
                for native in (trim_accel._sections,None):
                    with patch.object(trim_accel,'_sections',native):
                        pair = paired_section(left,right,sampler,surface_derivative,axis)
                    self.assertIsNotNone(pair)
                    (_,p,x),(_,q,y) = pair
                    self.assertGreater(len(p),len(t))
                    np.testing.assert_array_equal(p,q)
                    self.assertTrue(np.all(np.diff(p)>0))
                    for z,w in [(x,left[2]),(y,right[2])]:
                        self.assertTrue(all(np.any(np.all(z==point,axis=1)) for point in w))
                    points = np.linspace(p[0],p[-1],2001)
                    lifts = [sampler.evaluate(s,make_interp_spline(r,v)(points))
                             for s,r,v in pair]
                    self.assertLess(np.linalg.norm(lifts[1]-lifts[0],axis=1).max(),1.e-6)
        self.assertIsNone(paired_section((a,t,left[2][[0,2,1]]),right,
                                         sampler,surface_derivative,0))

    def test_boundary_uses_actual_contact_time(self):
        class Boundary:
            rim = np.array([[.2,1.,.04],[.8,1.,.64]])
            uv = rim[:,:2]
            def evaluate(self,q):
                u,_,t = q.T
                return q,t-u*u,np.c_[-2*u,0*t,0*t+1]
            def transform(self,q):
                return q[:,:2]
        q = Projection.boundary_probes(Boundary())
        self.assertGreater(len(q),1)
        np.testing.assert_array_equal(q[:,1],1.)
        np.testing.assert_allclose(q[:,2],q[:,0]**2,atol=1.e-12)
