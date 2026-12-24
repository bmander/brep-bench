"""Simultaneous masked tensor fit at fixed chart coordinates.

Use independently proposed knot vectors. Their intersection can be much
smaller than either sequential fit. No proposal is accepted by the solve.
Check the rounded net against the dense reference, including trim cells.
"""
import ctypes as ct

import numpy as np
from scipy import sparse as sp
from scipy.interpolate import BSpline
from scipy.sparse.linalg import splu

import exchange_spline as ex
from grouped_fit import nodes
from grid_elimination import finish
from tangent_transport import compare, domain
from trim_sampling import KERNEL


def pairs(design, count, width):
    """Pairwise basis products summed over each group of count samples."""
    m, n = design.shape
    if (design.format != 'csr' or not 1 <= width <= 13 or n < width or
            m == 0 or count < 1 or m % count or
            not np.all(np.diff(design.indptr) == width)):
        raise ValueError('invalid strip design')
    idx = design.indices.reshape(m, width)
    if np.any(np.diff(idx, axis=1) != 1) or np.any(idx[:,0] < 0):
        raise ValueError('noncontiguous basis support')
    starts = np.require(idx[:,0], dtype=np.uintp, requirements=['C','A'])
    data = np.require(design.data, dtype=np.float64, requirements=['C','A'])
    codes = np.empty(m*width*width, dtype=np.uintp)
    val = np.empty(len(codes))
    fn = KERNEL.trim_gram_pairs
    fn.argtypes = [ct.c_size_t]*3 + [ct.c_void_p]*4
    fn.restype = ct.c_bool
    if not fn(n, width, m, *(x.ctypes.data for x in (starts,data,codes,val))):
        raise ValueError('invalid basis products')
    ids, inv = np.unique(codes,return_inverse=True)
    cells = np.repeat(np.arange(m//count), count*width*width)
    values = sp.csr_matrix((val,(inv,cells)), shape=(len(ids),m//count))
    row, off = np.divmod(ids.astype(np.intp),2*width-1)
    return row, row+off-(width-1), values


def normal_matrix(a, b, weights):
    """Contract strip sums through the exact 2-D sample weight mask.

    a and b each contain a CSR design, samples per cell and basis width.
    Coefficients use C order with the second chart dimension varying first.
    """
    i,j,left = pairs(*a)
    k,l,right = pairs(*b)
    if (weights.shape != (left.shape[1],right.shape[1]) or
            not np.isfinite(weights).all() or np.any(weights < 0)):
        raise ValueError('invalid cell weights')
    m,n = a[0].shape[1],b[0].shape[1]
    g = (left @ sp.csr_matrix(weights) @ right.T).tocoo()
    rows = i[g.row]*n + k[g.col]
    cols = j[g.row]*n + l[g.col]
    return sp.csc_matrix((g.data,(rows,cols)), shape=(m*n,m*n))


def refit(src, u, v, boxes, *, damping=1.e-11, inner=.00065, edge=.00018,
          initial_limit=None, report=None):
    """Refit a polynomial support on two coarsened knot grids.

    The starting guess uses the source at Greville sites. A coordinate
    limit applies solely to this guess, to suppress extrapolated poles
    in nearly unobserved rows. Damping penalizes each incremental move.
    A singular solve or a failed Bernstein check gives no candidate.
    """
    if ('w' in src or 'ends' in src or not 0 < edge <= inner < np.inf
            or not 0 < damping < np.inf
            or (initial_limit is not None and not 0 < initial_limit < np.inf)):
        raise ValueError('expected finite budgets and an open polynomial chart')
    k,l = src['k'],src['l']
    x,y,live,rim = grid = domain(src,boxes,False)
    designs, source, initial = [], [], []
    for axis, degree, knots, cells in [('u',k,u,x), ('v',l,v,y)]:
        full = src[axis]
        if (not 1 <= degree <= 12 or knots.ndim != 1 or len(knots) < 2*(degree+1)
                or np.any(np.diff(knots)<0) or not np.isin(knots,full).all()
                or knots[degree] != full[0] or knots[-degree-1] != full[-1]
                or knots[0] != full[0] or knots[-1] != full[-1]
                or np.any(np.unique(knots,return_counts=True)[1][1:-1]>degree)):
            raise ValueError('incompatible knot grid')
        width = degree+1
        xx = nodes(cells,width)
        designs.append((BSpline.design_matrix(xx,knots,degree), width, width))
        source.append(BSpline.design_matrix(xx,full,degree))
        sites = np.convolve(knots,np.ones(degree)/degree,'valid')[1:-1]
        initial.append(BSpline.design_matrix(np.clip(sites,full[0],full[-1]),full,degree))

    weights = np.where(rim,1.,np.where(live,.25**2,0.))
    gram = normal_matrix(*designs,weights)
    reg = np.maximum(gram.diagonal()*1.e-13,damping)
    try:
        solve = splu(gram+sp.diags(reg,format='csc'),permc_spec='MMD_AT_PLUS_A',
                     diag_pivot_thresh=0.).solve
    except RuntimeError:
        return None
    p = ex.tensor(*initial,src['p'])
    if initial_limit is not None:
        np.clip(p,-initial_limit,initial_limit,out=p)
    a,b = (r[0] for r in designs)
    sampled = ex.tensor(*source,src['p'])
    w = np.repeat(np.repeat(weights,k+1,axis=0),l+1,axis=1)
    for _ in range(2):
        diff = (sampled-ex.tensor(a,b,p))*w[:,:,None]
        rhs = ex.tensor(a.T,b.T,diff).reshape(-1,3)
        p += solve(rhs).reshape(p.shape)
        if not np.isfinite(p).all():
            return None

    fit = finish(dict(u=u,v=v,k=k,l=l,p=p),grid,min(.00016,inner),min(.00008,edge))
    err,limits = compare_local(src,fit,boxes,inner,edge)
    if report is not None:
        report.append((err,limits))
    if np.all(err<=limits):
        return fit
    return None


def compare_local(src, fit, boxes, inner, edge):
    """Fixed-UV audit for a bounded closed trim with complete arc hulls.

    A distant pcurve can force the global parameter box past an end knot.
    For a point of the trimmed region beyond that knot, an outward ray
    parallel to the axis must meet a boundary at least as far out. Its
    hull overlaps the transverse strip. Include every such hull and the
    entire nominal cell. Test each axis against the ORIGINAL extended
    range of the other axis so corner excursions are also included.
    """
    err,_,limit = compare(src,fit,boxes,inner,edge,transport=False)
    if boxes is None or np.all(err<=limit):
        return err,limit
    x,y,_,_ = domain(src,boxes,False)
    for i,j in np.argwhere(err>limit):
        spans = np.array([x[i:i+2],y[j:j+2]])
        extended = spans.copy()
        for axis,(grid,h) in enumerate(((x,i),(y,j))):
            if h == 0:
                extended[axis,0] = min(grid[0],boxes[:,0,axis].min())
            if h == len(grid)-2:
                extended[axis,1] = max(grid[-1],boxes[:,1,axis].max())
        if np.array_equal(extended,spans):
            continue
        local = extended.copy()
        for axis in (0,1):
            other = 1-axis
            use = ((boxes[:,0,other] <= extended[other,1]) &
                   (boxes[:,1,other] >= extended[other,0]))
            if not use.any():
                continue
            lo = boxes[use,0,axis].min()
            hi = boxes[use,1,axis].max()
            local[axis,0] = max(extended[axis,0],min(spans[axis,0],lo))
            local[axis,1] = min(extended[axis,1],max(spans[axis,1],hi))
        if np.array_equal(local,extended):
            continue

        def restrict(z):
            a = ex.basis(z['u'],z['k'],local[0],z['k'],extend=True)
            b = ex.basis(z['v'],z['l'],local[1],z['l'],extend=True)
            return ex.tensor(a,b,z['p'])

        # Bernstein nonnegative partition of unity on the restricted box.
        cost = np.sqrt(3.)*np.max(abs(restrict(src)-restrict(fit)))
        err[i,j] = np.minimum(err[i,j],cost)
    return err,limit


def _restore(trial, full, hits):
    """Raise multiplicity on both sides of each failing parent span."""
    knots, cap = np.unique(full, return_counts=True)
    counts = np.searchsorted(trial,knots,'right') - np.searchsorted(trial,knots,'left')
    ids = np.unique(np.r_[hits//2,hits//2+1])
    counts[ids] = np.minimum(cap[ids],counts[ids]+2)
    return np.repeat(knots,counts)


def adaptive_refit(src, boxes, *, inner=.00065, edge=.00018, scale=1.25,
                   damping=1.e-11, initial_limit=None, retries=2, max_poles=None):
    """Choose both knot vectors from the same reference and refit together.

    scale affects the proposed grid only. Keep the original displacement
    limits on every attempt. A failed half-cell identifies its enclosing
    pair of source knots on each axis. Restore up to two copies at each
    of those knots, then recompute the coupled fit. A caller can limit the
    size of these retries independently of the initial trial.
    """
    from grouped_fit import reduce_axis
    if (not 0 < edge <= inner < np.inf or not 0 < scale < np.inf or
            not isinstance(retries,int) or retries < 0 or
            (max_poles is not None and not 0 < max_poles < np.inf) or
            'w' in src or 'ends' in src):
        raise ValueError('invalid adaptive polynomial fit')
    x,y,mask,rim = grid = domain(src,boxes,False)
    u,v,k,l,p = (src[s] for s in ('u','v','k','l','p'))
    opts = dict(inner=inner*(61/65)*scale,edge=edge*scale,proposal_only=True)
    a,_ = reduce_axis(u,k,p,v,l,grid,**opts)
    b,_ = reduce_axis(v,l,p.transpose(1,0,2),u,k,(y,x,mask.T,rim.T),**opts)
    for attempt in range(retries+1):
        report = []
        fit = refit(src,a,b,boxes,damping=damping,inner=inner,edge=edge,
                    initial_limit=initial_limit,report=report)
        if fit is not None or not report or attempt == retries:
            return fit
        err,limits = report[0]
        i,j = np.where(~(err<=limits))
        na,nb = _restore(a,u,i),_restore(b,v,j)
        if (len(na)==len(a) and len(nb)==len(b)) or (
                max_poles is not None and (len(na)-k-1)*(len(nb)-l-1)>max_poles):
            break
        a,b = na,nb
    return None
