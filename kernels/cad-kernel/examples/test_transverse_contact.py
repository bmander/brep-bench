from types import SimpleNamespace
from unittest import TestCase
from unittest.mock import patch

import numpy as np

import primitive_contact as pc
import transverse_contact as tc
from branch_surgery import Surgery
from fold_network import crossing


class PrimitiveContact(TestCase):
    def setUp(self):
        self.o = np.array([1.,2.,3.])
        self.frame = (self.o,[0.,0.,1.],[1.,0.,0.])
        self.fields = [lambda t:np.array([0.,0.,t]),lambda t:np.eye(3),
                       lambda t:np.array([2.,4.,8.]),lambda t:np.array([1.,2.,3.])]

    def test_frame_and_velocity(self):
        for kernel in (pc._native,None):
            with patch.object(pc,'_native',kernel):
                for label in ('plane','cylinder'):
                    src = (label,self.frame) if label=='plane' else (label,self.frame,.75)
                    point = pc.primitive(src,self.fields)
                    u,v,t = 1.1,-.7,.33
                    p,g = point([u,v,t])
                    if label=='plane':
                        n = np.array([0.,0.,1.])
                        expected = self.o+[u,v,0]
                    else:
                        n = np.array([np.cos(u),np.sin(u),0.])
                        expected = self.o+.75*n+[0,0,v]
                    np.testing.assert_allclose(p,expected)
                    self.assertAlmostEqual(g,n@(self.fields[2](t)+np.cross(self.fields[3](t),p)))

    def test_two_different_times(self):
        def ev(q):
            return np.array([[1.,2.,3.]]),None,None
        stations = np.zeros((2,3))
        with patch('fold_network.contact',return_value=ev):
            _,_,eq = crossing(None,None,self.fields,('plane',self.frame),stations)
        np.testing.assert_allclose(eq(np.array([0.,0.,.2]),np.array([0.,0.,.7])),
                                   [0.,0.,-.5,8.])

    def test_negative_radius_rejected(self):
        with self.assertRaises(ValueError):
            pc.primitive(('cylinder',self.frame,-1),self.fields)


