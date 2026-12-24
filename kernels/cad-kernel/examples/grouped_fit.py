"""Coupled B-spline row reduction for an existing trimmed polynomial STEP chart."""
import ctypes as ct
from math import comb

import numpy as np
from scipy.interpolate import BSpline
from scipy.sparse import csr_matrix

import exchange_spline as ex
from grid_elimination import finish
from tangent_transport import domain, compare
from tensor_reduction import incidence
from trim_sampling import KERNEL


def solve(design, width, weights, samples):
    """Share a banded QR across the Cartesian columns of one mask group."""
    m, n = design.shape
    if (design.format != 'csr' or not isinstance(width, (int, np.integer))
            or not 1 <= width <= 13 or samples.ndim != 2 or samples.shape[0] != m
            or weights.shape != (m,) or not np.all(weights > 0)
            or design.indices.size != m*width or not np.all(np.diff(design.indptr) == width)):
        raise ValueError('invalid weighted design')
    ix = design.indices.reshape(m, width)
    if not np.all(np.diff(ix, axis=1) == 1):
        raise ValueError('noncontiguous spline support')
    first = np.require(ix[:, 0], dtype=np.uintp, requirements=['C','A'])
    a = np.ascontiguousarray(design.data.reshape(m, width) * weights[:, None], dtype=float)
    rhs = np.ascontiguousarray(samples * weights[:, None], dtype=float)
    out = np.empty((n, samples.shape[1]))
    fn = KERNEL.trim_group_qr
    fn.argtypes = [ct.c_size_t]*4 + [ct.c_void_p]*4
    fn.restype = ct.c_bool
    if not fn(m, n, width, out.shape[1], *(b.ctypes.data for b in (first, a, rhs, out))):
        raise ValueError('rank deficient or invalid spline fit')
    return out, np.sum(rhs**2, axis=0)


def nodes(grid, count):
    # Samples strictly inside the span avoid knot-side ambiguity.
    f = (1-np.cos(np.pi*(np.arange(count)+.5)/count))/2
    return (grid[:-1, None] + np.diff(grid)[:, None]*f).ravel()


def seeds(u, k, p, v, l, x, y, limit, *, threshold=.085):
    """Estimate useful multiplicities before QR. A new continuity order
    has to cancel the measured derivative jump on two incident spans.
    Use the absolute Lobatto differentiation weights to screen proposals.
    Only a heuristic because of sampling, floating point and safety factors.
    """
    t,mult=np.unique(u,return_counts=True)
    h=np.diff(t)
    # At these interior y values, evaluate the actual transverse spline,
    # without imposing a stronger condition on its control coefficients.
    yy=(y[:-1]+y[1:])*.5
    across=BSpline.design_matrix(yy,v,l)
    p=(across@p.transpose(1,0,2).reshape(len(v)-l-1,-1)).reshape(len(yy),-1,3).transpose(1,0,2)
    nodes=(1-np.cos(np.linspace(0.,np.pi,k+1)))/2
    b=np.array([comb(k,j)*nodes**j*(1-nodes)**(k-j) for j in range(k+1)]).T
    inv=np.linalg.inv(b)
    score=np.zeros((len(h)-1,k))
    for half in [False,True]:
        basis=ex.basis(u,k,x if half else t,k)
        c=(basis@p.reshape(len(p),-1)).reshape(-1,k+1,len(yy),3)
        if half:
            left,right=c[1:-1:2,::-1],c[2::2]
            dl,dr=limit[1:-1:2],limit[2::2]
        else:
            left,right=c[:-1,::-1],c[1:]
            both=np.maximum(limit[::2],limit[1::2])
            dl,dr=both[:-1],both[1:]
        ratio=h[:-1]/h[1:]
        a=np.minimum(1.,1./ratio)
        b=np.minimum(1.,ratio)
        lft,rgt=left,right
        for j in range(1,k+1):
            # Unscaled endpoint differences. The common falling
            # factorial cancels. The L1 norm of the row of interpolation
            # weights bounds the effect of a uniform displacement.
            lft=np.diff(lft,axis=1)
            rgt=np.diff(rgt,axis=1)
            w=np.diff(inv,n=j,axis=0)[0]
            gap=(-a[:,None,None])**j*lft[:,0]-b[:,None,None]**j*rgt[:,0]
            gap=np.linalg.norm(gap,axis=2)
            scale=(a[:,None]**j*dl+b[:,None]**j*dr)*abs(w).sum()
            demand=(gap/scale).max(1)
            score[:,j-1]=np.maximum(score[:,j-1],demand)
    required = np.max((score > threshold)*np.arange(k,0,-1), axis=1)
    target = mult.copy()
    target[1:-1] = np.minimum(required,mult[1:-1])
    return target


