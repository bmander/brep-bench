"""Independent polynomial chart experiments."""
import unittest
import numpy as np
from contact_complexity import cloud,decompose,graph_atlas,obstructions
from trim_sampling import KERNEL


def grid(n):
    axis=2*(np.arange(n)+.5)/n-1
    x,y=np.meshgrid(axis,axis)
    return np.stack((x,y,.03*(x*x+y*y)),axis=-1)


class ContactComplexity(unittest.TestCase):
    @unittest.skipUnless(hasattr(KERNEL,'trim_witnesses'),'build the release trim kernel')
    def test_disjoint_obstructions(self):
        samples=grid(49)
        self.assertEqual(len(obstructions(KERNEL,samples,2)),0)
        samples[0,[5,20,41],2]+=.04
        result=obstructions(KERNEL,samples,2)
        self.assertGreaterEqual(len(result),3)
        self.assertTrue((result[:-1,1]<=result[1:,0]).all())
        samples[0]=np.nan
        self.assertEqual(len(obstructions(KERNEL,samples,2)),0)

    def test_polynomial(self):
        train=grid(21)
        check=grid(18)
        for graph in (False,True):
            patches,residual=decompose(train,check,graph=graph,degree=2)
            self.assertEqual(len(patches),1)
            self.assertLess(residual.max(),1.e-12)

    def test_physical_split_holdout_is_independent(self):
        train,test=map(lambda n:cloud(grid(n))[1],(21,18))
        train=np.vstack((train,train+[5.,0.,.9]))
        test=np.vstack((test,test+[5.,0.,.9]))
        patches,err=graph_atlas(train,test,degree=2)
        self.assertGreater(len(patches),1)
        self.assertLess(err.max(),1.e-11)
        test[12,2]+=1.
        other,err=graph_atlas(train,test,degree=2)
        self.assertEqual(len(other),len(patches))
        self.assertGreater(err[12],.1)
        with self.assertRaises(ValueError):
            graph_atlas(train*np.nan,test)

    def test_uv_assignment_separates_overlapping_sheets(self):
        u,p=cloud(grid(21))
        p[:,2]=0.
        u=np.vstack((u,u+[2.,0.]))
        p=np.vstack((p,p+[0.,0.,.05]))
        tree=[]
        patches,e=graph_atlas(p,p,domains=(u,u),degree=2,tree=tree)
        self.assertGreaterEqual(len(patches),2)
        self.assertEqual(tree[0][0],'uv')
        self.assertEqual([r[1] for r in tree if r[0]=="leaf"],list(range(len(patches))))
        self.assertLess(e.max(),1.e-11)
