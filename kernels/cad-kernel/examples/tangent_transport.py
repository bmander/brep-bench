"""Two-sided, cell-local changes of correspondence on polynomial surfaces."""
import ctypes as ct

import numpy as np

import exchange_spline as ex
from tensor_reduction import masks


def compare(z, fit, boxes, inner, edge, *, periodic=False, depth=8, transport=True, joint=False, on_cells=None):
    """Return displacement, fixed-UV bound and per-cell limits, in mm.

    A nonzero mask cell either meets a trim (identity only), or is a
    whole interior rectangle. A map may enter an adjacent clean rectangle.
    Use joint=True for independently reduced knot sets at fixed UV.
    Periodic U requires an already unwrapped, closed wire on the cover.
    """
    if joint and transport:
        raise ValueError('joint refinements require fixed UV')
    if not (0 < edge <= inner < np.inf and isinstance(depth, int) and 0 <= depth <= 10):
        raise ValueError('invalid budgets or depth')
    k,l=z['k'],z['l']
    for s in (z,fit):
        if (s['k'],s['l'])!=(k,l) or not (1<=k<=12 and 1<=l<=12):
            raise ValueError('incompatible degrees')
        for axis,h in zip('uv',(k,l)):
            t=s[axis]
            if (t.ndim!=1 or len(t)<2*(h+1) or not np.isfinite(t).all()
                    or np.any(np.unique(t,return_counts=True)[1][1:-1]>h)
                    or np.any(np.diff(t)<0) or t[0]!=t[h] or t[-1]!=t[-h-1]
                    or t[0]>=t[-1] or (not joint and not np.isin(t,z[axis]).all())):
                raise ValueError('incompatible knot refinement')
        if (s['p'].shape!=(len(s['u'])-k-1,len(s['v'])-l-1,3)
                or not np.isfinite(s['p']).all()):
            raise ValueError('invalid net')
        if periodic and not np.array_equal(s['p'][0],s['p'][-1]):
            raise ValueError('open seam')
    grid=z
    if joint:
        if periodic and not np.array_equal(z['u'][[0,-1]],fit['u'][[0,-1]]):
            raise ValueError('incompatible periods')
        grid={a:np.union1d(z[a],fit[a]) for a in 'uv'}
    x,y,active,rim=domain(grid,boxes,periodic)
    if not active.any():
        raise ValueError('empty trim')
    if boxes is not None:
        for j,g in enumerate((x,y)):
            if j==0 and periodic:
                continue
            g[0]=min(g[0],boxes[:,0,j].min())
            g[-1]=max(g[-1],boxes[:,1,j].max())
    def extract(s):
        a=ex.basis(s['u'],k,x,k,extend=True)
        b=ex.basis(s['v'],l,y,l,extend=True)
        return ex.tensor(a,b,s['p'])
    a,b=extract(z),extract(fit)
    limits=np.ascontiguousarray(np.where(rim,edge,np.where(active,inner,0.)))
    tol=limits/np.sqrt(3.)
    fixed=np.empty_like(tol)
    shape=((len(x)-1)*(k+1),(len(y)-1)*(l+1),3)
    if (any(w.shape!=shape or w.dtype!=np.float64 or not w.flags.c_contiguous
            or not w.flags.aligned for w in (a,b)) or tol.dtype!=np.float64
            or np.any(tol[active]<=0)):
        raise ValueError('incompatible coefficient buffers')
    check=ex.KERNEL.trim_tensor_bound
    check.argtypes=[ct.c_size_t]*5+[ct.c_void_p]*4
    check.restype=ct.c_bool
    args=(*limits.shape,k+1,l+1)
    if not check(*args,depth,a.ctypes.data,b.ctypes.data,tol.ctypes.data,fixed.ctypes.data):
        raise ValueError('fixed comparison failed')
    if on_cells is not None:
        on_cells(x,y,a,b)
    shift=np.ascontiguousarray((fixed>tol)&active&~rim,dtype=np.uint8)
    best=fixed.copy()
    if transport and shift.any():
        dx,dy=(np.ascontiguousarray(np.diff(g),dtype=np.float64) for g in (x,y))
        mask=np.ascontiguousarray((active&~rim).astype(np.uint8)+shift)
        move=ex.KERNEL.trim_transport_window
        inputs=[dx,dy,mask]
        move.argtypes=[ct.c_size_t]*4+[ct.c_void_p]*(3+len(inputs))
        move.restype=ct.c_bool
        costs=np.empty_like(tol)
        if not move(*args,a.ctypes.data,b.ctypes.data,*(q.ctypes.data for q in inputs),costs.ctypes.data):
            raise ValueError('transport comparison failed')
        np.minimum(best,costs,out=best,where=shift.astype(bool))
    return best*np.sqrt(3.),fixed*np.sqrt(3.),limits


def domain(z,boxes,periodic):
    x,y,active,rim=masks(z['u'].astype(float),z['v'].astype(float),boxes)
    if any(not np.all(np.diff(g)>0.) for g in (x,y)):
        raise ValueError('unrepresentable half-cell')
    if boxes is None:
        return x,y,active,np.zeros_like(active)
    if periodic:
        period=x[-1]-x[0]
        lo=int(np.floor((boxes[:,0,0].min()-x[0])/period))
        hi=int(np.ceil((boxes[:,1,0].max()-x[-1])/period))
        if hi-lo>16:
            raise ValueError('excessive wrapping')
        for h in range(lo,hi+1):
            if h:
                active|=ex.winding(x+h*period,y,boxes).astype(bool)
                rim|=ex.winding(x+h*period,y,boxes,boundary=True).astype(bool)
    return x,y,active,rim


def shorten(src, fit, boxes, inner, edge, *, periodic=False, transport=True):
    """Try a shorter decimal representation with local tangential slack.

    Start from a passing fit. Keep trim-active poles and restore every
    support involved in a failure. A final independent check is mandatory.
    """
    from scipy.sparse import csr_matrix
    from tensor_reduction import incidence
    x,y,live,rim=domain(src,boxes,periodic)
    a=incidence(fit['u'],fit['k'],x)
    b=incidence(fit['v'],fit['l'],y)
    def poles(mask):
        return (a.T@csr_matrix(mask)@b).toarray()
    free=poles(live)&~poles(rim)
    if periodic:
        free[[0,-1]]=False
    if not free.any():
        return fit
    p=fit['p']
    # The strongest normal component is a stable dependent coordinate.
    # This tangent estimate is only a proposal, never a bound.
    normal=np.cross(np.gradient(p,axis=0),np.gradient(p,axis=1))
    i,j=np.where(free & (abs(normal).max(axis=2)>1.e-16))
    d=abs(normal[i,j]).argmax(axis=1)
    decimals=int(np.ceil(-np.log10(12*inner)))
    out=p.copy()
    out[i,j]=np.round(p[i,j],decimals)
    dot=((out[i,j]-p[i,j])*normal[i,j]).sum(1)
    out[i,j,d]=np.round(out[i,j,d]-dot/normal[i,j,d],decimals+2)
    candidate=dict(fit,p=out)
    for _ in range(4):
        best,_,limits=compare(src,candidate,boxes,inner,edge,periodic=periodic,transport=transport)
        if np.all(best<=limits):
            return candidate
        fix=poles(best>limits)
        out[fix]=p[fix]
    return fit
