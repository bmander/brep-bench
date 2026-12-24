from pathlib import Path
from tempfile import TemporaryDirectory
import trim_panels as tp
import unittest
from unittest.mock import patch

import numpy as np
from OCP.Geom import Geom_CylindricalSurface
from OCP.gp import gp_Ax3
from scipy.interpolate import NdBSpline

import contact_sections as cs
from panel_atlas import annuli
from trim_panels import panel


class ContactSections(unittest.TestCase):
    def test_polar_limits(self):
        phi = np.r_[0,1.e-23,-.5,np.pi/2,np.pi,3*np.pi/2][:,None]
        beta = np.array([0.,1.e-24,.8,np.pi/2,1.7])
        actual = cs.section(phi,beta)
        with patch.object(cs,'_native',None):
            np.testing.assert_allclose(actual,cs.section(phi,beta),atol=1.e-15)
        c,s,f,h,k = actual
        np.testing.assert_allclose(c*c+s*s,1.,atol=1.e-15)
        np.testing.assert_allclose(c*h+f*k,0.,atol=1.e-15)
        np.testing.assert_allclose(c*k-f*h,np.cos(phi)*(1+f*f),atol=1.e-15)

    def test_translation_through_axial_contact(self):
        # Offset (t,0,(t-1/2)^2/2) gives D=t-1/2 in the upper quadrant.
        def offset(t):
            return np.stack([t,0*t,(t-.5)**2/2],axis=-1)
        fields = [offset,lambda t: np.broadcast_to(np.eye(3),(*t.shape,3,3)),
                  lambda t: np.stack([np.ones_like(t),0*t,t-.5],axis=-1),
                  lambda t: np.zeros((*t.shape,3))]
        data = ([[0,0,0],[0,0,1],[1,0,0]],3.,.5)
        a = np.linspace(0,2*np.pi,61)
        v = 1.35+.12*np.sin(a)
        t = .5-np.cos(a)/np.tan(v)
        params = np.vstack([np.c_[a,v,t],np.c_[a[::-1],0*a+np.pi/2,0*a+.5]])
        net,uv = cs.polar_chart(data,params,fields)
        du,dv,ku,kv,poles,_ = net
        fitted = NdBSpline((ku,kv),poles,(du,dv))
        u,v,t = params.T
        radius = 3.+.5*np.cos(v)
        expected = offset(t)+np.c_[radius*np.cos(u),radius*np.sin(u),.5*np.sin(v)]
        self.assertLess(np.max(np.linalg.norm(fitted(uv)-expected,axis=1)),1.e-6)
        self.assertTrue(np.all(uv[len(a):,1]<1.e-10))
        fields[2] = fields[3]
        with self.assertRaisesRegex(ValueError,'undefined azimuth'):
            cs.polar_chart(data,params,fields)

    def test_polar_probe_refines_radial_direction(self):
        def evaluate(u,v):
            u,v = np.broadcast_arrays(u,v)
            return np.stack([np.cos(u),np.sin(u),np.cos(15*v)],axis=-1)
        axes = [np.linspace(0,2*np.pi,9),np.array([0.,1.])]
        full = [np.linspace(0,2*np.pi,129),np.linspace(0,1,25)]
        uv = np.array([[0.,.5],[2*np.pi,.5],[.12,.42]])
        net = cs.polar_net(evaluate,uv,axes,full)
        np.testing.assert_array_equal(np.unique(net[2]),axes[0])
        self.assertGreater(len(np.unique(net[3])),2)
        spline = NdBSpline(net[2:4],net[4],net[:2])
        q = np.random.default_rng(1).random((300,2))*[2*np.pi,1]
        np.testing.assert_allclose(spline(q),evaluate(*q.T),atol=1.e-7,rtol=0.)
        with self.assertRaisesRegex(ValueError,'nonperiodic'):
            cs.polar_net(lambda u,v:evaluate(u/2,v),uv,axes,full)

    def test_opposite_time_roots(self):
        class Body:
            def sample(self,t):
                twist = np.zeros((len(t),6))
                rate = np.zeros_like(twist)
                twist[:,0] = (t-.3)*(t-.7)
                rate[:,0] = 2*t-1
                return twist,rate
        normal = np.array([[1.,0.,0.],[-1.,0.,0.]])
        moment = np.zeros_like(normal)
        for sign,expected in ((1,[.7,.3]),(-1,[.3,.7])):
            roots = cs.signed_times(Body(),normal,moment,[.3,.7],sign)
            np.testing.assert_allclose(roots,expected,atol=1.e-12)
        self.assertIsNone(cs.signed_times(Body(),normal,moment,[.5,.5],1))

    def test_relocated_seam_and_sheet_identity(self):
        s = Geom_CylindricalSurface(gp_Ax3(),3.)
        other = Geom_CylindricalSurface(gp_Ax3(),3.)
        curves = {}
        prepared = []
        for i,angles in enumerate(([0.,np.pi,2*np.pi],[np.pi,-np.pi])):
            wire = []
            for a,b in zip(angles,angles[1:]):
                arc = len(curves)
                wire.append(dict(arc=arc,side=0,source='Face(2)',reversed='false'))
                curves[arc,0] = other if i else s,np.arange(2.),np.array([[a,i],[b,i]])
            prepared.append((wire,0.))
        cuts = {}
        self.assertEqual(annuli(prepared,curves,cuts,3,panel)[1],3)
        curves[2,0] = s,*curves[2,0][1:]
        def avoid_first(w,c):
            if w[0]['arc']==0:
                raise ValueError('blocked cut')
            return panel(w,c)
        result,n = annuli(prepared,curves,cuts,3,avoid_first)
        self.assertEqual((len(result),n),(1,4))
        self.assertEqual(cuts[3][0]['arc'],1)
        np.testing.assert_allclose(curves[0,0][2][:,0],[2*np.pi,3*np.pi])

        # Each vertex is shared by identity. Reversing the whole ring
        # must change shell orientation without changing its UV closure.
        with TemporaryDirectory() as root:
            path = Path(root)
            (path/'vertices.csv').write_text(
                'vertex,x,y,z,arc,last\n'
                '0,3,0,0,0,false\n1,-3,0,0,0,true\n'
                '1,-3,0,0,1,false\n0,3,0,0,1,true\n'
                '2,-3,0,1,2,false\n2,-3,0,1,2,true\n')
            ring = result[0][0]
            backwards = [dict(r,reversed='true' if r['reversed']=='false' else 'false')
                         for r in reversed(ring)]
            orientations = []
            for wire in (ring,backwards):
                _,faces,_ = tp.join(path,[wire],curves,tp.BRep_Builder(),{},cuts,{})
                self.assertTrue(tp.BRepCheck_Analyzer(faces[0]).IsValid())
                orientations.append(faces[0].Orientation())
            self.assertNotEqual(*orientations)
