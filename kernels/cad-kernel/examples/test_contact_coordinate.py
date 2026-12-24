import unittest
from scipy.interpolate import BSpline
import numpy as np
import contact_coordinate as cc


@unittest.skipUnless(hasattr(cc.fit.KERNEL,'trim_contact_coordinate'),'build trim_kernel')
class ContactCoordinates(unittest.TestCase):
    def test_single_jet(self):
        p=np.zeros((3,2,3))
        p[:,:,0]=np.array([0.,1.,3.])[:,None]
        t=np.array([0.,0.,1.,2.,2.])
        np.testing.assert_allclose(cc.coordinate(t,1,p,np.ones((4,2),bool)),[0.,2/3,2.])
        p[2]=p[1]
        p[2,:,1]=1.
        np.testing.assert_allclose(cc.coordinate(t,1,p,np.ones((4,2),bool)),[0.,1.,2.])

    def test_transport(self):
        x=np.array([0.,.5,1.])
        maps=[(x,np.array([0.,.12,1.])),(x,np.array([0.,.7,1.]))]
        for k,p,t in [(3,[[.1,.2],[1.5,.4],[-.5,.6],[.95,.8]],[0.]*4+[1.]*4),
                      (2,[[.25,0],[.75,.4],[.25,1]],[0.]*3+[1.]*3),
                      (1,[[1,0],[.5,.5],[0,1]],[0.,0.,.5,1.,1.])]:
            t,p=np.array(t),np.array(p,float)
            u,q=cc.transport(t,p,k,maps)
            s=np.linspace(0.,1.,801)
            orig=BSpline(t,p,k)(s)
            mapped=BSpline(u,q,k)(s)
            for j,(a,b) in enumerate(maps):
                scale,off=cc.affine(a,b,orig[:,j])
                np.testing.assert_allclose(mapped[:,j],scale*orig[:,j]+off,atol=1.e-12)

    def test_warped_certificate(self):
        x=np.array([0.,.3,1.])
        y=np.array([0.,.5,1.])
        p=np.zeros((3,3,3))
        p[:,:,0]=x[:,None]
        p[:,:,1]=x
        net=dict(p=p,u=x[[0,0,1,2,2]],v=x[[0,0,1,2,2]],k=1,l=1)
        z=dict(net,g=y,h=x,u=y[[0,0,1,2,2]])
        box=np.array([[[0.,0.],[1.,1.],[0.,0.],[1.,1.]]])
        self.assertLess(cc.bounds(net,z,box)[0],1.e-12)
        z['p']=p+.1
        self.assertGreater(cc.bounds(net,z,box)[0],.1)
        z['g']=x
        with self.assertRaises(ValueError):cc.bounds(net,z,box)

    def test_compression_across_speed_jumps(self):
        # A planar strip traversed at three different material speeds.
        x=np.linspace(0.,1.,7)
        y=np.cumsum([0.,1.,2.,1.,3.,1.,1.])/9
        t=np.repeat(x,[4,3,3,3,3,3,4])
        g=np.repeat(y,[4,3,3,3,3,3,4])
        p=np.zeros((19,2,3))
        p[:,:,0]=np.convolve(g[1:-1],np.ones(3)/3,'valid')[:,None]
        p[:,1,1]=1.
        src=dict(u=t,v=np.array([0.,0.,1.,1.]),k=3,l=1,p=p)
        box=np.array([[[0.,0.],[1.,1.],[0.,0.],[1.,1.]]])
        z=cc.fit_net(src,box)
        self.assertLess(len(z['p']),len(p))
        np.testing.assert_allclose(z['g'],y)
        self.assertLess(cc.bounds(src,z,box)[0],1.e-10)
        unwarped=cc.fit_net(src,box,warp=False)
        self.assertLess(len(z['p']),len(unwarped['p']))

    def test_mapped_edges_and_step(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from OCP.BRep import BRep_Tool as B
        from OCP.BRepBuilderAPI import BRepBuilderAPI_NurbsConvert
        from OCP.BRepCheck import BRepCheck_Analyzer
        from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
        from OCP.TopoDS import TopoDS
        from compact_step import knots
        from exchange_checks import native_graph
        from step_export import validate,write_step
        from sweep_solid import explore,TopAbs_FACE,topology_counts,solid_structure

        part=BRepBuilderAPI_NurbsConvert(BRepPrimAPI_MakeBox(2.,3.,4.).Shape()).Shape()
        encoded=native_graph(part)
        f=TopoDS.Face_s(next(explore(part,TopAbs_FACE)))
        s=B.Surface_s(f)
        lo,hi,_,_=s.Bounds()
        s.InsertUKnot((lo+hi)/2,1,1.e-12)
        u,v=knots(s.UKnotSequence()),knots(s.VKnotSequence())
        g=np.unique(u)
        g[1]=lo+.25*(hi-lo)
        p=np.array([[s.Pole(i+1,j+1).Coord() for j in range(s.NbVPoles())]
                    for i in range(s.NbUPoles())])
        z=dict(u=g[[0,0,1,2,2]],v=v,g=g,h=np.unique(v),p=p,k=1,l=1,err=0.)
        self.assertGreater(cc.apply(f,s,z),0)
        self.assertTrue(BRepCheck_Analyzer(part).IsValid())
        self.assertEqual(native_graph(part),encoded)
        with TemporaryDirectory() as td:
            dest=Path(td)/'contact.step'
            write_step(part,dest)
            self.assertEqual(validate(dest,6,*topology_counts(part),solid_structure(part),
                                      encoded=encoded,max_tolerance=.001),encoded)

    def test_planner_changes_contact_coordinate(self):
        from OCP.BRep import BRep_Tool as B
        from OCP.BRepBuilderAPI import BRepBuilderAPI_NurbsConvert
        from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
        from OCP.BRepCheck import BRepCheck_Analyzer
        from OCP.TopoDS import TopoDS
        from compact_step import knots
        from sweep_solid import explore, TopAbs_FACE
        from exchange_checks import native_graph
        part=BRepBuilderAPI_NurbsConvert(BRepPrimAPI_MakeBox(1.,2.,3.).Shape()).Shape()
        encoded=native_graph(part)
        face=TopoDS.Face_s(next(explore(part,TopAbs_FACE)))
        s=B.Surface_s(face)
        lo,hi,a,b=s.Bounds()
        s.IncreaseDegree(3,3)
        x=np.linspace(lo,hi,29)
        for u in x[1:-1]:
            s.InsertUKnot(u,3,1.e-12)
        for v in np.linspace(a,b,29)[1:-1]:
            s.InsertVKnot(v,3,1.e-12)
        g=x.copy()
        g[1:-1:2]+=.25*(x[1]-x[0])
        p=np.array([[s.Pole(i+1,j+1).Coord() for j in range(s.NbVPoles())]
                    for i in range(s.NbUPoles())])
        u=knots(s.UKnotSequence())
        v=knots(s.VKnotSequence())
        z=dict(u=np.interp(u,x,g),v=v,g=g,h=np.unique(v),p=p,k=3,l=3,err=0.)
        cc.apply(face,s,z)
        ready=B.Surface_s(face)
        self.assertLess(cc.optimize(face,ready,None),.0009)
        self.assertLess(B.Surface_s(face).NbUPoles(),40)
        self.assertEqual(native_graph(part),encoded)
        self.assertTrue(BRepCheck_Analyzer(part).IsValid())

    def test_recover_after_import(self):
        from collections import Counter
        from compact_step import retry_contact
        from step_export import InvalidImportedFaces
        from unittest.mock import patch
        graph=([1]*5,Counter({(0,1):1,(1,2):1,(3,4):1}),Counter())
        calls=[]
        def trial(shape,preserve,inspect,ordinary):
            calls.append((shape,set(preserve),set(ordinary)))
            inspect(shape,graph)
            if len(calls)==1:
                raise InvalidImportedFaces({0})
        with patch('exchange_checks.unresolved_readback',side_effect=[{4},set()]):
            retry_contact(1,lambda:2,trial,graph,graph)
        self.assertEqual(calls,[(1,set(),set()),(2,set(),{0,1,3,4})])

    def test_unresolved_import_stops_export(self):
        from collections import Counter
        from compact_step import retry_contact
        from step_export import InvalidImportedFaces
        graph=([1,1],Counter({(0,1):1}),Counter())
        def trial(*args):
            raise InvalidImportedFaces({1})
        with self.assertRaisesRegex(ValueError,'after local restoration'):
            retry_contact(1,lambda:2,trial,graph,graph)
        def failure(*args):
            raise ValueError('transfer failed')
        with self.assertRaisesRegex(ValueError,'transfer failed'):
            retry_contact(1,lambda:2,failure,graph,graph)