class TransverseContact(TestCase):
    @staticmethod
    def linear_contact(q):
        u,v,t = q.T
        return q,u+.5*v-2*t+.05,np.c_[0*u+1,0*u+.5,0*u-2]

    def test_shear_reduces_variation_and_recovers_contact(self):
        q = np.array([[.1,.1,.1],[.9,.1,.5],[.9,.9,.7],[.1,.9,.3]])
        g = self.linear_contact(q)[2]
        for gradient in (g,-3*g):
            a,b = tc.shear_slopes(q,gradient)
            def bound(a,b):
                u,v,t = q.T
                return (2*np.ptp(t-a*u-b*v)+np.ptp(v)*abs(.5-2*b))/(1-2*a)
            self.assertLess(bound(a,b),bound(.05,0.))
            chart = tc.Longitudinal(q,self.linear_contact,None,a,b)
            np.testing.assert_allclose(chart.transform(chart.rim),chart.uv)
            np.testing.assert_allclose(chart.lift(chart.uv,q[:,0]),chart.rim)
            actual,ok = chart.roots(chart.uv,q[:,0]-.00001)
            self.assertTrue(ok.all())
            np.testing.assert_allclose(actual,chart.rim,atol=1.e-11)

    def test_shear_rejects_singular_or_inconsistent_samples(self):
        q = np.array([[.1,.1,.1],[.9,.9,.7]])
        g = self.linear_contact(q)[2]
        self.assertIsNone(tc.shear_slopes(q,np.zeros_like(g)))
        self.assertIsNone(tc.shear_slopes(q,g*[[-1],[1]]))
        self.assertIsNone(tc.shear_slopes(q*[1,0,1],g))

    def test_shear_retries_reference_chart_only_on_failure(self):
        q = np.array([[.1,.1,.1],[.9,.1,.5],[.9,.9,.7],[.1,.9,.3]])
        ops = SimpleNamespace(wire_parameters=lambda *_:(None,q))
        data = (3,2,[0.]*4+[1.]*4)
        marker = object()
        for fail in (False,True):
            attempts = [ValueError('inverse trim'),marker] if fail else [marker]
            with (patch.object(tc,'contact',return_value=self.linear_contact),
                  patch.object(tc,'anchors',return_value={}),
                  patch.object(tc,'shear_slopes',return_value=(.03,-.02)),
                  patch.object(tc,'exchange',side_effect=attempts) as call):
                self.assertIs(tc.construct([],{},data,None,None,ops,None),marker)
                charts = [c.args[0] for c in call.call_args_list]
                self.assertEqual([(c.slope,c.cross_slope) for c in charts],
                                 [(.03,-.02)]+([(.05,0.)] if fail else []))

    def test_longitudinal_lift_through_turn(self):
        def ev(q):
            u,v,t = q.T
            return q,u-v-(t-.4)**2,np.c_[0*u+1,0*u-1,-2*(t-.4)]
        t = np.linspace(.1,.7,11)
        q = np.c_[.3+(t-.4)**2,np.full(11,.3),t]
        chart = tc.Longitudinal(q,ev,None,.05)
        actual,ok = chart.roots(chart.material(q),q[:,0]+.002)
        self.assertTrue(ok.all())
        np.testing.assert_allclose(actual[:,[2,1,0]],q,atol=1.e-11)

    def test_longitudinal_rejects_loss_of_rank(self):
        def ev(q):
            return q,None,np.array([[1.,0.,-20.],[1.,0.,1.]])
        with self.assertRaisesRegex(ValueError,'orientation'):
            tc.Longitudinal(np.array([[0.,0.,0.],[1.,1.,1.]]),ev,None,.05)

    def test_stationary_shift_over_crease(self):
        def ev(q):
            u,v,t = q.T
            return q,None,np.c_[u*0+1,u*0,.7-t]
        q = np.array([[.1,0.,.2],[.4,0.,.3],[.9,0.,.4],[.4,1.,.5],[.2,1.,.8]])
        chart = tc.Aligned(q,ev,None,np.array([.4]),{1:[.8,.2,.7]})
        np.testing.assert_allclose(chart.shift(np.linspace(.3,.5,15)),0.,atol=1.e-13)
        np.testing.assert_allclose(chart.lift(chart.transform(q),q[:,2]),q)

    @staticmethod
    def evaluate(sheet,q):
        x,y = q.T
        return np.c_[x,y,.2*abs(x)] if sheet=='a' else np.c_[x,0*x,y]

    def test_shared_crease(self):
        # (u,v,0.2|u|) meets (u,0,w) along a V with a unique corner.
        t = np.array([0.,1.,2.,3.])
        x = np.array([-.8,-.3,.2,.7])
        a = 'a',t,np.c_[x,x*0]
        b = 'b',t,np.c_[x,.2*abs(x)]
        sampler = SimpleNamespace(evaluate=self.evaluate)
        ops = SimpleNamespace(refine=lambda a,b,**kw:(a,b))
        p,pairs = tc.crease_pair(a,b,0.,sampler,ops)
        np.testing.assert_allclose(p,0.,atol=1.e-12)
        for left,right in pairs:
            np.testing.assert_allclose(self.evaluate('a',left[2]),self.evaluate('b',right[2]))
            self.assertTrue(np.all(np.diff(left[1])>0))
        # A long detour is outside the chord bracket.
        def sharp(sheet,q):
            u,v = q.T
            return np.c_[u,v,abs(u)] if sheet=='a' else np.c_[u,0*u,v]
        with self.assertRaisesRegex(ValueError,'outside crossing'):
            tc.crease_pair(a,('b',t,np.c_[x,abs(x)]),0.,SimpleNamespace(evaluate=sharp),ops)
        with self.assertRaisesRegex(ValueError,'ambiguous'):
            tc.crease_pair(a,b,2.,sampler,ops)

    def test_second_wire_failure_rolls_back(self):
        x = np.array([-.8,-.3,.2,.7])
        curves = {(5,0):('a',x,np.c_[x,0*x]),(5,1):('b',x,np.c_[x,.2*abs(x)])}
        wires = [([dict(arc='5',side=str(i),reversed=str(bool(i)).lower())],0.) for i in range(2)]
        calls = []
        def panel(w,**kw):
            calls.append(w)
            if len(calls)==2:
                raise ValueError('invalid')
            return {}
        ops = SimpleNamespace(refine=lambda a,b,**kw:(a,b),panel=lambda w,c,**kw:panel(w,**kw))
        surgery = Surgery()
        result = tc.split_creases(wires,curves,curves.copy(),{5:[dict(kind='Crossing')]},
                                  {'a':[0.]},SimpleNamespace(evaluate=self.evaluate),ops,
                                  surgery,{},{},6,lambda a,b:len(a[1])==3)
        self.assertEqual(len(calls),2)
        self.assertEqual(result,6)
        self.assertEqual(surgery,Surgery())
        self.assertEqual(len(curves),2)
        self.assertEqual([len(w) for w,_ in wires],[1,1])
