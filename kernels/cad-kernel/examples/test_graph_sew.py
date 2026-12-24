"""Identity sewing and complete-span rejection on a synthetic graph."""
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
import numpy as np
from OCP.BRep import BRep_Tool as B
from OCP.BRepBuilderAPI import BRepBuilderAPI_NurbsConvert
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.TopoDS import TopoDS
from OCP.STEPControl import STEPControl_Reader
from OCP.IFSelect import IFSelect_RetDone
from graph_sew import install,assemble
from step_export import write_step
from sweep_solid import explore,TopAbs_FACE,topology_counts
from trim_sampling import KERNEL


@unittest.skipUnless(hasattr(KERNEL,'trim_graph_bound'),'build the release trim kernel')
class GraphSew(unittest.TestCase):
    def setUp(self):
        self.part=BRepBuilderAPI_NurbsConvert(BRepPrimAPI_MakeBox(2.,3.,4.).Shape()).Shape()
        self.face=TopoDS.Face_s(next(iter(explore(self.part,TopAbs_FACE))))
        s=B.Surface_s(self.face)
        x,y,a,b=s.Bounds()
        origin=np.array(s.Value(x,a).Coord())
        u=(s.Value(y,a).Coord()-origin)/(y-x)
        v=(s.Value(x,b).Coord()-origin)/(b-a)
        patch=dict(origin=origin,frame=np.column_stack((u,v,np.cross(u,v))),
                   center=[0.,0.],scale=[1.,1.],degrees=[2,2],coefficients=np.zeros(9))
        self.model=dict(charts=[patch]*4,lo=[x,a],span=[y-x,b-a],
                        tree=[['uv',0,.5],['uv',1,.5],['leaf',0],['leaf',1],
                              ['uv',1,.5+1.e-15],['leaf',2],['leaf',3]])

    def test_sew_grid(self):
        result,stats=install(self.part,self.face,self.model,KERNEL,{})
        self.assertEqual(len(stats),4)
        self.assertEqual(topology_counts(result)[1],{2:20})
        self.assertTrue(BRepCheck_Analyzer(result).IsValid())
        with TemporaryDirectory() as tmp:
            path=Path(tmp)/'grid.step'
            write_step(result,path)
            r=STEPControl_Reader()
            self.assertEqual(r.ReadFile(str(path)),IFSelect_RetDone)
            self.assertTrue(r.TransferRoots())
            self.assertTrue(BRepCheck_Analyzer(r.OneShape()).IsValid())
            self.assertEqual(topology_counts(r.OneShape()),topology_counts(result))

    def test_bad_support(self):
        self.model['charts'][0]['coefficients'][0]=.015
        with self.assertRaisesRegex(ValueError,'edge error'):
            assemble(self.face,self.model,KERNEL)
