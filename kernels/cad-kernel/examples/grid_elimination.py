"""Remove whole tensor rows and columns using local inverse insertion."""
import ctypes as ct

import numpy as np
from scipy.ndimage import distance_transform_edt
from scipy.sparse import csr_matrix

from tangent_transport import domain,compare
from tensor_reduction import incidence
from trim_sampling import KERNEL


def sweep(t,k,p,box):
    """One pass over disjoint windows. No geometric acceptance here."""
    t,p,box=[np.require(a,dtype=np.float64,requirements=['C','A']) for a in (t,p,box)]
    if (not isinstance(k,(int,np.integer)) or not 1<=k<=12 or p.ndim!=3
            or p.shape[2]!=3 or box.shape!=p.shape[:2] or t.shape!=(len(p)+k+1,)):
        raise ValueError('invalid knot elimination input')
    drop=np.zeros(t.size,dtype=np.uint8)
    out=np.empty_like(p)
    fn=KERNEL.trim_eliminate
    fn.argtypes=[ct.c_size_t]*3+[ct.c_void_p]*5
    fn.restype=ct.c_bool
    if not fn(*box.shape,k,*(s.ctypes.data for s in (t,p,box,drop,out))):
        raise ValueError('invalid knots, controls or allowances')
    return t[drop==0],out[:len(p)-int(drop.sum())]


def occupancy(z,grid):
    x,y,live,rim=grid
    a=incidence(z['u'],z['k'],x)
    b=incidence(z['v'],z['l'],y)
    return tuple((a.T@csr_matrix(mask)@b).toarray() for mask in [live,rim])


def propose(src,grid,inner,edge,scale,*,periodic=False):
    fit=src.copy()
    for axis in 'uv':
        k=src['k' if axis=='u' else 'l']
        for _ in range(2*k+2):
            used,fixed=occupancy(fit,grid)
            box=np.where(fixed,edge*scale,np.where(used,inner*scale,.1))
            if periodic:
                box[[0,-1]]=0.
            p=fit['p']
            if axis=='v':box,p=box.T,p.transpose(1,0,2)
            t,q=sweep(fit[axis],k,p,box)
            if len(q)==len(p):break
            fit[axis]=t
            fit['p']=q if axis=='u' else q.transpose(1,0,2)
    return fit


def finish(fit,grid,inner,edge,*,periodic=False):
    p=fit['p'].copy()
    used,fixed=occupancy(fit,grid)
    if periodic:
        used[[0,-1]]=fixed[[0,-1]]=True
    if not used.any():raise ValueError('empty parameter region')
    for mask,e in [(fixed,edge),(used&~fixed,inner)]:
        p[mask]=np.round(p[mask],int(np.ceil(-np.log10(.35*e))))
    if not used.all():
        nearest=distance_transform_edt(~used,return_distances=False,return_indices=True)
        p[~used]=p[tuple(nearest[:,~used])]
    return dict(fit,p=p)


def restrict_grid(src, boxes, periodic=False):
    """Remove whole exterior strips only, retaining the original end
    polynomial wherever a pcurve extrapolates past the source grid."""
    from rim_bands import segment
    x,y,live,_=domain(src,boxes,periodic)
    if not live.any():raise ValueError('empty trim')
    z=src.copy()
    for axis,k,active in [('u',src['k'],live.any(1)),('v',src['l'],live.any(0))]:
        if periodic and axis=='u':continue
        a,b=np.flatnonzero(active)[[0,-1]]//2
        grid=np.unique(z[axis])
        if a==0 and b+2==len(grid):continue
        p=z['p'] if axis=='u' else z['p'].transpose(1,0,2)
        t,q=segment(z[axis],k,p,grid[a],grid[b+1])
        z[axis]=t
        z['p']=q if axis=='u' else q.transpose(1,0,2)
    return z


def candidate(src,boxes,inner,edge,*,periodic=False):
    """Generate smaller nets. Verify again after serialization."""
    if not (0<edge<=inner<np.inf):raise ValueError('invalid budget')
    z=restrict_grid(src,boxes,periodic)
    g=domain(z,boxes,periodic)
    for scale in [.35,.09,0.]:
        q=propose(z,g,inner,edge,scale,periodic=periodic) if scale else z
        if q['p'].size>=src['p'].size:break
        if periodic and not np.array_equal(q['p'][0],q['p'][-1]):continue
        for test in (q,finish(q,g,inner,edge,periodic=periodic)):
            if periodic and not np.array_equal(test['p'][0],test['p'][-1]):continue
            err,_,lim=compare(z,test,boxes,inner,edge,periodic=periodic,transport=False)
            if np.all(err<=lim):
                yield test,float(err.max()),float(err[g[3]].max(initial=0.))
        if scale and np.all(err<=lim):break
