"""Contact chart checks. Run with python -m unittest test_contact_chart."""
import unittest
from unittest.mock import patch

import numpy as np
from scipy.interpolate import make_interp_spline, NdBSpline

import chart_sampling
from rotating_chart import contact, rotate
from contact_chart import cap_chart, inverse_chart, equations, oblique, profile, project, strip


class SectionSeed(unittest.TestCase):
    def test_interpolate_visits_but_keep_fallback_outside_time_range(self):
        from rotating_chart import _section_seed
        t = np.array([0.,1.,1.,0.,0.])
        v = np.array([0.,0.,1.,1.,0.])
        y = np.array([.5,.25,.5,1.1])
        q = np.array([.25,.5,.75,.5])
        guess = _section_seed(t,v,t+2*v,y,q,np.full(len(y),-1.))
        np.testing.assert_allclose(guess,[1.,1.25,2.,-1.])


class ChartSampling(unittest.TestCase):
    def setUp(self):
        self.rng = np.random.default_rng(131)
        self.t = np.linspace(0., 1., 33)
        self.fields = [make_interp_spline(self.t, self.rng.random((33, 3)), k=9)
                       for _ in range(4)]

    def test_different_time_bases_use_scipy(self):
        self.fields[3] = make_interp_spline(self.t, self.rng.random((33, 3)), k=3)
        motion = chart_sampling.Motion(self.fields)
        self.assertIsNone(motion.args)
        for order, value in enumerate(motion.sample(self.t)):
            expected = np.hstack([f(self.t, order) for f in self.fields[2:]])
            np.testing.assert_array_equal(value, expected)

    @unittest.skipUnless(chart_sampling._available, 'build the trim_kernel release example')
    def test_shared_twist_basis(self):
        # Non-contiguous time grid, including the two extrapolated end spans.
        t = np.linspace(-.01, 1.01, 60).reshape(5, 12).T
        motion = chart_sampling.Motion(self.fields)
        self.assertIsNotNone(motion.args)
        for order, value in enumerate(motion.sample(t)):
            expected = np.concatenate([f(t, order) for f in self.fields[2:]], axis=-1)
            np.testing.assert_allclose(value, expected, atol=1.e-12, rtol=1.e-13)

    @unittest.skipUnless(chart_sampling._available, 'build the trim_kernel release example')
    def test_rational_contact_jets(self):
        def knots(k):
            return np.repeat([0., .2, .65, 1.], [k+1, k, 1, k+1]).tolist()

        x = self.rng.uniform(-.001, 1.001, (400, 6))[:, ::2]
        x[:5] = [[0., 1., 0.], [1., 0., 1.], [.2, .65, .5],
                 [np.nextafter(.2, 0.), .2, .25], [.65, np.nextafter(.2, 1.), .75]]
        for du, dv in [(2, 2), (2, 3), (3, 2), (3, 3)]:
            u, v = knots(du), knots(dv)
            shape = len(u)-du-1, len(v)-dv-1
            p = self.rng.random((*shape, 3))
            weights = self.rng.uniform(.5, 1.5, shape)
            data = [du, dv, u, v, p, weights]
            with patch.object(chart_sampling, '_available', False):
                expected = contact(data, x, self.fields)(x)
            actual = contact(data, x, self.fields)(x)
            for a, b in zip(actual, expected):
                np.testing.assert_allclose(a, b, rtol=1.e-12, atol=1.e-10)


