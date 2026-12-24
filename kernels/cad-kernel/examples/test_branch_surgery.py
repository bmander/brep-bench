"""Small fixtures independent of the Benchy wire and vertex numbering."""
from collections import Counter
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import numpy as np
from scipy.interpolate import CubicSpline

import branch_surgery as surgery


def row(i,k,back=False,source='Face(7)'):
    return dict(arc=str(i),side=str(k),source=source,reversed=str(back).lower())


class BranchSurgery(unittest.TestCase):
    def test_crossings_need_a_pair_of_turns(self):
        xy = np.array([[0.,0.],[1.,1.],[1.5,.5],[1.,0.],[0.,1.]])
        uv = np.vstack([xy,xy+[3.,2.]])
        sign = [1,1,-1,1,1]*2
        for kernel in (surgery.KERNEL,None):
            with patch.object(surgery,'KERNEL',kernel):
                np.testing.assert_allclose(surgery.seeds(uv,sign),
                                           [[0,.5,3,.5],[5,.5,8,.5]])
                self.assertEqual(len(surgery.seeds(uv,np.ones(len(uv)))),0)

    def test_complement_keeps_original_stations(self):
        t = np.arange(7.)
        uv = np.c_[t,t*t]
        f = CubicSpline(t,uv)
        a,b = surgery.complement(f,[(1.,3.5,[1.,1.],[3.5,12.25])])
        np.testing.assert_array_equal(a[1],[0.,1.])
        np.testing.assert_array_equal(b[1],[0.,.5,1.5,2.5])
        np.testing.assert_array_equal(b[0][1:],uv[4:])

    def test_reversed_coedge(self):
        wire = [row(9,1,True),row(2,1)]
        out = surgery.replace(wire,9,[9,12,15],0,False)
        self.assertEqual([surgery.key(r) for r in out],[(15,0),(12,0),(9,0),(2,1)])
        self.assertTrue(all(map(surgery.rev,out[:-1])))
        self.assertEqual(wire,[row(9,1,True),row(2,1)])

    def test_one_event_has_two_uses_of_every_new_edge(self):
        aw = [row(5,0)]
        bw = [row(6,0),row(8,0),row(5,1,True)]
        cw = [row(6,1,True)]
        a,b,c = object(),object(),object()
        x = np.c_[np.arange(4.),np.zeros(4)]
        t = np.arange(4.)
        trial = {(5,0):(a,t,x),(5,1):(b,t,x),(6,0):(b,t,x),
                 (6,1):(c,t,x),(8,0):(b,t,x)}
        class Sheet:
            def Copy(self):
                return object()
        sheet = Sheet()
        for k in ((5,1),(6,0),(8,0)):
            trial[k] = (sheet,t,x)
        ops = SimpleNamespace(surface_derivative=None,
            refine=lambda l,r,**kwargs:(l,r),cut_support=lambda surface,*_:surface)
        event = surgery.Event(1.,2.,.5,2.5,np.array([1.,0.,1.,0.,2.,0.]),
                              np.array([[1.,0.,2.,0.],[.5,0.,2.,1.]]),
                              np.array([[2.,1.,.5,0.],[2.5,0.,2.5,0.]]))
        plan = surgery.Surgery()
        with patch.object(surgery,'events',return_value=[event]), \
             patch.object(surgery,'point',side_effect=lambda sheet,p:np.r_[p,0.]):
            wires,n = plan.splice(aw,bw,cw,trial,10,None,ops)
        self.assertEqual((len(wires),n,len(plan.points)),(4,14,3))
        uses = Counter((surgery.key(r)[0],surgery.rev(r)) for wire in wires for r in wire)
        for i in plan.ends:
            self.assertEqual((uses[i,True],uses[i,False]),(1,1))
        self.assertNotEqual(trial[12,0][0],trial[12,1][0])
        self.assertEqual(plan.ends[5][1],plan.ends[10][0])
        self.assertEqual(plan.ends[12][0],plan.ends[5][1])
        self.assertEqual(plan.ends[12][1],plan.ends[13][0])

    def test_failed_child_is_transactional(self):
        a,b,c = [row(5,0)],[row(6,0),row(5,1,True)],[row(6,1)]
        prepared = [(w,0.) for w in (a,b,c)]
        curves = {(5,0):object()}
        ready,cache,cuts = {},{},{}
        def fail(plan,aw,bw,cw,trial,*args):
            plan.vertex(np.ones(3))
            trial[12,0] = object()
            raise ValueError('invalid panel')
        with patch.object(surgery.Surgery,'splice',fail):
            result,n = surgery.attempt(prepared,[(a,[(5,0)])],ready,curves,{},
                {5:[dict(kind='Crossing')],6:[dict(kind='Smooth')]},None,None,cache,cuts,10,None)
        self.assertEqual((n,result.points,result.ends,cache,cuts,ready),(10,[],{},{},{},{}))
        self.assertEqual(list(curves),[(5,0)])
        self.assertEqual([w for w,_ in prepared],[a,b,c])
