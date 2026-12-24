"""Regression tests for trim-aware band partitioning and exchange."""
from itertools import product
import unittest

import numpy as np
from OCP.BRepBuilderAPI import BRepBuilderAPI_NurbsConvert
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.BRep import BRep_Tool as B
from OCP.TopoDS import TopoDS

import exchange_spline as fit
from patch_partition import bands, install, reduce_tiles
from sweep_solid import explore, topology_counts, TopAbs_FACE


@unittest.skipUnless(hasattr(fit.KERNEL,'trim_partition'),'rebuild trim_kernel')
class PatchPartition(unittest.TestCase):
    def test_exhaustive(self):
        # Compare the Rust recurrence with every legal cut set, including
        # empty rows, different multiplicities and forbidden cuts.
        rng=np.random.default_rng(29)
        for n in range(1,9):
            for _ in range(8):
                mask=rng.random((n,6))<.18
                rows=rng.integers(1,7,n)
                cols=rng.integers(1,7,6)
                allowed=rng.random(n)<.6
                charge=int(rng.integers(1,22))
                def cost(ids):
                    total=0
                    for a,b in zip([0]+ids,ids+[n]):
                        used=np.flatnonzero(mask[a:b].any(axis=0))
                        width=1+sum(cols[used[0]:used[-1]+1]) if len(used) else 0
                        total+=charge+(1+sum(rows[a:b]))*width
                    return total
                options=np.flatnonzero(allowed[:-1])+1
                scores=[cost([i for i,t in zip(options,flags) if t])
                        for flags in product([0,1],repeat=len(options))]
                price,cuts=bands(mask,rows,cols,charge,allowed)
                self.assertTrue(set(cuts)<=set(options))
                self.assertEqual(price,cost(cuts))
                self.assertEqual(price,min(scores))

    def test_extrapolated_rim(self):
        grid=np.array([0.,.5,1.])
        box=np.array([[[1.01,.1],[1.1,.2],[1.01,.1],[1.1,.2]]])
        self.assertTrue(fit.winding(grid,grid,box,boundary=True)[1,0])
        self.assertTrue(fit.cells(grid,grid,box)[1,0])
        self.assertAlmostEqual(fit.extension(grid,3,box[:,:,0])[1],1.4**3)
        # A nearly acceptable unit-square approximation is unsafe outside.
        t=np.array([0.,0.,1.,1.])
        src=dict(u=t,v=t,k=1,l=1,p=np.zeros((2,2,3)))
        dst=dict(src,p=src['p']+.0005)
        domain=np.array([0.,1.])
        mask=np.ones((1,1),np.uint8)
        self.assertLess(fit.audit(src,dst,domain,domain,mask),.0009)
        self.assertGreater(fit.audit(src,dst,domain,domain,mask,box),.001)

    def test_tile_degree(self):
        grid=np.array([0.,.2,.6,1.])
        t=np.repeat(grid,[9,8,8,9])
        greville=np.convolve(t,np.ones(8)/8,'valid')[1:-1]
        x,y=np.meshgrid(greville,greville,indexing='ij')
        src=dict(u=t,v=t,k=8,l=8,p=np.stack([x,y,x*y],axis=2))
        box=np.array([[[0.,0.],[1.,1.],[0.,0.],[1.,1.]]])
        z,bound=reduce_tiles(src,box,x.size)
        self.assertEqual((z['k'],z['l']),(4,4))
        self.assertLess(bound,1.e-12)
        self.assertIsNone(reduce_tiles(src,box,10))

    def test_sewn_solid(self):
        for axis in (0,1):
            box=BRepBuilderAPI_NurbsConvert(BRepPrimAPI_MakeBox(1.,2.,3.).Shape()).Shape()
            face=TopoDS.Face_s(next(explore(box,TopAbs_FACE)))
            lo,hi=B.Surface_s(face).Bounds()[2*axis:2*axis+2]
            result,children=install(box,face,axis,[(lo+hi)/2])
            self.assertEqual(len(children),2)
            self.assertEqual(topology_counts(result),({1:7},{2:15}))
            self.assertTrue(BRepCheck_Analyzer(result).IsValid())

    def test_partitioned_exchange(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory
        import os
        from unittest.mock import patch
        from OCP.BinTools import BinTools
        from step_export import write_snapshot
        from compact_step import boxes
        target=Path(os.environ.get('CARGO_TARGET_DIR',Path(__file__).resolve().parents[1]/'target'))
        if not (target/'release/examples/compact_points').is_file():
            self.skipTest('build compact_points')
        box=BRepBuilderAPI_NurbsConvert(BRepPrimAPI_MakeBox(1.,2.,3.).Shape()).Shape()
        f=TopoDS.Face_s(next(explore(box,TopAbs_FACE)))
        lo,hi,_,_=B.Surface_s(f).Bounds()
        divided,children=install(box,f,0,[(lo+hi)/2])
        for child in children:
            self.assertIsNotNone(boxes(child,True))
        for contact in ('0','1'):
            env={'BENCHY_PATCH_STEP':'1','BENCHY_CONTACT_STEP':contact}
            with TemporaryDirectory() as tmp,patch.dict(os.environ,env):
                src=Path(tmp)/'split.brep'
                dst=Path(tmp)/'readback.step'
                self.assertTrue(BinTools.Write_s(divided,str(src)))
                write_snapshot(str(src),str(dst))
                self.assertTrue(dst.is_file())
