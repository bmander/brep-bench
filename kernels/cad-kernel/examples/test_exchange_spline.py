"""Tests for analytical sweep exchange. Build the two release examples first."""
import os
from pathlib import Path
import tempfile
import unittest
import numpy as np
from scipy.interpolate import BSpline
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
import exchange_spline as fit
import compact_step


@unittest.skipUnless(hasattr(fit.KERNEL,'trim_blossom'),'build trim_kernel')
class ExchangeSpline(unittest.TestCase):
    def test_refined_basis(self):
        knots=np.array([-2.,-2.,-2.,-.5,.2,.2,5.,5.,5.])
        breaks=np.array([-2.,-1.,-.5,.1,.2,1.,5.])
        controls=np.arange(6.)**2
        rows=(fit.basis(knots,2,breaks,4)@controls).reshape(-1,5)
        for step in np.linspace(0.,1.,13):
            value=rows
            for _ in range(4):
                value=(1-step)*value[:,:-1]+step*value[:,1:]
            expected=BSpline(knots,controls,2)(breaks[:-1]+step*np.diff(breaks))
            np.testing.assert_allclose(value[:,0],expected,atol=1.e-12)
        with self.assertRaises(ValueError):
            fit.basis(knots,2,[-2.,5.],2)

    def test_holed_region(self):
        loops=[]
        for a,b in [(0.,10.),(2.,8.)]:
            points=np.array([(a,a),(a,b),(b,b),(b,a)])
            for p,q in zip(points,np.roll(points,1,axis=0)):
                loops.append([np.minimum(p,q),np.maximum(p,q),p,q])
        grid=np.arange(-1.,12.)
        mask=fit.winding(grid,grid,np.array(loops))
        self.assertFalse(mask[5,5])
        self.assertTrue(mask[3,5])
        self.assertTrue(mask[1,5])
        self.assertTrue(mask[10,10])

    def test_budget(self):
        t=np.r_[0.,0.,0.,.1,.5,.7,.8,1.,1.,1.]
        a=(t[1:-2]+t[2:-1])*.5
        x,y=np.meshgrid(a,a,indexing='ij')
        p=np.stack((x,y,x*y),axis=2)
        src=dict(p=p,u=t,v=t,k=2,l=2)
        z=fit.simplify(**src,boxes=[])
        self.assertEqual(z['p'].shape,(3,3,3))
        m=np.ones((5,5),np.uint8)
        self.assertLess(fit.audit(src,z,np.unique(t),np.unique(t),m),1.e-10)
        z['p'][0,0,0]+=.002
        self.assertGreater(fit.audit(src,z,np.unique(t),np.unique(t),m),.001)

    def test_round_trip(self):
        target=Path(os.environ.get('CARGO_TARGET_DIR',Path(__file__).resolve().parents[1]/'target'))
        if not (target/'release/examples/compact_points').is_file():
            self.skipTest('build compact_points')
        with tempfile.TemporaryDirectory() as d:
            compact_step.export(BRepPrimAPI_MakeBox(1.,2.,3.).Shape(),Path(d)/'box.step')

    def test_interior_quantization_preserves_boundary(self):
        n=20
        t=np.r_[0.,np.linspace(0.,1.,n),1.]
        u,v=np.meshgrid(t[1:-1],t[1:-1],indexing='ij')
        src=dict(u=t,v=t,k=1,l=1,p=np.stack((u,v,u*v),axis=2))
        pts=np.array([[.2,.2],[.8,.2],[.8,.8],[.2,.8]])
        q=np.roll(pts,1,axis=0)
        boxes=np.stack((np.minimum(pts,q),np.maximum(pts,q),pts,q),axis=1)
        z=fit.local_fit(**src,boxes=boxes)
        grid=fit.split(t)
        mask=fit.winding(grid,grid,boxes)
        edge=fit.winding(grid,grid,boxes,boundary=True)
        self.assertLess(fit.audit(src,z,grid,grid,edge),1.e-10)
        self.assertLess(fit.audit(src,z,grid,grid,mask),.0008)
        self.assertGreater(fit.audit(src,z,grid,grid,mask),0.)

    def test_void_graph_before_healing(self):
        from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
        from OCP.STEPControl import STEPControl_Reader
        from OCP.gp import gp_Pnt
        from exchange_checks import native_graph,step_graph
        from step_export import write_step
        outer=BRepPrimAPI_MakeBox(4.,4.,4.).Shape()
        inner=BRepPrimAPI_MakeBox(gp_Pnt(1.,1.,1.),1.,1.,1.).Shape()
        hollow=BRepAlgoAPI_Cut(outer,inner).Shape()
        with tempfile.TemporaryDirectory() as d:
            dest=Path(d)/'hollow.step'
            write_step(hollow,dest)
            r=STEPControl_Reader()
            r.ReadFile(str(dest))
            raw=step_graph(r.StepModel())
            self.assertEqual(len(raw[0]),12)
            self.assertEqual(raw,native_graph(hollow)[:2])

    def test_parallel_edge_and_degenerate_changes(self):
        from collections import Counter
        from exchange_checks import changed_faces, neighboring_faces
        baseline=([1,1,1],Counter({(0,1):2,(1,2):1}),Counter({0:1}))
        trial=([1,1,1],Counter({(0,1):1,(1,2):1}),Counter({0:1,2:1}))
        self.assertEqual(changed_faces(baseline,trial),{0,1,2})
        self.assertEqual(changed_faces(baseline,baseline),set())
        self.assertEqual(neighboring_faces(baseline,{0}),{0,1})
        self.assertEqual(neighboring_faces(baseline,{1}),{0,1,2})

    def test_reject_wrong_encoded_adjacency(self):
        from collections import Counter
        from step_export import validate,write_step
        from exchange_checks import native_graph
        a=BRepPrimAPI_MakeBox(1.,2.,3.).Shape()
        encoded=native_graph(a)
        encoded[1][(0,0)]+=1
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'box.step'
            write_step(a,path)
            with self.assertRaisesRegex(ValueError,'adjacency'):
                validate(path,6,Counter({1:6}),Counter({2:12}),[1],encoded=encoded)

    def test_dense_spline_solid(self):
        from OCP.BRep import BRep_Tool
        from OCP.BRepBuilderAPI import BRepBuilderAPI_NurbsConvert
        from OCP.TopoDS import TopoDS
        from sweep_solid import explore,TopAbs_FACE
        from exchange_checks import native_graph
        source=BRepPrimAPI_MakeBox(1.,2.,3.).Shape()
        part=BRepBuilderAPI_NurbsConvert(source).Shape()
        f=TopoDS.Face_s(next(explore(part,TopAbs_FACE)))
        s=BRep_Tool.Surface_s(f)
        self.assertFalse(s.IsURational() or s.IsVRational())
        u0,u1,v0,v1=s.Bounds()
        for u in np.linspace(u0,u1,12)[1:-1]:
            s.InsertUKnot(u,1,1.e-12)
        for v in np.linspace(v0,v1,12)[1:-1]:
            s.InsertVKnot(v,1,1.e-12)
        self.assertGreater(s.NbUPoles()*s.NbVPoles(),60)
        original=native_graph(part)
        compact_step.simplify_part(part)
        self.assertEqual(native_graph(part),original)
        new=BRep_Tool.Surface_s(f)
        self.assertEqual(new.NbUPoles()*new.NbVPoles(),4)
        self.assertLess(s.Value(u0,v1).Distance(new.Value(u0,v1)),1.e-9)

    def test_no_unverified_singletons(self):
        from collections import Counter
        from exchange_checks import check_extra_uses,native_graph
        box=BRepPrimAPI_MakeBox(1.,2.,3.).Shape()
        original=native_graph(box)
        self.assertTrue(check_extra_uses(box,original,original))
        proposed=(original[0],original[1]+Counter({(0,):1}),Counter({0:1}))
        self.assertFalse(check_extra_uses(box,original,proposed))
        self.assertFalse(check_extra_uses(box,proposed,original))
