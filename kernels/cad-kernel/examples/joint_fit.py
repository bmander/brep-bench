"""Constraint generation for reducing STEP tensor grids at fixed UV.

The finite linear programs propose edits only. Both Bernstein tests
remain mandatory, including on the rounded, reimported chart.
"""

import ctypes as ct
import numpy as np
from trim_sampling import KERNEL
from scipy import sparse as sp
from scipy.interpolate import NdBSpline
from scipy.optimize import linprog
from grouped_fit import reduce_axis
from tangent_transport import domain
from grid_elimination import finish, occupancy
from curve_guard import check

def lp(a,rhs,width,cap):
    """L1 pole update. Split each signed variable into two nonnegative
    parts. The width vector mixes trim and interior constraints."""
    a = sp.csr_matrix(a, copy=True)
    a.sum_duplicates()
    if (rhs.shape != (a.shape[0],) or width.shape != rhs.shape or
            not np.isfinite(width).all() or not np.isfinite(rhs).all() or
            not np.isfinite(a.data).all() or np.any(width < 0) or not 0 < cap < np.inf):
        raise ValueError('invalid constraint system')
    # Drop tiny evaluation weights for the proposal only. The independent
    # comparison always uses the unmodified polynomial representations.
    a.data[abs(a.data)<1e-9]=0.
    a.eliminate_zeros()
    cols=np.unique(a.indices)
    if not len(cols):return
    a=a[:,cols]
    n=len(cols)
    c=np.ones(2*n)
    mat=sp.hstack((a,-a),format='csr')
    b=np.r_[width+rhs,width-rhs]
    # Solve in the chosen physical scaling. Automatic column scaling can
    # magnify nearly vanishing transverse weights. SciPy passes the HiGHS
    # option simplex_scale_strategy through to the backend. Leave the
    # shared HiGHS scheduler at its existing thread count.
    options = {'presolve': False, 'simplex_scale_strategy': 0}
    s = linprog(c, sp.vstack([mat, -mat]), b, bounds=(0, cap),
                method='highs-ds', options=options)
    if not s.success or not np.isfinite(s.x).all():
        return
    return cols,s.x[:n]-s.x[n:]

def components(a):
    """Group a cleaned CSR by pole incidence, in stable row order."""
    if not a.shape[0]:
        return []
    ptr = np.require(a.indptr, dtype=np.uintp, requirements=['A','C'])
    cols = np.require(a.indices, dtype=np.uintp, requirements=['A','C'])
    labels = np.empty(a.shape[0], dtype=np.uintp)
    fn = KERNEL.trim_fit_blocks
    fn.argtypes = [ct.c_size_t]*3 + [ct.c_void_p]*3
    fn.restype = ct.c_bool
    if not fn(*a.shape, a.nnz, ptr.ctypes.data, cols.ctypes.data, labels.ctypes.data):
        raise ValueError('invalid pole incidence')
    order = labels.argsort(kind='stable')
    cuts = np.flatnonzero(np.diff(labels[order])) + 1
    return np.split(order, cuts)


def block_update(mat, rhs, width, cap, max_rows, *, observe=None):
    """Solve separable site inequalities on a common set of active poles.
    Rebuild after every cut. A previously zero correction can become
    nonzero even on a satisfied site sharing a pole with another site.
    """
    a = sp.csr_matrix(mat, copy=True)
    if (rhs.ndim != 2 or rhs.shape[0] != a.shape[0] or width.shape != (len(rhs),)
            or not np.isfinite(rhs).all() or not np.isfinite(width).all()
            or not np.isfinite(a.data).all() or np.any(width < 0) or not 0 < cap < np.inf):
        raise ValueError('invalid block constraints')
    a.sum_duplicates()
    a.data[abs(a.data)<1e-9] = 0.
    a.eliminate_zeros()
    groups = components(a)
    groups.sort(key=len, reverse=True)
    if observe:
        observe('blocks', len(rhs), len(groups), len(groups[0]) if groups else 0)
    update = np.zeros((a.shape[1], rhs.shape[1]))
    for ix in groups:
        active = np.flatnonzero((abs(rhs[ix]) > width[ix,None]).any(axis=0))
        if not len(active):
            continue
        if len(ix)>max_rows:
            if observe: observe('limit', len(ix))
            return
        sub = a[ix]
        for d in active:
            ans = lp(sub, rhs[ix,d], width[ix], cap)
            if ans is None:
                if observe: observe('failed', len(ix), int(d))
                return
            j, w = ans
            update[j,d] = w
    return update


