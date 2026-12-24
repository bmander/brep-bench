"""Trim-driven panel partition tests."""
from itertools import product
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

import numpy as np
from OCP.BRep import BRep_Tool as B
from OCP.BRepBuilderAPI import BRepBuilderAPI_NurbsConvert
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt

from compact_step import boxes,simplify_part
from exchange_checks import native_graph
from step_export import write_step,validate
from sweep_solid import explore,TopAbs_FACE,topology_counts,solid_structure
from trim_degrees import ex,layout,prepare,profile,source
from test_transverse_shear import rectangle


@unittest.skipUnless(hasattr(ex.KERNEL,'trim_degree_plan'),'build trim_kernel')
class TrimDegrees(unittest.TestCase):
    def test_compare_rounded_terminal_knots_on_full_trim(self):
        from trim_degrees import audit_readback
        def quadratic(a,b,scale):
            poles=np.zeros((3,2,3))
            poles[:,:,0]=np.array([a,(a+b)/2,b])[:,None]
            poles[:,:,1]=[0.,1.]
            poles[:,:,2]=scale*np.array([a*a,a*b,b*b])[:,None]
            return dict(k=2,l=1,p=poles,u=np.repeat([a,b],3),
                        v=np.array([0.,0.,1.,1.]))
        parent=quadratic(0.,1.,1.)
        box=rectangle(-.05,1.05,0.,1.)
        for factor in [1.,1.001]:
            child=quadratic(1.e-13,np.nextafter(1.,0.),factor)
            err,rim=audit_readback(parent,child,box)
            # The largest deviation occurs beyond the last common knot.
            for value in (err,rim):
                self.assertAlmostEqual(value,np.sqrt(3)*(factor-1)*1.05**2,places=12)

    def test_rejected_child_aborts_retries_on_same_topology(self):
        from compact_step import retry_contact
        from step_export import InvalidImportedFaces
        def reject(*args):
            raise InvalidImportedFaces({5})
        with self.assertRaises(InvalidImportedFaces):
            retry_contact(None,None,reject,None,None,{5:None})

    def test_failed_readback_removes_parent_cuts(self):
        from unittest.mock import patch
        from compact_step import degree_exchange
        from step_export import InvalidImportedFaces
        original=BRepPrimAPI_MakeBox(1.,2.,3.).Shape()
        attempts=[]
        def plan(private,*,exclude,parents):
            self.assertFalse(private.IsSame(original))
            parents.update({j:i for j,i in enumerate([2,2,4]) if i not in exclude})
            return private,dict(parents)
        def exchange(part,jobs):
            attempts.append(jobs)
            if jobs and 1 in jobs:
                raise InvalidImportedFaces({1})
            return part
        with patch('trim_degrees.prepare',plan):
            degree_exchange(original,exchange)
            self.assertEqual(attempts,[{0:2,1:2,2:4},{2:4}])
            def fail(part,jobs):
                if jobs:
                    raise ValueError('no localized reader defect')
                return part
            self.assertIs(degree_exchange(original,fail),original)

    def test_dynamic_program(self):
        rng=np.random.default_rng(785)
        for n in range(2,9):
            grid=rng.integers(2,8,(n,5,4))
            grid[:,:,1::2]=np.maximum(grid[:,:,::2],grid[:,:,1::2])
            grid[rng.random((n,5))<.4]=0
            grid[:,2]=[2,2,2,2]
            box=rectangle(0.,float(n),0.,5.)
            value,axis,bands=layout(grid,np.arange(n+1),box,0,23)
            def score(cuts):
                value=23*len(cuts)
                for i,j in zip([0]+cuts,cuts+[n]):
                    g=grid[i:j]
                    cols=np.nonzero(g[:,:,0])[1]
                    w=int(np.ptp(cols))+1
                    p,q=g[:,:,::2].max((0,1))
                    if i:
                        p,q=np.maximum([p,q],g[0,:,1::2].max(0))
                    if j<n:
                        p,q=np.maximum([p,q],g[-1,:,1::2].max(0))
                    spare=(j-i)*w-len(cols)
                    value+=(1+p*(j-i))*(1+q*w)-spare*p*q*7//8
                return value
            self.assertEqual(axis,0)
            self.assertEqual(value,score([b[0] for b in bands[1:]]))
            self.assertEqual(value,min(score([i+1 for i,v in enumerate(flags) if v])
                                       for flags in product([0,1],repeat=n-1)))

    def test_seam_both_sides(self):
        grid=np.full((10,8,4),2)
        grid[5:]=7
        b=rectangle(0.,10.,0.,8.)
        _,_,bands=layout(grid,np.arange(11.),b,0,1)
        self.assertEqual(bands,[(0,5,2,2),(5,10,7,7)])
        grid[4,:,1::2]=7
        _,_,bands=layout(grid,np.arange(11.),b,0,1)
        self.assertNotIn((0,5,2,2),bands)
        self.assertEqual(len(layout(grid,np.arange(11.),b,0,10000)[2]),1)

    def test_solid_with_local_detail(self):
        part=BRepBuilderAPI_NurbsConvert(BRepPrimAPI_MakeBox(2.,3.,4.).Shape()).Shape()
        face=TopoDS.Face_s(next(explore(part,TopAbs_FACE)))
        s=B.Surface_s(face)
        u,v,x,y=s.Bounds()
        s.IncreaseDegree(5,5)
        for t in np.linspace(u,v,17)[1:-1]:
            s.InsertUKnot(t,5,1.e-12)
        for t in np.linspace(x,y,13)[1:-1]:
            s.InsertVKnot(t,5,1.e-12)
        # Leave the entire boundary fixed. Only one half has high-order
        # transverse detail. Preserve a regular projection onto the plane.
        p=source(s)['p']
        normal=np.cross(p[-1,0]-p[0,0],p[0,-1]-p[0,0])
        normal/=np.linalg.norm(normal)
        for i in range(1,40):
            for j in range(1,60):
                s.SetPole(i+1,j+1,gp_Pnt(*(p[i,j]+.02*(-1)**(i+j)*normal)))
        self.assertTrue(BRepCheck_Analyzer(part).IsValid())
        grid=profile(source(s),boxes(face,True))
        self.assertEqual(grid[:8].max(),5)
        self.assertEqual(grid[8:].max(),2)
        from OCP.BinTools import BinTools
        from step_export import write_snapshot
        from unittest.mock import patch
        import os
        target=Path(os.environ.get('CARGO_TARGET_DIR',Path(__file__).resolve().parents[1]/'target'))
        if (target/'release/examples/compact_points').is_file():
            with TemporaryDirectory() as tmp,patch.dict(os.environ,{'BENCHY_TRIM_DEGREES':'1'}):
                src,dst=Path(tmp)/'detail.brep',Path(tmp)/'detail.step'
                self.assertTrue(BinTools.Write_s(part,str(src)))
                # Exercise the CLI route with a smaller threshold for this fixture.
                with patch('trim_degrees.prepare',lambda p,**kw:prepare(p,minimum=200,charge=40,**kw)):
                    write_snapshot(src,dst)
                self.assertTrue(dst.exists())
        segmented,jobs=prepare(part,minimum=200,charge=40)
        self.assertGreaterEqual(len(jobs),2)
        graph=native_graph(segmented)
        simplify_part(segmented,panels=jobs)
        self.assertEqual(native_graph(segmented),graph)
        self.assertEqual(set(topology_counts(segmented)[1]),{2})
        self.assertTrue(any(pair and pair[0]['k']==2 for pair in jobs.values()))
        with TemporaryDirectory() as temp:
            dst=Path(temp)/'regions.step'
            write_step(segmented,dst)
            wires,uses=topology_counts(segmented)
            self.assertEqual(validate(dst,sum(wires.values()),wires,uses,
                                      solid_structure(segmented),encoded=graph,
                                      max_tolerance=.001),graph)
