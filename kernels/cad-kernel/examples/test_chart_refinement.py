"""Equivalence and invalidation checks for the analytical chart fast paths."""
from unittest import TestCase, skipUnless
from unittest.mock import patch

import numpy as np
from scipy.interpolate import NdBSpline, make_interp_spline

import chart_sampling as cs
import moving_projection as mp
from contact_chart import chart_nodes


class GridTests(TestCase):
    def test_span_inverse_matches_full_interpolation_at_uneven_knots(self):
        k = 7
        x,kx = chart_nodes(np.array([-.4,.07,.071,.8,1.]),k)
        y,ky = chart_nodes(np.array([.15,.25,.26,.261]),k)
        world = np.random.default_rng(117).normal(size=(len(y),len(x),3))
        trial = mp._trial_net(x,y,kx,ky,k,world)
        sy = make_interp_spline(y,world,k=k,t=ky)
        ref = make_interp_spline(x,sy.c.transpose(1,0,2),k=k,t=kx)
        np.testing.assert_allclose(trial.c,ref.c,rtol=2e-12,atol=2e-12)
        self.assertTrue(np.array_equal(trial.c[::k,::k],world[::k,::k].transpose(1,0,2)))

    def test_final_chart_uses_reference_interpolator(self):
        c = self.chart()
        axes = [np.linspace(min(v)-.01,max(v)+.01,7) for v in c.uv.T]
        with patch.object(mp,'_trial_net',side_effect=np.linalg.LinAlgError) as solve:
            tentative,_ = c.fit(axes,extend=False)
            final,_ = c.fit(axes,extend=True)
            self.assertEqual(solve.call_count,1)
        self.assertIsNotNone(tentative)
        self.assertIsNotNone(final)

    def chart(self):
        # The increasing-time branch t=.4+u/8 has a regular pivot.
        def evaluate(q):
            u,v,t = q.T
            return q,t-.4-u/8,np.tile([-.125,0.,1.],(len(t),1))

        q = np.array([[.2,.2],[.8,.2],[.8,.8],[.2,.8],[.2,.2]])
        chart = mp.Projection(np.c_[q,.4+q[:,0]/8],1,evaluate,None)
        chart.world = lambda q:q
        return chart

    def test_return_seam_keeps_the_reference_grid(self):
        w = [dict(arc=i) for i in (1,2,3,1)]
        self.assertFalse(mp.has_return(w[:1]))
        self.assertFalse(mp.has_return(w[:3]))
        self.assertTrue(mp.has_return(w))
        c = self.chart()
        with patch.object(c,'_refine',wraps=c._refine) as work:
            net = c.exchange(pinch=True)
        self.assertEqual(work.call_count,1)
        self.assertEqual(net.c.shape[:2],(421,421))

    def test_return_grid_requires_material_probes_and_retries_on_bad_trim(self):
        c = self.chart()
        plans = []
        def prepare(net):
            plans.append(tuple(net.k))
            if net.k[0]==5:
                raise ValueError('inverse trim failed')
            return net
        with patch.object(c,'boundary_probes',return_value=c.rim):
            net = c.exchange(pinch=True,probe_boundary=True,prepare=prepare)
        self.assertEqual(plans,[(5,5),(7,7)])
        np.testing.assert_allclose(net(c.uv),c.rim,atol=1.e-12)

    def test_directional_cells(self):
        axes = [np.array([0., .2, 1.]),np.array([0., .6, 1.])]
        k = 7
        t = tuple(chart_nodes(a,k)[1] for a in axes)
        c = np.zeros((15,15,3))
        c[2,:,0] = 1
        c[:,10,1] = 1
        net = NdBSpline(t,c,(k,k))
        # Only U varies in the first cell. Duplicate failures and
        # visits at a knot should issue a single midpoint cut.
        a,b = mp.directional_split(axes,np.array([[.2,.5],[.2,.5]]),net)
        np.testing.assert_allclose(a,[0.,.1,.2,1.])
        np.testing.assert_array_equal(b,axes[1])
        a,b = mp.directional_split(axes,np.array([[.9,.8]]),net)
        np.testing.assert_array_equal(a,axes[0])
        np.testing.assert_allclose(b,[0.,.6,.8,1.])
        # An inconclusive score must still make progress.
        a,b = mp.directional_split(axes,np.array([[.9,.4]]),net)
        np.testing.assert_allclose(a,[0.,.2,.6,1.])
        np.testing.assert_allclose(b,[0.,.3,.6,1.])

    def test_compact_grid_and_failed_shared_trim(self):
        chart = self.chart()
        net = chart.exchange()
        self.assertEqual(net.c.shape[:2],(85,85))
        np.testing.assert_allclose(net(chart.uv),chart.rim,atol=1.e-12)
        seen = []
        def prepare(candidate):
            seen.append(candidate.c.shape[0])
            if len(seen)==1:
                raise ValueError('surface residual')
            return candidate
        final = chart.exchange(prepare=prepare)
        self.assertEqual(seen,[85,421])
        np.testing.assert_allclose(final(chart.uv),chart.rim,atol=1.e-12)

    def test_only_matching_nodes_survive_bisection(self):
        c = self.chart()
        axes = [np.linspace(min(v)-.01,max(v)+.01,7) for v in c.uv.T]
        hist = []
        c.fit(axes,history=hist)
        new = [mp.subdivide(a,a[2:4]) for a in axes]
        with patch.object(c,'roots',wraps=c.roots) as work:
            fit,bad = c.fit(new,history=hist)
        self.assertIsNone(bad)
        with patch.object(c,'roots',wraps=c.roots) as full:
            reference,_ = c.fit(new)
        counts = lambda f:sum(len(call.args[0]) for call in f.call_args_list)
        self.assertLess(counts(work),counts(full))
        self.assertGreater(counts(work),0)
        np.testing.assert_array_equal(fit.c,reference.c)

    def test_retries_only_failed_nodes(self):
        c = self.chart()
        axes = [np.linspace(min(v)-.01,max(v)+.01,7) for v in c.uv.T]
        hist = []
        original = c.roots
        def failed(x,y):
            q,ok = original(x,y)
            ok[1] = False
            return q,ok
        with patch.object(c,'roots',failed):
            _,bad = c.fit(axes,history=hist)
        with patch.object(c,'roots',wraps=original) as repeat:
            fit,_ = c.fit(axes,history=hist)
        np.testing.assert_array_equal(repeat.call_args.args[0],bad)
        self.assertEqual(len(bad),1)
        np.testing.assert_array_equal(fit.c,c.fit(axes)[0].c)

    def test_recomputes_when_only_the_scan_seed_changes(self):
        c = self.chart()
        axes = [np.linspace(min(v)-.01,max(v)+.01,7) for v in c.uv.T]
        hist = []
        full,_ = c.fit(axes,history=hist)
        x,y,valid,values,inside,seed = hist
        i,j = np.argwhere(inside & valid)[0]
        seed[i,j] = np.nextafter(seed[i,j],np.inf)
        values[i,j] = np.nan
        with patch.object(c,'roots',wraps=c.roots) as work:
            fit,_ = c.fit(axes,history=hist)
        np.testing.assert_array_equal(work.call_args.args[0],[[x[j],y[i]]])
        np.testing.assert_array_equal(fit.c,full.c)

    def test_parallel_blocks(self):
        c = self.chart()
        axes = [np.linspace(min(v)-.01,max(v)+.01,40) for v in c.uv.T]
        multiple,_ = c.fit(axes)
        with patch.object(mp,'_steps',None):
            single,_ = c.fit(axes)
        np.testing.assert_allclose(multiple.c,single.c,atol=1.e-13)


