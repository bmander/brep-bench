import unittest
import numpy as np
from scipy.interpolate import BSpline,make_interp_spline
import transverse_shear as ts
from contact_coordinate import transport


def rectangle(a,b,c,d):
    xy=np.array([(a,c),(b,c),(b,d),(a,d)])
    end=np.roll(xy,-1,axis=0)
    return np.stack([np.minimum(xy,end),np.maximum(xy,end),xy,end],axis=1)


@unittest.skipUnless(hasattr(ts.ex.KERNEL,'trim_ridge'),'build trim_kernel')
class Transverse(unittest.TestCase):
    def test_trim_turns_back(self):
        t=np.array([0.,.3,.55,1.])
        g=np.array([0.,.31,-.2,0.])
        p=np.array([[0.,0.],[1.5,.25],[0.,1.]])
        knots=np.repeat([0.,1.],3)
        sample=np.linspace(0.,1.,1001)
        uv=BSpline(knots,p,2)(sample)
        for i in (0,1):
            maps=[(t,g),(t[[0,-1]],t[[0,-1]])]
            orient=1-2*i
            x,q=transport(knots,p[:,::orient],2,maps[::orient],shear_axis=i)
            after=BSpline(x,q[:,::orient],2)(sample)
            np.testing.assert_allclose(ts.shear(t,g,after,True),uv,atol=2.e-13)

    def test_moving_ridge(self):
        t=np.array([0.,.35,.6,1.])
        g=np.array([.25,.62,.45,.75])
        a=ts.refine(t,6)
        b=np.linspace(0.,1.,21)
        x,y=np.meshgrid(a,b,indexing='ij')
        p=np.stack([x,y,(y-np.interp(x,t,g))**2],axis=-1)
        u,v=ts.knots(t,2),ts.knots(b[::2],2)
        pc=make_interp_spline(a,p,k=2,t=u).c
        q=make_interp_spline(b,pc.transpose(1,0,2),k=2,t=v).c.transpose(1,0,2)
        obj=ts.Sections(dict(p=q,u=u,v=v,k=2,l=2),rectangle(0.,1.,0.,1.))
        chart=(t,g,np.array([-.75,.75]))
        net=obj.interpolate(chart,2)
        self.assertLess(net['p'].size,q.size)
        self.assertLess(obj.bound(chart,net)[1],1.e-10)
        changed=net['u'].copy()
        changed[changed==t[1]]+=.01
        shifted=dict(net,u=changed)
        self.assertGreater(obj.bound(chart,shifted)[1],.001)
        with self.assertRaises(ValueError):
            obj.bound((t,g,np.array([-.5,.5])),net)
        net['p'][1,1,1]+=.05
        self.assertGreater(obj.bound(chart,net)[1],.001)
        self.assertTrue(np.isfinite(obj.ridge(t)).all())

    def test_obstruction(self):
        x=np.arange(7,dtype=float)
        p=np.stack([x,x**5,(-1.)**x*.002],axis=-1)[None]
        self.assertAlmostEqual(ts.defects(p)[0],.002)
        p[0,-1,1]=np.nan
        self.assertTrue(np.isinf(ts.defects(p)[0]))

    def test_solid_round_trip(self):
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
        for axis,face in zip(range(2),explore(part,TopAbs_FACE)):
            f=TopoDS.Face_s(face)
            s=B.Surface_s(f)
            u,v=knots(s.UKnotSequence()),knots(s.VKnotSequence())
            p=np.array([[s.Pole(i+1,j+1).Coord() for j in range(s.NbVPoles())]
                        for i in range(s.NbUPoles())])
            obj=ts.Sections(dict(u=u,v=v,p=p,k=1,l=1),rectangle(*s.Bounds()),axis)
            a,b=obj.x
            c,d=obj.y
            chart=(np.linspace(a,b,4),np.array([0.,.25,-.125,0.]),np.array([c-.25,d+.125]))
            net=obj.interpolate(chart,1)
            self.assertLess(obj.bound(chart,net)[1],1.e-10)
            self.assertGreater(obj.install(f,chart,net,1.e-6),0)
        self.assertTrue(BRepCheck_Analyzer(part).IsValid())
        self.assertEqual(native_graph(part),encoded)
        with TemporaryDirectory() as td:
            dest=Path(td)/'shear.step'
            write_step(part,dest)
            self.assertEqual(validate(dest,6,*topology_counts(part),solid_structure(part),
                                      encoded=encoded,max_tolerance=.001),encoded)