def samples(arcs,x,y,periodic,base=8):
    # Spread additional points approximately uniformly by span size.
    from math import comb
    b=arcs['b']
    c=arcs['counts']
    lengths=np.ones(len(b))
    for d,g in enumerate((x,y)):
        lengths+=abs(np.diff(np.interp(b[:,:2,d],g,np.arange(len(g))),axis=1)).ravel()*4
    levels=np.minimum(9,np.ceil(np.log2(lengths)).astype(int))
    pts=[b[:,2:].reshape(-1,2)]
    for count in np.unique(c):
        if count==0:continue
        mask=c==count
        for level in np.unique(levels[mask]):
            poles=arcs['p'][mask&(levels==level),:count]
            t=np.arange(1,base<<int(level))/(base<<int(level))
            k=int(count)-1
            basis=np.array([comb(k,r)*t**r*(1-t)**(k-r) for r in range(k+1)]).T
            pts.append((basis@poles).reshape(-1,2))
    uv=np.concatenate(pts)
    if periodic:uv[:,0]=(uv[:,0]-x[0])%(x[-1]-x[0])+x[0]
    return uv

def joint(z,q,arcs,inner,edge,*,cap=40.,max_rows=2400,report=None,observe=None):
    """Solve in units of the interior budget. Each constraint at UV is
    a pair of affine inequalities on the same correction vector. Add
    cuts from failed cells, retaining all previous inequalities."""
    if not 0 < edge <= inner < np.inf or not 0 < cap < np.inf:
        raise ValueError('invalid joint fit budget')
    closed='ends' in z
    if 'w' in z or 'w' in q or (z['k'],z['l']) != (q['k'],q['l']):
        raise ValueError('expected polynomial charts of the same degree')
    x,y,_,_=domain(z,arcs['b'],closed)
    uv=samples(arcs,x,y,closed)
    k,l=z['k'],z['l']
    def at(net,points):return NdBSpline((net['u'],net['v']),net['p'],(k,l))(points)
    def design(points):return NdBSpline.design_matrix(points,(q['u'],q['v']),(k,l),extrapolate=True)
    a=(at(z,uv)-at(q,uv))/inner
    if not np.isfinite(a).all():return
    # Reserve slack for rounding, variation between samples and the
    # sqrt(3) conversion from coordinate to Euclidean bounds.
    tol=edge*.4/inner
    ix=np.flatnonzero(abs(a).max(1)>tol)[::8]
    points=uv[ix]
    r=a[ix]
    width=np.full(len(r),tol)
    seen=np.zeros(len(uv),bool)
    seen[ix]=True
    for step in range(12):
        # Bound design matrix memory separately from per-block LP cost.
        if len(points)>76800:return
        mat=design(points) if len(points) else None
        if closed and mat is not None:
            # One correction variable for the two copies of the U seam.
            end=(q['p'].shape[0]-1)*q['p'].shape[1]
            mat.indices[mat.indices>=end]-=end
            mat.sum_duplicates()
        out=q['p'].reshape(-1,3).copy()
        if mat is not None:
            delta=block_update(mat,r,width,cap,max_rows,observe=observe)
            if delta is None:return
            # SciPy omits trailing poles outside all sampled stencils.
            out[:len(delta)]+=delta*inner
        test=dict(q,p=out.reshape(q['p'].shape))
        if closed:test['p'][-1]=test['p'][0]
        err,bound,bad=check(z,test,arcs,inner,edge,periodic=closed)
        if report is not None:report.append((len(points),int((err>inner).sum()),int((bound>edge).sum())))
        if not bad.any():return test
        more=abs(at(test,uv)-at(z,uv)).max(1)>tol*inner*1.05
        ix=np.flatnonzero(more&~seen)
        if len(ix)>500:ix=ix[::3]
        seen[ix]=True
        i,j=np.where(err>inner)
        # Corners of a finer Bernstein subdivision are true evaluations.
        if len(i)>max_rows:return
        t=np.linspace(0.,1.,11)
        rows=x[i,None]+np.diff(x)[i,None]*t
        cols=y[j,None]+np.diff(y)[j,None]*t
        s=np.stack(np.broadcast_arrays(rows[:,:,None],cols[:,None,:]),axis=3).reshape(-1,2)
        if len(s):
            violation=abs(at(test,s)-at(z,s)).max(1)/inner
            s=s[violation>.55]
        if not len(s) and not len(ix):
            # Resolve missed extrema on the affected arcs. A periodic
            # chart would require an additional translated overlap pass,
            # so decline that retry and keep the validated fallback.
            if step>=9:return
            if closed:return
            overlap=np.zeros(len(arcs['b']),bool)
            for i,j in np.argwhere(bad):
                b=arcs['b']
                overlap|=(b[:,0,0]<=x[i+1])&(b[:,1,0]>=x[i])&(b[:,0,1]<=y[j+1])&(b[:,1,1]>=y[j])
            if not overlap.any() or overlap.sum()>2000:return
            extra=samples({key:c[overlap] for key,c in arcs.items()},x,y,False,base=128)
            values=abs(at(test,extra)-at(z,extra)).max(1)
            if values.max()<=inner*tol*1.04:return
            extra=extra[values>inner*tol*1.04]
            uv=np.vstack((uv,extra))
            a=np.vstack((a,(at(z,extra)-at(q,extra))/inner))
            ix=len(seen)+np.arange(len(extra))[::max(1,len(extra)//80)]
            seen=np.r_[seen,np.zeros(len(extra),bool)]
            seen[ix]=True
        points=np.vstack((points,uv[ix],s))
        r=np.vstack((r,a[ix],(at(z,s)-at(q,s))/inner if len(s) else np.zeros((0,3))))
        width=np.r_[width,np.full(len(ix),tol),np.full(len(s),.50)]


def plans(z,arcs,inner,edge,grid):
    """Try a whole grid and then one axis at a time. Reduce the
    proposal allowance when many rim constraints are active."""
    x,y,live,rim=grid
    u,v,k,l,p=[z[key] for key in ('u','v','k','l','p')]
    closed='ends' in z
    trace=None
    for target in [inner,max(edge,inner*.01)]:
        if target<inner:
            from curve_guard import sites
            trace=sites(arcs,x,y,closed)
        a,r=reduce_axis(u,k,p,v,l,grid,inner,target,closed=closed,trace=trace)
        b,s=reduce_axis(v,l,p.transpose(1,0,2),u,k,(y,x,live.T,rim.T),
                        inner,target,across_closed=closed,trace=None if trace is None else trace[:,::-1])
        if len(a)<len(u) and len(b)<len(v):
            c,t=reduce_axis(v,l,r.transpose(1,0,2),a,k,(y,x,live.T,rim.T),
                            inner,target,across_closed=closed,trace=None if trace is None else trace[:,::-1])
            if len(c)<len(v):
                yield dict(z,p=t.transpose(1,0,2),u=a,v=c)
        singles=[dict(z,u=a,p=r),dict(z,v=b,p=s.transpose(1,0,2))]
        for q in sorted(singles,key=lambda q:q['p'].size):
            if q['p'].size<p.size:yield q


def local_precision(src, q, arcs, grid, inner, edge, *, observe=None):
    """Try fewer decimal places on an already checked chart.

    Only increase precision on poles supporting failed cells. Overlapping
    supports may change cells that passed before, so recheck the entire
    surface every round. The caller retains the original proposal.
    """
    from scipy.ndimage import distance_transform_edt
    closed = 'ends' in src
    x, y, _, _ = grid
    used, _ = occupancy(q, grid)
    if closed:
        used[[0, -1]] = True
    nearest = distance_transform_edt(~used, return_distances=False, return_indices=True)
    last = int(np.ceil(-np.log10(.35 * edge)))
    first = max(last - 3, int(np.ceil(-np.log10(.35 * inner))))
    if first >= last:
        return
    p = np.round(q['p'], first)
    for digits in range(first, last + 1):
        # Unused poles can share point records with their updated neighbors.
        p[~used] = p[tuple(nearest[:, ~used])]
        trial = dict(q, p=p)
        err, bound, bad = check(src, trial, arcs, inner, edge, periodic=closed)
        if observe:
            observe('digits', digits, int(bad.sum()))
        if not bad.any():
            if not np.array_equal(p, q['p']):
                return trial, float(err.max()), float(bound.max())
            return
        if digits < last:
            fix, _ = occupancy(q, (x, y, bad, bad))
            if closed:
                fix[0] = fix[-1] = fix[0] | fix[-1]
            p[fix] = np.round(q['p'][fix], digits + 1)


def candidate(z,arcs,inner,edge,*,max_poles=None,observe=None,compact=False):
    """Propose reduced grids and optionally a compact encoding of each."""
    if (not 0 < edge <= inner < np.inf or 'w' in z
            or not 1 <= z['k'] <= 12 or not 1 <= z['l'] <= 12
            or not np.isfinite(z['p']).all()
            or ('ends' in z and not np.array_equal(z['p'][0], z['p'][-1]))):
        raise ValueError('invalid polynomial fit')
    closed='ends' in z
    g=domain(z,arcs['b'],closed)
    limit=z['p'].size//3 if max_poles is None else max_poles
    tried=set()
    for q in plans(z,arcs,inner,edge,g):
        if q['p'].size//3>=limit:continue
        pair=(q['u'].tobytes(),q['v'].tobytes())
        if pair in tried:continue
        tried.add(pair)
        log=[]
        if observe: observe('plan', *q['p'].shape[:2])
        fit=joint(z,q,arcs,inner,edge,report=log,observe=observe)
        if fit is None:continue
        out=finish(fit,g,inner,edge,periodic=closed)
        used,rim=occupancy(fit,g)
        if closed:rim[[0,-1]]=True
        digits=int(np.ceil(-np.log10(.35*inner)))
        for prec in [digits-1,digits]:
            p=out['p'].copy()
            p[used&~rim]=np.round(fit['p'][used&~rim],prec)
            rounded=dict(out,p=p)
            err,bound,bad=check(z,rounded,arcs,inner,edge,periodic=closed)
            if not bad.any():
                yield rounded,float(err.max()),float(bound.max()),log
                if compact:
                    small=local_precision(z,rounded,arcs,g,inner,edge,observe=observe)
                    if small is not None:
                        yield (*small,log)
                limit=p.size//3
                break
