import unittest
import numpy as np
import adaptive_spans as ad
from test_transverse_shear import rectangle


def grid(x,d):
    t=np.repeat(x,[d+1]+[d]*(len(x)-2)+[d+1])
    return t,np.convolve(t[1:-1],np.ones(d)/d,'valid')


@unittest.skipUnless(hasattr(ad.ex.KERNEL,'trim_continuity'),'build trim_kernel')
class AdaptiveSpans(unittest.TestCase):
    def test_piecewise_planar_fold(self):
        u,a=grid(np.array([0.,.01,.3,.4,.75,1.]),4)
        v,b=grid(np.linspace(0.,1.,8),3)
        x,y=np.meshgrid(a,b,indexing='ij')
        src=dict(u=u,v=v,k=4,l=3,p=np.stack([x,y,abs(x-.4)],axis=-1))
        box=rectangle(0.,1.,0.,1.)
        z=ad.audit(src,ad.propose(src,box),box)
        self.assertEqual(np.count_nonzero(z['u']==.4),4)
        self.assertLess(z['p'].size,src['p'].size//4)
        self.assertLess(z['bound'],1.e-10)
        z['p'][0,0,2]+=.01
        self.assertGreater(ad.audit(src,z,box)['err'],.009)

    def test_smooth_join_and_unequal_widths(self):
        grid=np.array([0.,.1,1.])
        x=ad.ex.split(grid)
        p=np.stack((x[:-1],x[1:]),axis=1).ravel()
        y=np.column_stack((p,p,3*p))
        eps=np.ones((4,1))*1.e-6
        self.assertLess(ad.continuity(grid,1,y,eps).max(),1.e-8)
        y[5,1]+=.05
        self.assertEqual(ad.required(ad.continuity(grid,1,y,eps),1)[0],1)
        eps[2]=0
        self.assertEqual(ad.continuity(grid,1,y,eps).max(),0)
        with self.assertRaises(ValueError):
            ad.continuity(grid[::-1],1,y,eps)

    def test_partial_support_does_not_create_remote_poles(self):
        # The trim grazes a corner of a span. The remaining tensor
        # coefficients are weakly constrained by that sliver.
        u,a=grid(np.linspace(0.,1.,18),5)
        x,y=np.meshgrid(a,a,indexing='ij')
        p=np.stack([x,y,.05*np.sin(3*x)*y],axis=-1)
        src=dict(u=u,v=u,k=5,l=5,p=p)
        box=rectangle(.023,.50000001,.009,.559)
        z=ad.audit(src,ad.propose(src,box),box)
        self.assertLess(z['bound'],.0009)
        self.assertLess(z['err'],1.e-5)
        self.assertLess(np.max(abs(z['p'])),1.2)
        z['p'][0,0,1]=1000.
        with self.assertRaisesRegex(ValueError,'unstable extension'):
            ad.audit(src,z,rectangle(0.,1.,0.,1.))

    def test_obstruction_order(self):
        scores=np.array([[0.,0.,0.],[1.01,0.,1.2],[.1,1.1,.3],[.4,.4,2.]])
        np.testing.assert_array_equal(ad.required(scores,3),[0,3,2,1])

    def test_solid(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        import os
        from OCP.BRepBuilderAPI import BRepBuilderAPI_NurbsConvert
        from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
        from OCP.BinTools import BinTools
        from compact_step import TopoDS,B
        from step_export import write_snapshot
        from sweep_solid import explore,TopAbs_FACE
        from OCP.STEPControl import STEPControl_Reader
        from OCP.BRepCheck import BRepCheck_Analyzer
        part=BRepBuilderAPI_NurbsConvert(BRepPrimAPI_MakeBox(2.,3.,4.).Shape()).Shape()
        f=TopoDS.Face_s(next(explore(part,TopAbs_FACE)))
        s=B.Surface_s(f)
        a,b,c,d=s.Bounds()
        s.IncreaseDegree(3,3)
        for t in np.linspace(a,b,50)[1:-1]:s.InsertUKnot(t,3,1.e-12)
        for t in np.linspace(c,d,50)[1:-1]:s.InsertVKnot(t,3,1.e-12)
        pair=ad.alternative(f,s,None)
        self.assertEqual(pair[0]['p'].shape,(4,4,3))
        self.assertEqual(s.NbUPoles(),148)
        target=Path(os.environ.get('CARGO_TARGET_DIR',Path(__file__).resolve().parents[1]/'target'))
        if not (target/'release/examples/compact_points').exists():
            self.skipTest('build compact_points')
        with TemporaryDirectory() as td,patch.dict(os.environ,{'BENCHY_ADAPTIVE_STEP':'1'}):
            src=Path(td)/'ref.brep'
            dst=Path(td)/'compact.step'
            self.assertTrue(BinTools.Write_s(part,str(src)))
            write_snapshot(src,dst)
            reader=STEPControl_Reader()
            reader.ReadFile(str(dst))
            self.assertTrue(reader.TransferRoots())
            self.assertTrue(BRepCheck_Analyzer(reader.OneShape()).IsValid())
