"""Small independent fixtures for chart decisions and shared trim retries."""
import unittest
from unittest.mock import patch

import numpy as np
from OCP.Geom import Geom_CylindricalSurface
from OCP.gp import gp_Ax3

import panel_atlas as atlas
from trim_panels import panel, periodic_net


class Atlas(unittest.TestCase):
    def test_frame(self):
        for scale in [1.e-160,1.,1.e160]:
            n = np.array([-1.,.5,-.125,3.])
            for mask in range(16):
                fixed = [bool(mask & 1<<i) for i in range(4)]
                frame = atlas.basis(n*scale,fixed)
                with patch.object(atlas,'_native',None):
                    oracle = atlas.basis(n*scale,fixed)
                self.assertEqual(frame.shape,(4,max(0,3-sum(fixed))))
                np.testing.assert_allclose(frame@frame.T,oracle@oracle.T,atol=1.e-14)
                np.testing.assert_allclose(n@frame,0.,atol=1.e-14)
                np.testing.assert_array_equal(frame[fixed],0.)

    def test_control_hulls(self):
        rings = [[dict(arc=i,side=0)] for i in (0,1)]
        t = np.arange(4.)
        a = np.c_[t,np.zeros(4)]
        def disjoint(y):
            return atlas.separated(rings,{(0,0):(None,t,a),(1,0):(None,t,np.c_[t,y])})
        self.assertTrue(disjoint([1.,1.,1.,1.]))
        self.assertFalse(disjoint([1.,1.,1.,0.]))
        # All stations on one side, but the cubic passes through the line.
        self.assertFalse(disjoint([1.,.01,.01,1.]))

    def test_roundoff_at_clamped_seam(self):
        p = np.array([[[x,y,0.],[x,y,1.]] for x,y in [(0,0),(1,0),(1,1),(0,0)]])
        w = np.ones((4,2))
        data = [2,1,[0,0,0,.5,1,1,1],[0,0,1,1],p,w]
        uv = np.array([[.95,.3,0],[.04,.3,0],[.02,.5,0],[.95,.3,0]])
        w[-1,0] += 2*np.finfo(float).eps
        self.assertLess(np.ptp(periodic_net(data,uv)[1][:,0]),.1)
        w[-1,0] += 1.e-10
        self.assertIs(periodic_net(data,uv)[0],data)

    def test_annular_seam(self):
        sheet = Geom_CylindricalSurface(gp_Ax3(),3.)
        def attempt(reverse):
            prepared,curves,cuts = [],{},{}
            for j in (0,1):
                wire = []
                for i in range(2-j):
                    k = 2*j+i
                    wire.append(dict(arc=k,side=0,source='End(2)',reversed='false'))
                    angle = .23*j+(1+j)*np.pi*np.array([i,i+1])*(-1 if j and reverse else 1)
                    curves[k,0] = sheet,np.arange(2.),np.c_[angle,np.full(2,j)]
                prepared.append((wire,0.))
            out,n = atlas.annuli(prepared,curves,cuts,4,panel)
            if not reverse:
                self.assertEqual((len(out),n,cuts),(2,4,{}))
                return
            self.assertEqual((len(out),n,list(cuts)),(1,5,[4]))
            uses = [r['reversed'] for r in out[0][0] if int(r['arc'])==4]
            self.assertEqual(uses,['false','true'])
            xyz = panel(out[0][0],curves)
            np.testing.assert_allclose(xyz[4,0],xyz[4,1],atol=1.e-12)
        attempt(False)
        attempt(True)

    def test_orientations(self):
        u = np.tile([2.,0.,0.],(3,1))
        v = np.tile([1.,3.,0.],(3,1))
        w = u-2*v
        g = np.array([[4.,1.,t] for t in (1,2,4)])
        for kernel in (atlas.KERNEL,None):
            with patch.object(atlas,'KERNEL',kernel):
                np.testing.assert_allclose(atlas.orientations(u,v,w,g),[-1,0,.5])
                with self.assertRaisesRegex(ValueError,'singular'):
                    atlas.orientations(u,u,w,g)