class ContactChart(unittest.TestCase):
    def setUp(self):
        # Extrude z = v² along u. Translation (0,t,t²) gives
        # contact at t = v, so the image is (u,2v,2v²).
        poles = [[[u,0,0],[u,.5,0],[u,1,1]] for u in (0.,1.)]
        self.data = [1,2,[0.,0.,1.,1.],[0.]*3+[1.]*3,poles,[]]
        t = np.linspace(0.,1.,17)
        zero = np.zeros_like(t)
        self.fields = [make_interp_spline(t,a) for a in (
            np.c_[zero,t,t*t], np.tile(np.eye(3),(len(t),1,1)),
            np.c_[zero,zero+1,2*t], np.zeros((len(t),3)))]
        self.samples = np.array([[0.,.1,.1],[1.,.2,.2],[1.,.9,.9],[0.,.8,.8]])

    def test_interior_contact(self):
        for dense in (False,True):
            (k,l,u,v,p,_),uv = oblique(self.data,self.samples,self.fields,dense)
            chart = NdBSpline((u,v),p,(k,l))
            # Affine combinations in the projected chart correspond
            # to the same affine combinations in material coordinates.
            weights = np.array([[.2,.3,.1,.4],[.05,.1,.8,.05]])
            a,b,_ = (weights@self.samples).T
            np.testing.assert_allclose(chart(weights@uv),np.c_[a,2*b,2*b*b],atol=1.e-10,rtol=0.)

    def long_profile(self):
        # Reproduce u exactly on a nonuniform cubic spline. The repeated
        # material knot has the same position but only C0 continuity is
        # promised by the input.
        knots = np.sort(np.r_[np.zeros(3),np.linspace(0.,1.,101),.5,.5,np.ones(3)])
        u = np.lib.stride_tricks.sliding_window_view(knots[1:-1],3).mean(axis=1)
        p = [[[x,0,0],[x,.5,0],[x,1,1]] for x in u]
        return [3,2,knots.tolist(),self.data[3],p,[]]

    def test_long_profile_direct_chart(self):
        data = self.long_profile()
        for dense in (False,True):
            (k,l,u,v,p,_),uv = oblique(data,self.samples,self.fields,dense)
            self.assertEqual(k,5)
            self.assertLess(len(p),120)
            self.assertEqual(np.count_nonzero(u==.5),k)
            chart = NdBSpline((u,v),p,(k,l))
            weights = np.random.default_rng(16).dirichlet(np.ones(4),120)
            x,y,_ = (weights@self.samples).T
            np.testing.assert_allclose(chart(weights@uv),np.c_[x,2*y,2*y*y],
                                       atol=1.e-10,rtol=0.)

    def test_long_profile_failure_retries_original_grid(self):
        with patch('contact_chart.longitudinal_grid',side_effect=ValueError('contact fold')):
            (k,l,u,v,p,_),uv = oblique(self.long_profile(),self.samples,self.fields,False)
        self.assertEqual(k,8)
        chart = NdBSpline((u,v),p,(k,l))
        x,y,_ = self.samples.T
        np.testing.assert_allclose(chart(uv),np.c_[x,2*y,2*y*y],atol=1.e-10,rtol=0.)

    def test_strip_encloses_both_branches(self):
        u = np.linspace(0.,1.,81)
        base = .45*(u-.4)**2
        top = base+.1+.15*u
        lower,width = strip(np.r_[u,u],np.r_[base,top])
        self.assertTrue(np.all(lower(u)<base))
        self.assertTrue(np.all(lower(u)+width(u)>top))
        self.assertTrue(np.all(width(np.linspace(0.,1.,1001))>0))

    def test_cap_recovery_in_a_sheared_chart(self):
        # Verify that the shear used to build the chart is also
        # applied to the newly solved cap coordinates.
        samples = self.samples
        projected = project(profile(self.data,samples), samples, self.fields, False,
                            self.data[3], samples.min(0), np.ptp(samples,axis=0),
                            .2, 1., False, recover=True)
        (k,l,u,v,p,_),uv,(transform,cap,_),kind = projected
        self.assertEqual(kind, 'cap')
        np.testing.assert_allclose(transform(samples),uv,atol=1.e-12)
        q = cap(np.array([[.3,.31,.4],[.7,.48,.4]]))
        world = NdBSpline((u,v),p,(k,l))(transform(q))
        np.testing.assert_allclose(world,[[.3,.8,.32],[.7,.8,.32]],atol=1.e-9)

    def test_cap_stations_follow_contact_after_projection(self):
        params = self.samples
        c = profile(self.data,params)
        result = project(c,params,self.fields,False,self.data[3],params.min(0),
                         np.ptp(params,axis=0),0.,0.,True,spans=8)
        (k,l,u,v,p,_),_,(transform,cap,spacing) = result
        self.assertGreater(spacing,0.)
        q = np.array([[.2,.41,.4],[.4,.39,.4],[.6,.42,.4]])
        corrected = cap(q)
        np.testing.assert_allclose(corrected[:,1],.4,atol=1.e-12,rtol=0.)
        np.testing.assert_allclose(corrected[:,2],q[:,2])
        world = NdBSpline((u,v),p,(k,l))(transform(corrected))
        np.testing.assert_allclose(world, np.c_[q[:,0],.8*np.ones(3),.32*np.ones(3)],
                                   atol=1.e-9,rtol=0.)

    def moving_knot(self):
        # The source is z=u²-uv. Translation (t,0,t²) gives
        # 2u=v+2t and the knot u=.5 follows v=1-2t.
        ku = [0.,0.,0.,.5,1.,1.,1.]
        kv = [0.,0.,0.,.7,1.,1.,1.]
        poles = [[[u,v,h-u*v] for v in (0.,.35,.85,1.)]
                 for u,h in zip((0.,.25,.75,1.),(0.,0.,.5,1.))]
        data = [2,2,ku,kv,poles,[]]
        times = np.linspace(0.,1.,17)
        zero = np.zeros_like(times)
        fields = self.fields.copy()
        fields[0] = make_interp_spline(times,np.c_[times,zero,times**2])
        fields[2] = make_interp_spline(times,np.c_[zero+1,zero,2*times])
        return data,fields

    def test_cap_inverse_graph(self):
        data,fields = self.moving_knot()
        v = np.linspace(.1,.9,41)
        t = np.r_[.3*(1-v)**2,np.zeros_like(v)]
        v = np.r_[v,v]
        u = t+v/2
        params = np.c_[u,v,t]
        (k,l,us,vs,p,_),uv = cap_chart(data,params,fields,False)
        chart = NdBSpline((us,vs),p,(k,l))
        np.testing.assert_allclose(chart(uv),np.c_[u+t,v,u*u-u*v+t*t],atol=1.e-10,rtol=0.)
        np.testing.assert_array_equal(uv[41:,1],0.)
        self.assertIsNone(cap_chart(data,params[:41],fields,False))

    def test_moving_knot_in_inverse_graph(self):
        data,fields = self.moving_knot()
        v,t = np.array([[.05,.9,.9,.05],[.3,.3,.45,.45]])
        params = np.c_[t+v/2,v,t]
        (k,l,us,vs,p,_),uv = inverse_chart(data,params,fields,False)
        chart = NdBSpline((us,vs),p,(k,l))
        u = params[:,0]
        np.testing.assert_allclose(chart(uv),np.c_[u+t,v,u*u-u*v+t*t],atol=1.e-10,rtol=0.)
        samples = chart([[0.,.34],[1.,.34]])
        np.testing.assert_allclose(samples[:,1],[.32,.7],atol=1.e-10,rtol=0.)

    def test_rotating_chart_gradient(self):
        data,fields = self.moving_knot()
        # A genuinely rational net exercises the weight derivatives.
        data[-1] = [[1.,.8,.9,1.],[.92,.95,.91,1.],
                    [.8,.7,.85,.96],[.9,.85,.75,.7]]
        times = np.linspace(0.,1.,17)
        fields[3] = make_interp_spline(times,np.c_[times,times**2,-times])
        evaluate = contact(data,self.samples,fields)
        q = np.array([[.15,.12,.25],[.35,.38,.28],[.75,.79,.42]])
        gradient = evaluate(q)[2]
        for j,h in enumerate(np.eye(3)*1.e-6):
            diff = (evaluate(q+h)[1]-evaluate(q-h)[1])/2.e-6
            np.testing.assert_allclose(gradient[:,j],diff,atol=1.e-8,rtol=0.)

    def test_turning_section_and_pinch_anchor(self):
        data,fields = self.moving_knot()
        v = np.array([.2,.8,.8,.2,.2])
        t = np.array([.2,.2,.45,.45,.2])
        u = t+v/2
        params = np.c_[u,v,t]
        result = rotate(data,params,fields,pinches=[2])
        self.assertIsNotNone(result)
        (k,l,ys,vs,p,_),uv,mapping = result
        self.assertIn(uv[2,0],ys)
        self.assertIn(uv[2,1],vs)
        np.testing.assert_allclose(mapping.transform(params),uv)
        shifted = params.copy()
        shifted[:,0] += .001
        corrected = mapping.cap(shifted)
        np.testing.assert_allclose(corrected[:,2],t)
        np.testing.assert_allclose(2*corrected[:,0]-corrected[:,1],2*t,atol=1.e-10)
        sheet = NdBSpline((ys,vs),p,(k,l))
        np.testing.assert_allclose(sheet(uv),np.c_[u+t,v,u*u-u*v+t*t],atol=1.e-9,rtol=0.)

    def test_transverse_cubic_and_inverse(self):
        from rotating_chart import _stretch, _inverse_strip
        x = np.linspace(0., 1., 4097)
        s = _stretch(x)
        np.testing.assert_array_equal(s[[0, -1]], [0., 1.])
        np.testing.assert_allclose(_inverse_strip(s), x, rtol=0., atol=3e-16)
        secants = np.diff(s)/np.diff(x)
        self.assertGreaterEqual(min(secants), 2/3)
        self.assertLessEqual(max(secants), 7/6)
        np.testing.assert_allclose(_inverse_strip(np.array([-.02, 1.02])), [-.03, 1.03])

    def test_turning_chart_reparameterizes_trim_and_pinch_together(self):
        from rotating_chart import _inverse_strip
        data, fields = self.moving_knot()
        v = np.array([.2, .8, .8, .2, .2])
        t = np.array([.2, .2, .45, .45, .2])
        u = t+v/2
        q = np.c_[u,v,t]
        ordinary = rotate(data, q, fields, pinches=[2])
        net, uv, mapping = rotate(data, q, fields, dense=True, pinches=[2])
        k,l,ys,vs,p,_ = net
        np.testing.assert_allclose(uv[:, 1], _inverse_strip(ordinary[1][:, 1]))
        np.testing.assert_allclose(mapping.transform(q), uv)
        self.assertIn(uv[2, 0], ys)
        self.assertIn(uv[2, 1], vs)
        self.assertLess(p.shape[0]*p.shape[1], 769*289)
        surface = NdBSpline((ys,vs), p, (k,l))
        np.testing.assert_allclose(surface(uv), np.c_[u+t, v, u*u-u*v+t*t], atol=1e-9, rtol=0.)

    def test_refinement_reuses_only_identical_nodes(self):
        from rotating_chart import _tensor_grid
        def solve(y,v):
            return np.c_[y, v, y*v]
        a = np.array([0., .4, .6, 1.])
        b = np.array([0., .5, 1.])
        old = a, b, _tensor_grid(solve, a, b)
        y = np.array([0., .1, .3, .6, 1.])
        v = np.array([0., .25, .5, 1.])
        def missing(x,z):
            self.assertEqual(len(x), len(y)*len(v)-3*3)
            return solve(x,z)
        np.testing.assert_array_equal(_tensor_grid(missing, y, v, old), _tensor_grid(solve, y, v))
        self.assertIsNone(_tensor_grid(lambda x,z: None, y, v, old))

    def test_probe_refines_only_the_axis_with_a_missed_bulge(self):
        from rotating_chart import _refine
        # The boundary points at the four corners agree with a plane.
        # A displacement depending only on y vanishes on the v probes.
        net = (1, 1, [0.,0.,1.,1.], [0.,0.,1.,1.],
               np.array([[[y,v,0.] for v in (0.,1.)] for y in (0.,1.)]), [])
        b = np.array([0., 1.])
        uv = np.array([[0., 0.], [1., 1.]])
        xyz = np.c_[uv, [0., 0.]]
        def solve(y,v):
            return np.c_[y, v, 1.e-5*y*(1-y)]
        left, right = _refine(net, uv, xyz, b, b, solve)
        np.testing.assert_array_equal(left, [0., .5, 1.])
        np.testing.assert_array_equal(right, b)
        self.assertIsNone(_refine(net, uv, xyz, b, b, lambda y,v: None))

    def test_dense_fallback_keeps_original_coordinates(self):
        data, fields = self.moving_knot()
        v = np.array([.2, .8, .8, .2, .2])
        t = np.array([.2, .2, .45, .45, .2])
        q = np.c_[t+v/2,v,t]
        ordinary = rotate(data, q, fields, pinches=[2])
        with patch('rotating_chart._adaptive', return_value=None) as propose:
            net, uv, mapping = rotate(data, q, fields, dense=True, pinches=[2])
        self.assertTrue(propose.called)
        np.testing.assert_allclose(uv, ordinary[1])
        np.testing.assert_allclose(mapping.transform(q), uv)
        self.assertIn(uv[2, 1], net[3])

    def test_multispan_cubic_profile(self):
        # Elevate the original polynomial to degree three and insert
        # a knot. Both sides still satisfy g=2(t-v).
        from scipy.interpolate import BSpline
        c = BSpline([0.]*4+[1.]*4,[[0.,0.],[1/3,0.],[2/3,1/3],[1.,1.]],3)
        c = c.insert_knot(.4)
        poles = [[[u,v,h] for v,h in c.c] for u in (0.,1.)]
        data = [1,3,self.data[2],c.t.tolist(),poles,[]]
        u,v,t = self.samples.T
        gradient = equations(profile(data,self.samples),u,data[3],self.fields,np.ones(3))
        _,g,gv,gt = gradient(v[:,None],t[:,None]+.05)
        np.testing.assert_allclose(g,.1,atol=1.e-12)
        np.testing.assert_allclose(gv,-2.,atol=1.e-12)
        np.testing.assert_allclose(gt,2.,atol=1.e-12)

    def test_rational_profile_derivatives(self):
        self.data[-1] = [[1.,.75,1.],[1.,.9,1.]]
        c = profile(self.data,self.samples)
        u,v,t = self.samples.T
        size = np.ptp(self.samples,axis=0)
        f = equations(c,u,self.data[3],self.fields,size)
        v,t = v[:,None],t[:,None]+.03
        _,_,gv,gt = f(v,t)
        h = 1.e-6
        for derivative,dx,dt in [(gv,h*size[1],0.),(gt,0.,h*size[2])]:
            diff = (f(v+dx,t+dt)[1]-f(v-dx,t-dt)[1])/(2*h)
            np.testing.assert_allclose(derivative,diff,atol=1.e-8,rtol=0.)


if __name__ == '__main__':
    unittest.main()
