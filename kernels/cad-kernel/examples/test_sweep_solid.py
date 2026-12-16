"""Exercise containment and orientation on known exact solids."""
import unittest

from OCP.BRep import BRep_Builder
from OCP.BRepGProp import BRepGProp
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.GProp import GProp_GProps
from OCP.TopAbs import TopAbs_FACE, TopAbs_SHELL
from OCP.TopoDS import TopoDS_Compound, TopoDS_Shell
from OCP.gp import gp_Pnt

from sweep_solid import assemble, explore, solid_structure


def box(x,length):
    part = BRepPrimAPI_MakeBox(gp_Pnt(x,x,x),length,length,length).Shape()
    return next(explore(part,TopAbs_SHELL))


class SolidAssembly(unittest.TestCase):
    def test_nested_shells_and_separate_component(self):
        builder = BRep_Builder()
        shells = TopoDS_Compound()
        builder.MakeCompound(shells)
        for i,(x,w) in enumerate([(2,6),(0,10),(11,1),(3,4),(1,8)]):
            shell = box(x,w)
            builder.Add(shells,shell.Reversed() if i%3 else shell)
        part = assemble(shells)
        self.assertEqual(solid_structure(part),[1,2,2])
        props = GProp_GProps()
        BRepGProp.VolumeProperties_s(part,props,True)
        self.assertAlmostEqual(props.Mass(),10**3-8**3+6**3-4**3+1)

    def test_rejects_missing_face(self):
        builder = BRep_Builder()
        shell = TopoDS_Shell()
        builder.MakeShell(shell)
        for face in list(explore(box(0,1),TopAbs_FACE))[1:]:
            builder.Add(shell,face)
        with self.assertRaisesRegex(ValueError,'incomplete'):
            assemble(shell)

    def test_rejects_conflicting_witnesses(self):
        builder = BRep_Builder()
        shells = TopoDS_Compound()
        builder.MakeCompound(shells)
        for x in (0.,1.):
            builder.Add(shells,box(x,2.))
        with self.assertRaises(ValueError):
            assemble(shells)


if __name__=='__main__':
    unittest.main()
