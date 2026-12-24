"""Independent material, orientation and sewing regressions."""
import unittest
from unittest.mock import patch

import numpy as np
from scipy.interpolate import make_interp_spline

import round_chart
from ruled_chart import cylinder, extrusion
from trim_panels import (cap_pair, distinct_stations, lift_rings, periodic_net,
                         surface, TrimSampler)


AXES = [[0.,0.,0.],[0.,0.,1.],[1.,0.,0.]]


def translation(direction):
    t = np.linspace(0,1,13)
    return [make_interp_spline(t,x,k=9) for x in (
        np.outer(t,direction),np.tile(np.eye(3),(len(t),1,1)),
        np.tile(direction,(len(t),1)),np.zeros((len(t),3)))]


def points(chart):
    net, uv = chart
    sheet = surface(*net)
    return np.array([sheet.Value(*p).Coord() for p in uv])


class RoundChart(unittest.TestCase):
    def test_sphere_section(self):
        t = np.array([0.,0.,.25,.25,0.])
        u = np.array([6.,.2,.2,6.,6.])
        p = np.c_[u,np.zeros(len(t)),t]
        chart = round_chart.round_chart('sphere',[AXES,2.],p,translation([0,0,1]),
                                        False,256,lift_rings,())
        np.testing.assert_allclose(points(chart),np.c_[2*np.cos(u),2*np.sin(u),t],atol=2.e-12)
        net, _ = chart
        sheet = surface(*net)
        for a in np.linspace(*sheet.Bounds()[:2],17):
            x,y,z = sheet.Value(a,32.).Coord()
            self.assertAlmostEqual(x*x+y*y,4.)
            self.assertAlmostEqual(z,.125)

    def test_cylinder_and_torus_have_distinct_contact_sides(self):
        t = np.array([0.,0.,.15,.15,0.])
        v = np.array([.16,.61,.61,.16,.16])
        fields = translation([1.,0.,0.])
        for sign in (1,-1):
            p = np.c_[np.full(len(t),sign*np.pi/2),v,t]
            cy = cylinder([AXES,2.],p,fields,256)
            np.testing.assert_allclose(points(cy),np.c_[t,sign*2*np.ones(len(t)),v],atol=1.e-11)
            def torus():
                return points(round_chart.round_chart('torus',[AXES,3.,.5],p,fields,
                                                       True,256,lift_rings,()))
            expected = np.c_[t,sign*(3.+.5*np.cos(v)),.5*np.sin(v)]
            np.testing.assert_allclose(torus(),expected,atol=1.e-10)
            with patch.object(round_chart,'_torus',None):
                np.testing.assert_allclose(torus(),expected,atol=1.e-10)

    def test_stationary_center(self):
        p = np.array([[0,0,0],[.2,0,.1],[0,0,0]])
        with self.assertRaisesRegex(ValueError,'singular'):
            round_chart.round_chart('sphere',[AXES,1.],p,translation([0,0,0]),
                                    False,256,lift_rings,())

    def test_extrusion(self):
        # Plane spanned by x,z. Rotating around x gives normal speed
        # -v, so the contact remains on the x axis.
        fields = translation([0.,0.,0.])
        t = np.linspace(0.,1.,13)
        r = np.tile(np.eye(3),(len(t),1,1))
        r[:,1,1] = r[:,2,2] = np.cos(t)
        r[:,1,2] = np.sin(t)
        r[:,2,1] = -np.sin(t)
        fields[1] = make_interp_spline(t,r,k=9)
        fields[3] = translation([1.,0.,0.])[2]
        data = [[0.,0.,1.],1,[0.,0.,1.,1.],[[0.,0.,0.],[1.,0.,0.]],[]]
        p = np.c_[t,t*0.,t*.2]
        np.testing.assert_allclose(points(extrusion(data,p,fields,256,False)),
                                   np.c_[t,t*0.,t*0.],atol=1.e-10)

    def test_closed_rational_net(self):
        p = np.array([[[x,y,0.],[x,y,1.]] for x,y in [(0,0),(1,0),(1,1),(0,0)]])
        data = [2,1,[0,0,0,.5,1,1,1],[0,0,1,1],p,[[1,1],[2,2],[3,3],[1,1]]]
        uv = np.array([[.95,.3,0],[.04,.3,0],[.02,.5,0],[.95,.3,0]])
        net, moved = periodic_net(data,uv)
        self.assertLess(np.ptp(moved[:,0]),.1)
        np.testing.assert_allclose(points((net,moved[:,:2])),points((data,uv[:,:2])),
                                   atol=1.e-12)


class SharedTrim(unittest.TestCase):
    def test_coincident_samples_preserve_visits(self):
        q = dict.fromkeys(['x','y','z','u1','u2','v1','v2','t1','t2','tx','ty','tz'],'0')
        end = dict(q,x='1')
        self.assertEqual(distinct_stations([q,q,end]),[q,end])
        other = dict(q,t2='.25')
        self.assertEqual(distinct_stations([q,other,end]),[q,other,end])
        self.assertEqual(distinct_stations([q,q]),[q,q])

    def test_clipped_tip_uses_one_material_parameter_for_both_visits(self):
        tip = dict.fromkeys(['x','y','z','u1','u2','v1','v2','t1','t2','tx','ty','tz'],'0')
        tip.update(kind='Crossing', tx='1')
        near = dict(tip,x='5e-10',u1='2e-9',v2='3e-9')
        far = dict(tip,x='.001',u1='.002',v2='.003')
        for seq in ([tip,near,far],[far,near,tip]):
            self.assertEqual(distinct_stations(seq),[seq[0],seq[-1]])
            for jump in [dict(near,v2='-3e-9'),dict(near,t2='.001'),
                         dict(near,tx='-1'),dict(near,x='-5e-10')]:
                arc = [seq[0],jump,seq[-1]]
                self.assertEqual(distinct_stations(arc),arc)

    def test_cap_bisection_in_material_coordinate(self):
        # Same surface on a straight chart and a quadratic shear.
        knots = [0.,0.,0.,1.,1.,1.]
        def sheet(h):
            net = np.array([[[i/2,j+(h if i==2 else 0),0.] for j in range(2)]
                            for i in range(3)])
            return surface(2,1,knots,[0.,0.,1.,1.],net,[])
        a,b = sheet(0),sheet(.2)
        def transform(p):
            return np.c_[p[:,0],p[:,1]-.2*p[:,0]**2]
        def solve(p):
            return np.c_[p[:,0],np.full(len(p),.4),p[:,2]]
        t = np.array([0.,1.])
        x = np.array([[0.,.4],[1.,.4]])
        result = cap_pair((a,t,x),(b,t,transform(x)),[dict(source1='Start(0)',t1='0')],
                          {b:(transform,solve)},TrimSampler())
        self.assertIsNotNone(result)
        self.assertGreater(len(result[0][1]),2)
        np.testing.assert_array_equal(result[0][1],result[1][1])
        np.testing.assert_array_equal(result[0][2][[0,-1]],x)