class ProbeTests(TestCase):
    def test_displacement_and_clamping(self):
        rng = np.random.default_rng(391)
        xy = np.vstack([rng.random((100,2)),[[0,0],[1,1],[.25,.25],[.25,1]]])
        for k in (2,3,7,8):
            x,t = chart_nodes(np.array([0.,.25,.6,1.]),k)
            # A regular, nonplanar tensor with full interior multiplicities.
            a,b = np.meshgrid(x,x,indexing='ij')
            poles = np.stack([a,b,.2*np.sin(a+b)],axis=2)
            net = NdBSpline((t,t),poles,(k,k))
            target = net(xy)+rng.normal(0.,.001,xy.shape[:1]+(3,))
            np.testing.assert_allclose(mp.distance(net,xy,target),
                                       mp.reference_distance(net,xy,target),atol=2.e-13)

    @skipUnless(mp._errors,'build the trim_kernel release example')
    def test_thresholds_use_reference(self):
        t = [0.,0.,1.,1.]
        poles = np.array([[[u,v,0.] for v in (0.,1.)] for u in (0.,1.)])
        net = NdBSpline((t,t),poles,(1,1))
        q = np.full((6,2),.5)
        target = np.c_[q,[2.e-7,4.e-5,8.e-5,.00015,.002,1.e-6]]
        with patch.object(mp,'reference_distance',wraps=mp.reference_distance) as slow:
            mp.distance(net,q,target)
        slow.assert_called_once()
        np.testing.assert_array_equal(slow.call_args.args[2],target[:-1])

    @skipUnless(mp._errors,'build the trim_kernel release example')
    def test_singular_uses_reference(self):
        t = [0.,0.,1.,1.]
        net = NdBSpline((t,t),np.zeros((2,2,3)),(1,1))
        with patch.object(mp,'reference_distance',wraps=mp.reference_distance) as slow:
            e,raw = mp.distance(net,np.ones((2,2)),np.ones((2,3)))
        slow.assert_called_once()
        np.testing.assert_array_equal(e,raw)


