from unittest import TestCase
from unittest.mock import patch

import numpy as np
from scipy.interpolate import make_interp_spline

import ruling_contact as rc


class RulingTests(TestCase):
    def setUp(self):
        # P=(u,0,u²/2), axis Y. With this spin and velocity g=v-u.
        self.data = (np.array([0.,1.,0.]),2,[0.,0.,0.,1.,1.,1.],
                     np.array([[0.,0.,0.],[.5,0.,0.],[1.,0.,.5]]),[])
        def field(a,b):
            return make_interp_spline([0.,1.],[a,b],k=1)
        self.fields = [field([0.,0.,0.],[0.,0.,1.]),field(np.eye(3),np.eye(3)),
                       field([1.,0.,0.],[1.,0.,0.]),field([1.,0.,0.],[1.,0.,0.])]
        self.q = np.array([[.2,.2,.3],[.7,.7,.3],[.7,.7,.8],[.2,.2,.8]])

    def test_ruling_and_pose(self):
        for kernel in (rc._grid,None):
            with patch.object(rc,'_grid',kernel):
                net,xy,_ = rc.graph(self.data,self.q,self.fields,8)
                np.testing.assert_allclose(xy,self.q[:,[0,2]]*[1,8])
                for u,t in ((.35,.61),(.63,.4)):
                    p = net(np.array([[u,t*8]]))[0]
                    np.testing.assert_allclose(p[:3]/p[3],[u,u,.5*u*u+t],atol=1.e-12)

    def test_weighted_ruling(self):
        data = (*self.data[:-1],[1.,.6,1.])
        net,_,_ = rc.graph(data,self.q,self.fields,1.)
        evaluate = rc.evaluator(data,self.fields)
        p,g,j = evaluate(self.q)
        q = self.q.copy()
        q[:,1] -= g/j[:,1]
        p,g,j = evaluate(q)
        np.testing.assert_allclose(g,0,atol=1.e-14)
        p[:,2] += q[:,2]
        h = net(q[:,[0,2]])
        np.testing.assert_allclose(h[:,:3]/h[:,3:],p,atol=1.e-12)

    def test_reject_zero_pivot(self):
        self.fields[3].c[:] = 0
        with self.assertRaisesRegex(ValueError,'pole'):
            rc.graph(self.data,self.q,self.fields,1.)

    def test_reject_pole_between_stations(self):
        axes = np.arange(5.),np.arange(5.)
        bad = np.zeros((4,4),bool)
        ring = np.array([[.1,.1],[3.9,.1],[3.9,3.9],[.1,3.9],[.1,.1]])
        mask = rc.cells(axes,ring)
        self.assertTrue(mask.all())
        bad[1,2] = True
        wire = [dict(arc=i,side=0,reversed='false') for i in range(4)]
        curves = {(i,0):('sheet',np.array([0.,1.]),ring[i:i+2]) for i in range(4)}
        with self.assertRaisesRegex(ValueError,'inside'):
            rc.verify(wire,curves,{'sheet':(axes,bad)})
        bad[0,0] = True
        with self.assertRaisesRegex(ValueError,'near'):
            rc.verify(wire,curves,{'sheet':(axes,bad)})

    def test_no_distant_station_projection(self):
        net,xy,_ = rc.graph(self.data,self.q,self.fields,1.)
        with self.assertRaisesRegex(ValueError,'distant'):
            rc.project(net,xy,np.zeros((4,3)))

    def test_no_blending_across_corner(self):
        line = (self.data[0],1,[0.,0.,.5,1.,1.],self.data[3],[])
        with self.assertRaisesRegex(ValueError,'discontinuous'):
            rc.graph(line,self.q,self.fields,1.)

    def test_two_visit_vertex(self):
        def first(q):
            u,v,_ = q.T
            return np.c_[u,v,0*u],v-u,np.array([[-1.,1.,0.]])
        def second(q):
            u,v,t = q.T
            return np.c_[u,v,0*u],t-.35,np.array([[0.,0.,1.]])
        seed = np.array([.4001,.4002,.3501,.4,.4,.35])
        root,xyz = rc.junction(first,second,self.fields,seed,1)
        np.testing.assert_allclose(root,np.tile([.4,.4,.35],2),atol=1.e-12)
        np.testing.assert_allclose(xyz,[.4,.4,.35],atol=1.e-12)
        seed[0] += .01
        with self.assertRaisesRegex(ValueError,'unresolved'):
            rc.junction(first,second,self.fields,seed,1)

    def test_sphere_turn_lifts_near_longitude_cut(self):
        import fold_network as fn
        uses = [dict(arc=1,side=0,reversed='false')]
        entries = [dict(kind='Smooth',source2='Face(9)',u2='6.26')]*2
        sphere = ['sphere',([0.,0.,0.],[0.,0.,1.],[1.,0.,0.]),1.]
        params = np.array([[.1,0.,.4],[.3,0.,.6]])
        def evaluate(q):
            return np.c_[q[:,0],q[:,2]-.5],None
        def source(q):
            return (np.array([[1.,0.,0.]]),)
        partners = {}
        with patch.object(fn,'fold_jet',return_value=evaluate), \
             patch.object(fn,'boundary_root',return_value=params.mean(axis=0)), \
             patch.object(fn,'contact',return_value=source):
            fn.anchors(None,params,None,uses,{1:entries},{('face',9):sphere},partners)
        np.testing.assert_allclose(partners[0],[2*np.pi,0.,.5])

    def test_section_needs_a_common_material_witness(self):
        from types import SimpleNamespace
        # g=t-u, with the source boundary in the plane y=0. Both
        # pcurves move together, including in the failing example.
        def ev(q):
            u,v,t = q.T
            return np.c_[u,0*u,0*u],t-u,np.tile([-1.,0.,1.],(len(t),1))
        get = SimpleNamespace(material=({('face',8):(None,None)},self.fields))
        arc = [dict(source1='Face(8)',source2='Face(7)')]
        t = np.array([0.,.5,1.])
        x = np.c_[[.1,.4,.8],t]
        material = np.c_[np.zeros((2,3)),[.1,.8],[0.,0.],[.1,.8]]
        initial = [(i,t[::2],x[::2].copy()) for i in range(2)]
        result = [(i,t,x) for i in range(2)]
        def check(z):
            s = SimpleNamespace(evaluate=lambda i,p:np.c_[p[:,0],p[:,0]*0+z,p[:,0]])
            return rc.section_witness(result,initial,material,arc,1,get,s)
        with patch.object(rc,'contact',return_value=ev):
            self.assertTrue(check(0.))
            self.assertFalse(check(.004))
            initial[0][2][-1,0] += .01
            # A new end point may no longer stand for the old material vertex.
            self.assertFalse(check(0.))
