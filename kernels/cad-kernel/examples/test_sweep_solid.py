"""Exercise containment and orientation on known exact solids."""
import unittest

import numpy as np

from OCP.BRep import BRep_Builder
from OCP.BRepGProp import BRepGProp
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.GProp import GProp_GProps
from OCP.TopAbs import TopAbs_FACE, TopAbs_SHELL
from OCP.TopoDS import TopoDS_Compound, TopoDS_Shell
from OCP.gp import gp_Pnt

from sweep_solid import ShellRays, assemble, explore, solid_structure
from trim_panels import crosses_trim


def box(x,length):
    part = BRepPrimAPI_MakeBox(gp_Pnt(x,x,x),length,length,length).Shape()
    return next(explore(part,TopAbs_SHELL))


class SolidAssembly(unittest.TestCase):
    def test_opposite_exits(self):
        rays = ShellRays(box(0,2))
        self.assertTrue(rays.inside(np.array([1.,1.,1.])))
        self.assertFalse(rays.inside(np.array([0.,1.,1.])))
        self.assertFalse(rays.inside(np.array([-1.,1.,1.])))
        self.assertFalse(ShellRays(box(0,2).Reversed()).inside(np.ones(3)))

    def test_concave_shell(self):
        # A torus contains its tube centerline but excludes the origin,
        # even though lines through the hole can hit it in both directions.
        from OCP.BRepPrimAPI import BRepPrimAPI_MakeTorus
        part = BRepPrimAPI_MakeTorus(3.,1.).Shape()
        rays = ShellRays(next(explore(part,TopAbs_SHELL)))
        self.assertFalse(rays.inside(np.zeros(3)))
        self.assertTrue(rays.inside(np.array([3.,0.,0.])))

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


class PinchCuts(unittest.TestCase):
    def test_rejects_only_transverse_interior_crossings(self):
        first,last = np.array([0.,0.]),np.array([2.,0.])
        def crosses(points):
            return crosses_trim(first,last,[(None,np.arange(len(points)),np.array(points))])
        self.assertTrue(crosses([[1.,1.],[1.,-1.]]))
        self.assertTrue(crosses([[1.,2.],[.8,1.],[.9,-1.],[1.,-2.]]))
        self.assertFalse(crosses([[3.,1.],[3.,-1.]]))
        self.assertFalse(crosses([[0.,0.],[1.,1.]]))
        self.assertFalse(crosses([[1.,0.],[2.,0.]]))
        self.assertFalse(crosses([[0.,1.],[0.,-1.]]))
        # Both middle stations project inside. The cubic overshoots
        # the end of the cut before crossing the infinite line.
        self.assertFalse(crosses([[-12.,2.],[1.,1.],[1.,-1.],[-12.,-2.]]))


if __name__=='__main__':
    unittest.main()
