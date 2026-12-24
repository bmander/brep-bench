from unittest import TestCase
from unittest.mock import patch

import numpy as np

import fold_panels as fp
import moving_projection as mp
from fold_network import Branch


class ProjectionTests(TestCase):
    def test_velocity_and_pivot(self):
        j = np.array([[3.,-2.,-4.],[3.,1.,1.]])
        for kernel in (mp._steps,None):
            with patch.object(mp,'_steps',kernel):
                delta,pivot = mp.steps(np.array([1.,2.]),j,np.array([[2.,1.],[1.,-2.]]))
                np.testing.assert_array_equal(pivot,[0.,2.])
                self.assertTrue(np.isnan(delta[0]))
                self.assertEqual(delta[1],1.)

    def test_opposite_charts(self):
        def evaluate(q):
            u,v,t = q.T
            z = 0*u
            return q,v-.4-(t-.5)**2,np.c_[z,z+1,1-2*t]
        for sign in (1,-1):
            t = np.array([.5,.5,.5-.2*sign,.5-.2*sign,.5])
            rim = np.c_[[.2,.8,.8,.2,.2],.4+(t-.5)**2,t]
            chart = mp.Projection(rim,sign,evaluate,None)
            q = np.array([[.35,.41,.5-.1*sign],[.75,.4,.5]])
            xy = chart.transform(q)
            actual,ok = chart.roots(xy,np.array([.5,.51]))
            self.assertTrue(ok.all())
            np.testing.assert_allclose(actual,q,atol=1.e-11)
            if sign>0:
                first = xy[-1]
            else:
                self.assertFalse(np.allclose(first,xy[-1]))

    def test_conflicting_normal_constraints(self):
        with self.assertRaises(ValueError):
            mp.direction(np.zeros((2,3)),np.array([[1.,0.,0.],[-1.,0.,0.]]),1)

    def test_turn_on_reversed_edge(self):
        def use(i,rev):
            return dict(arc=str(i),side='0',source='Face(0)',reversed=rev)
        wire = [use(1,'true'),use(2,'false')]
        points = {0:np.array([1.,.4,.3]),2:np.array([.5,.3,.7])}
        branch = Branch(0,2,np.stack(list(points.values())),[])
        rings,sub,cuts,plan = fp.partition(
            wire,{1:[{},{}],2:[{},{}]},points,points,[branch],
            [(1,[(0,2,0)]),(-1,[(2,0,2)])],lambda q:q,3)
        self.assertEqual(cuts,{1:3,2:4})
        self.assertEqual([[r['arc'] for r in w] for w in rings],[['1','2','5'],['4','3','5']])
        self.assertEqual([r['arc'] for r in fp.neighbor(wire,cuts)],['3','1','2','4'])
        self.assertEqual(sub[3][0],sub[1][-1])
        self.assertEqual(plan.ends[3],(0,(1,True)))
        self.assertEqual(plan.ends[5],(0,1))
        self.assertEqual({w[-1]['reversed'] for w in rings},{'true','false'})
        merged = fp.Surgery(points=[np.zeros(3)])
        fp.merge(merged,plan)
        self.assertEqual(merged.ends[3],(1,(1,True)))
        with self.assertRaises(ValueError):
            fp.merge(merged,plan)

    def test_inverse_cubic_can_reverse_on_ordered_stations(self):
        t = np.arange(4.)
        xy = np.c_[[0.,.01,1.,2.],np.zeros(4)]
        self.assertTrue(fp.reverses((None,t,xy)))
        self.assertFalse(fp.reverses((None,xy[:,0],xy)))

    def test_exact_crossing_sections(self):
        # Translate the graphs z=u²/2 and z=u²/2+v-1/2 by
        # (t,0,t²/2). Both contacts have t=u. Their images meet at
        # v=1/2 on (2u,1/2,u²). Offset the second material coordinate.
        from scipy.interpolate import make_interp_spline
        knots = [0.]*3+[1.]*3
        def graph(offset):
            poles = [[[u,v+offset,z+(v+offset-.5 if offset else 0.)]
                      for v in (0.,.5,1.)] for u,z in [(0.,0.),(.5,0.),(1.,.5)]]
            return [2,2,knots,knots,poles,[]]
        t = np.linspace(0.,1.,5)
        z = t*0
        fields = [make_interp_spline(t,a) for a in (
            np.c_[t,z,t*t/2],np.tile(np.eye(3),(5,1,1)),np.c_[z+1,z,t],np.c_[z,z,z])]
        for side in (0,1):
            arc = [fp.station({},[u,.5,u],[u,.25,u],[2*u,.5,u*u],side)
                   for u in (.502,.5)]
            dense = fp.crossing_samples(graph(0.),['spline',*graph(.25)],fields,arc,side)
            self.assertIs(dense[0],arc[0])
            self.assertIs(dense[-1],arc[-1])
            self.assertGreater(len(dense),2)
            for p in dense:
                u = float(p['u1'])
                self.assertAlmostEqual(float(p['v'+str(2-side)]),.25)
                self.assertAlmostEqual(float(p['t2']),u)
                self.assertAlmostEqual(float(p['z']),u*u)
            with self.assertRaises(ValueError):
                fp.crossing_samples(graph(0.),['spline',*graph(.25)],fields,arc+arc[:1],side)