class ProfileTests(TestCase):
    def test_differentiated_time_basis(self):
        t = np.linspace(0.,1.,30)
        v = make_interp_spline(t,np.c_[t,t*t,np.sin(t)],k=9).derivative()
        m = cs.Motion([None,None,v,v])
        if cs._available:
            self.assertIsNotNone(m.args)
        for order,actual in enumerate(m.sample(t)):
            np.testing.assert_allclose(actual,np.tile(v(t,order),2),atol=1.e-12)

    def test_subset_must_consider_later_stopping_times(self):
        # At the first iteration the sampled steps are small, but the
        # initial v is just outside the domain. An unsampled point needs
        # more steps. By the full grid's stopping time all v are in range.
        n = 64
        h = np.tile([[0.,0.,0.,1.],[0.,.5,0.,1.],[0.,1.,1.,1.]],(n,1,1))
        a = np.tile([1.,0.,0.,0.],(n,3,1))
        speed = np.tile([0.,1.,-2.],(n,1))
        spin = np.zeros_like(speed)
        v = np.full((n,n,1),-1.-4.e-12)
        v[1,1,0] = 0.
        ref = cs._profile_iterations(h,a,speed,spin,v.copy())
        self.assertIsNotNone(ref)
        np.testing.assert_array_equal(cs.reference_profile(h,a,speed,spin,v),ref)
        if cs._profile:
            np.testing.assert_array_equal(cs.profile_grid(h,a,speed,spin,v),ref)

    def test_reference_subset_cannot_accept_unsampled_failure(self):
        x = np.arange(137)
        h = np.array([[[i,0,0,1],[i,.5,0,1],[i,1,1,1]] for i in x])
        a = np.tile([1.,0.,0.,0.],(len(x),3,1))
        t = np.linspace(0.,1.,64)
        speed = np.c_[0*t,1+0*t,2*t]
        spin = np.zeros_like(speed)
        v = np.zeros((len(x),len(t),1))
        v[1,1] = 1.9
        ref = cs._profile_iterations(h,a,speed,spin,v.copy())
        np.testing.assert_array_equal(cs.reference_profile(h,a,speed,spin,v),ref)
        self.assertEqual(v[1,1,0],1.9)
        speed[1] *= -1
        with patch.object(cs,'_profile_iterations',wraps=cs._profile_iterations) as solve:
            self.assertIsNone(cs.reference_profile(h,a,speed,spin,v))
            self.assertEqual(solve.call_count,2)
        speed[-1] *= -1
        with patch.object(cs,'_profile_iterations',wraps=cs._profile_iterations) as solve:
            self.assertIsNone(cs.reference_profile(h,a,speed,spin,v))
            self.assertEqual(solve.call_count,1)

    @skipUnless(cs._profile,'build the trim_kernel release example')
    def test_profile_roots_and_singularity(self):
        # S(u,v) = (u,v,v²), velocity (0,1,2t) gives contact at v=t.
        h = np.array([[[x,0,0,1],[x,.5,0,1],[x,1,1,1]] for x in (0.,1.)])
        a = np.tile([1.,0.,0.,0.],(2,3,1))
        t = np.linspace(0.,1.,15)
        speed = np.c_[0*t,1+0*t,2*t]
        spin = np.zeros_like(speed)
        v = np.zeros((2,len(t),1))
        p = cs.profile_grid(h,a,speed,spin,v)
        for u,row in enumerate(p):
            np.testing.assert_allclose(row,np.c_[u+0*t,t,t*t],atol=1.e-14)
        self.assertFalse(v.any())
        self.assertIsNone(cs.profile_grid(h,a,spin,spin,v))
        speed[2] *= -1
        self.assertIsNone(cs.profile_grid(h,a,speed,spin,v))


class PreparedPanelTests(TestCase):
    def test_neighbour_edits_invalidate_a_successful_trial(self):
        from types import SimpleNamespace
        import fold_panels as fp

        get = SimpleNamespace(material=({('face',1):('spline',3,2)},None),
                              spline_contacts={'Face(1)'})
        q = np.array([[.1,.4,t] for t in (.2,.3,.4)])
        gradient = np.array([[1.,0.,g] for g in (1,-1,1)])
        trial = object()
        ops = SimpleNamespace(wire_parameters=lambda *_:(None,q),prepare=lambda *_:trial)
        for changed in ('none','wire','stations'):
            wires = {1:[{'source':'Face(1)','arc':'3','side':'0'}]}
            traces = {3:[{}]}
            def edit(*args):
                if changed=='wire':
                    wires[1] = list(wires[1])
                if changed=='stations':
                    traces[3] = list(traces[3])
            accepted = {}
            with patch.object(fp,'contact',return_value=lambda q:(None,None,gradient)), \
                 patch.object(fp.ruling_contact,'install',side_effect=edit):
                fp.install(wires,traces,get,None,ops,accepted=accepted)
            self.assertEqual(accepted,{1:trial} if changed=='none' else {})