def reduce_axis(t, k, p, v, l, grid, inner, edge, *, closed=False, across_closed=False,
                trace=None, proposal_only=False):
    # In proposal mode the net is discarded. A simultaneous fit will
    # recompute all poles, so try fewer initial knots and give the
    # restoration loop more iterations at weakly constrained boundaries.
    threshold, inactive, target_score, rounds, local, full = (
        (.8, 1.e-9, .32, 6*k+8, 22, 35) if proposal_only else
        (.085, .0001, .24, 2*k+4, 6, 10))
    x, y, live, rim = grid
    knots, cap = np.unique(t, return_counts=True)
    if len(knots) < 3:
        return t, p
    limit = np.where(rim,edge,np.where(live,inner,np.inf))
    if trace is not None:
        limit = np.where(live,inner,np.inf)
    target = seeds(t,k,p,v,l,x,y,limit,threshold=threshold)
    if closed:
        # The outer STEP knots correspond to the first and last spans.
        target[[1,-2]] = np.maximum(1,target[[1,-2]])
    if np.array_equal(target,cap):
        return t,p
    count = k + 1
    xx = nodes(x, count)
    src = (BSpline.design_matrix(xx,t,k) @ p.reshape(len(p),-1)).reshape(len(xx),-1,3)
    across = incidence(v,l,y)
    codes = sum((csr_matrix(mask) @ across).toarray().astype(int) for mask in (live,rim))
    if across_closed:
        codes[:,0] = codes[:,-1] = np.maximum(codes[:,0],codes[:,-1])
    patterns, labels = np.unique(codes.T, axis=0, return_inverse=True)
    groups = []
    for j, pattern in enumerate(patterns):
        ids = np.flatnonzero(labels == j)
        w = np.repeat(np.array([inactive,edge/inner,1.])[pattern],count)
        groups.append((ids,w,src[:,ids].reshape(len(xx),-1)))
    cross = BSpline.design_matrix(nodes(y,3),v,l)
    if trace is not None:
        from scipy.interpolate import NdBSpline
        # Measure the proposal at actual trim points, in addition to
        # the coarser interior samples. Refit the whole axis on failure.
        pts = np.ascontiguousarray(trace)
        original = NdBSpline((t,v),p,(k,l))(pts)
        bins = (np.searchsorted(x,pts[:,0])-1).clip(0,len(x)-2)
    for step in range(rounds):
        if np.array_equal(target,cap):
            break
        nt = np.repeat(knots,target)
        design = BSpline.design_matrix(xx,nt,k)
        q = np.empty((design.shape[1],p.shape[1],3))
        for ids,w,samples in groups:
            fit,_ = solve(design,k+1,w,samples)
            q[:,ids] = fit.reshape(len(q),-1,3)
        if closed:
            q[[0,-1]] = p[[0,-1]]
        diff = (design @ q.reshape(len(q),-1)).reshape(src.shape)-src
        residual = cross @ diff.transpose(1,0,2).reshape(p.shape[1],-1)
        err = abs(residual).reshape(len(y)-1,3,len(x)-1,count,3).max((1,3,4)).T
        score = (err/limit).max(1)
        if trace is not None:
            sampled = NdBSpline((nt,v),q,(k,l))(pts)
            np.maximum.at(score,bins,abs(sampled-original).max(1)/edge)
        if score.max() < target_score:
            return nt,q
        # Reinsert copies near the largest violations, refitting the
        # entire system after each batch. No sample accepts an edit.
        bad = np.maximum(np.r_[score[::2],0.],np.r_[0.,score[1::2]])
        possible = target < cap
        # Avoid restoring a whole run on account of one bad junction.
        peak = np.maximum(np.r_[0.,bad[:-1]], np.r_[bad[1:],0.])
        hit = possible & (bad >= target_score) & (bad >= peak*.35)
        if not hit.any() or step >= local:
            where = np.flatnonzero(possible)
            peaks = (np.flatnonzero(score >= target_score)+.5)/2
            hit[where[abs(peaks[:,None]-where).argmin(1)]] = True
        if step >= full:
            target[hit] = cap[hit]
        else:
            target[hit] += 1
    return t,p


def candidate(z, boxes, inner, edge, *, periodic=False, arcs=None):
    """Yield a smaller chart only if both directions jointly pass the
    whole-cell check. Inputs must be clamped polynomial tensor splines.
    Recheck the serialized result, including the trims after healing.
    """
    if not 0 < edge <= inner < np.inf:
        raise ValueError('invalid budget')
    g = domain(z,boxes,periodic)
    x,y,live,rim = g
    u,v,k,l,p = [z[a] for a in ('u','v','k','l','p')]
    if (not live.any() or p.shape != (len(u)-k-1,len(v)-l-1,3)
            or not 1 <= k <= 12 or not 1 <= l <= 12 or not np.isfinite(p).all()
            or (periodic and not np.array_equal(p[0],p[-1])) or 'w' in z):
        raise ValueError('invalid trimmed polynomial chart')
    trace = None
    if arcs is not None:
        from curve_guard import sites,check
        if not np.array_equal(arcs['b'],boxes):
            raise ValueError('mismatched trim records')
        trace = sites(arcs,x,y,periodic)
    nu,r = reduce_axis(u,k,p,v,l,g,inner,edge,closed=periodic,trace=trace)
    nv,s = reduce_axis(v,l,r.transpose(1,0,2),nu,k,(y,x,live.T,rim.T),
                       inner,edge,across_closed=periodic,
                       trace=None if trace is None else trace[:,::-1])
    if s.size == p.size:
        return
    fit = dict(z,u=nu,v=nv,p=s.transpose(1,0,2))
    q = finish(fit,g,inner,edge,periodic=periodic)
    if periodic and not np.array_equal(q['p'][0],q['p'][-1]):
        return
    if trace is not None:
        err,bound,bad = check(z,q,arcs,inner,edge,periodic=periodic)
        if not bad.any():
            yield q,float(err.max()),float(bound.max())
        return
    err,_,lim = compare(z,q,boxes,inner,edge,periodic=periodic,transport=False)
    if np.all(err<=lim):
        yield q,float(err.max()),float(err[rim].max(initial=0.))
