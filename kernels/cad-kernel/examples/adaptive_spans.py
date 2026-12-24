"""Adaptive polynomial pieces in one STEP B-spline face.

The planner tests a stronger, directional coefficient condition on the
retained support. A rejection here is specific to this approximation space.
The final test re-extracts both tensors across all active cells.
"""
import ctypes as ct
import numpy as np
from pole_transfer import read_poles
from scipy.sparse import csr_matrix
from scipy.linalg import solveh_banded
import exchange_spline as ex


def continuity(x,k,coeff,eps):
    n=len(x)-1
    h=np.ascontiguousarray(np.diff(x),dtype=np.float64)
    p=np.ascontiguousarray(coeff,dtype=np.float64)
    e=np.ascontiguousarray(eps,dtype=np.float64)
    if (n<2 or e.ndim!=2 or len(e)!=2*n or p.shape!=(2*n*(k+1),3*e.shape[1])):
        raise ValueError('invalid section grid')
    e=np.repeat(e,3,axis=1)
    scores=np.empty((n-1,k))
    f=ex.KERNEL.trim_continuity
    f.argtypes=[ct.c_size_t]*3+[ct.c_void_p]*4
    f.restype=ct.c_bool
    if not f(n,p.shape[1],k,h.ctypes.data,p.ctypes.data,e.ctypes.data,scores.ctypes.data):
        raise ValueError('invalid section data')
    return scores


def sections(t,k,p,active,rim,transverse,tol,seam):
    # One error budget for each transverse pole touched by this half-span.
    # Incidence transfers it to the retained tensor through convex blending.
    x=np.unique(t)
    a=csr_matrix(transverse.astype(bool))
    def touched(cells):
        return (csr_matrix(cells.astype(bool))@a).toarray()
    eps=np.where(touched(rim),seam,np.where(touched(active),tol,0.))
    coeff=ex.basis(t,k,ex.split(t),k)@p.reshape(len(p),-1)
    return x,coeff,eps


def required(scores,k,threshold=1.):
    # A multiplicity m knot is C^(k-m). The first jet that cannot
    # agree fixes the minimum multiplicity. No obstruction allows removal.
    return np.max((scores>threshold)*np.arange(k,0,-1),axis=1)


def project(nt,k,grid,coeff,eps):
    """Weighted Bernstein projection, grouping identical trim obligations."""
    a=ex.basis(nt,k,grid,k)
    n=a.shape[1]
    groups,idx=np.unique(eps.T,axis=0,return_inverse=True)
    # Regularize towards the source at each Greville abscissa. Near a
    # thin trim a basis function can have tiny, nonzero influence. Fitting
    # it without an anchor can send poles far outside the solid and make
    # solid classification unreasonably expensive.
    from scipy.interpolate import BSpline
    greville=np.convolve(nt[1:-1],np.ones(k)/k,'valid')
    ids=np.searchsorted(grid,greville,side='right').clip(1,len(grid)-1)-1
    local=(greville-grid[ids])/(grid[ids+1]-grid[ids])
    w=BSpline.design_matrix(local.clip(0.,1.),np.repeat([0.,1.],k+1),k).toarray()
    anchor=np.zeros((n,coeff.shape[1]))
    for j in range(k+1):
        anchor+=w[:,j,None]*coeff[ids*(k+1)+j]
    result=anchor.copy()
    worst=np.zeros(len(eps))
    for i,profile in enumerate(groups):
        valid=profile>0
        if not valid.any():
            continue
        j=np.flatnonzero(idx==i)
        columns=(3*j[:,None]+np.arange(3)).ravel()
        rows=np.flatnonzero(valid.repeat(k+1))
        weights=np.repeat(profile[valid].min()/profile[valid],k+1)
        mat=a[rows].multiply(weights[:,None]).tocsr()
        target=coeff[rows[:,None],columns]*weights[:,None]
        normal=mat.T@mat
        bands=np.zeros((k+1,n))
        for r in range(k+1):
            bands[r,:n-r]=normal.diagonal(r)
        center=anchor[:,columns]
        # Soft pole prior. The residual against the unaltered source
        # still determines every refinement and the final audit.
        bands[0]+=min(1.e-8,(profile[valid].min()/.25)**2)
        q=solveh_banded(bands,mat.T@(target-mat@center),lower=True)+center
        result[:,columns]=q
        error=np.abs(mat@q-target).reshape(-1,k+1,len(columns)).max((1,2))
        worst[valid]=np.maximum(worst[valid],error/profile[valid].min())
    return result.reshape(n,-1,3),worst.reshape(-1,2).max(1)


def direction(t,k,p,active,rim,transverse,tol,seam):
    x,coeff,eps=sections(t,k,p,active,rim,transverse,tol,seam)
    if len(x)<3:
        return t,p
    scores=continuity(x,k,coeff,eps)
    c=required(scores,k,.8)
    grid=ex.split(t)
    for _ in range(k+2):
        nt=np.repeat(x,np.r_[k+1,c,k+1])
        if len(nt)>=len(t):
            break
        try:
            net,rel=project(nt,k,grid,coeff,eps)
        except np.linalg.LinAlgError:
            break
        if not np.isfinite(rel).all():
            break
        if rel.max()<=1.:
            return nt,net
        inc=np.maximum(rel[1:],rel[:-1])>1.
        if np.all(c[inc]>=k):
            break
        c=np.minimum(k,c+inc)
    return t,p


def propose(src,boxes,tol=.00018,seam=2.5e-6):
    u,v,k,l,p=[src[key] for key in ('u','v','k','l','p')]
    x,y=ex.split(u),ex.split(v)
    active=ex.winding(x,y,boxes)
    rim=ex.winding(x,y,boxes,boundary=True)
    nu,q=direction(u,k,p,active,rim,ex.incidence(v,l),tol,seam)
    nv,r=direction(v,l,q.transpose(1,0,2),active.T,rim.T,incidence(ex.basis(nu,k,x,k),k).toarray(),tol,seam)
    return dict(u=nu,v=nv,k=k,l=l,p=r.transpose(1,0,2).copy())


def audit(src,z,boxes):
    """Use original breaks even when a candidate discards a whole knot."""
    from scipy.ndimage import distance_transform_edt
    x,y=ex.split(src['u']),ex.split(src['v'])
    u,v,k,l,p=[z[key] for key in ('u','v','k','l','p')]
    if any(not np.isin(t,s).all() for t,s in [(u,src['u']),(v,src['v'])]):
        raise ValueError('unexpected knot')
    a=ex.basis(u,k,x,k)
    b=ex.basis(v,l,y,l)
    left,right=incidence(a,k).T,incidence(b,l)
    active=ex.winding(x,y,boxes)
    edge=ex.winding(x,y,boxes,boundary=True)
    def touched(mask):
        return (left@csr_matrix(mask.astype(bool))@right).toarray()
    keep=touched(active)
    fixed=touched(edge)
    if not fixed.any() or (fixed&~keep).any():
        raise ValueError('invalid trim')
    if not keep.all():
        near=distance_transform_edt(~keep,return_distances=False,return_indices=True)
        p[~keep]=p[tuple(near[:,~keep])]
    interior=keep&~fixed
    p[interior]=np.round(p[interior],4)
    # A retained sliver alone cannot bound extrapolation in the rest of
    # its polynomial span. Avoid pathological boxes during ray casting.
    original=src['p'].reshape(-1,3)
    pad=.1*np.linalg.norm(np.ptp(original,axis=0))
    if (not np.isfinite(p).all() or np.any(p<original.min(0)-pad)
            or np.any(p>original.max(0)+pad)):
        raise ValueError('unstable extension outside the trim')
    edge_err=ex.audit(src,z,x,y,edge,boxes)
    bound=ex.audit(src,z,x,y,active,boxes)
    return dict(z,err=edge_err,bound=bound,active=int(keep.sum()))


def incidence(mat,d):
    i,j=mat.nonzero()
    return csr_matrix((np.ones(len(i),bool),(i//(d+1),j)),shape=(mat.shape[0]//(d+1),mat.shape[1]))


def alternative(face,s,current):
    """Compare both orders before changing topology or edge tolerances."""
    from compact_step import boxes,knots,surface,replace,TopoDS
    from patch_partition import control_cost
    from OCP.BRepBuilderAPI import BRepBuilderAPI_Copy
    from OCP.BRepCheck import BRepCheck_Analyzer
    if not hasattr(ex.KERNEL,'trim_continuity'):
        raise RuntimeError('rebuild the trim_kernel example for adaptive exchange')
    n,m=s.NbUPoles(),s.NbVPoles()
    k,l=s.UDegree(),s.VDegree()
    if (s.IsUPeriodic() or s.IsVPeriodic() or s.IsURational() or s.IsVRational()
            or max(k,l)>12 or n*m<20000):
        return current
    price=control_cost(current[0]['p']) if current else n*m
    if price<10000:
        return current
    b=boxes(face,True)
    if b is None:
        return current
    u,v=knots(s.UKnotSequence()),knots(s.VKnotSequence())
    for t,d in ((u,k),(v,l)):
        if (t[0]!=t[d] or t[-1]!=t[-d-1] or
                np.any(np.unique(t,return_counts=True)[1][1:-1]>d)):
            return current
    p=read_poles(s)
    src=dict(p=p,u=u,v=v,k=k,l=l)
    rev=dict(p=p.transpose(1,0,2),u=v,v=u,k=l,l=k)
    for reverse in (False,True):
        try:
            if reverse:
                r=propose(rev,b[:,:,::-1])
                z=dict(p=r['p'].transpose(1,0,2).copy(),u=r['v'],v=r['u'],k=k,l=l)
            else:
                z=propose(src,b)
            result=audit(src,z,b)
            if not (result['err']<=1.e-5 and result['bound']<=.0009):
                continue
            cost=control_cost(result['p'])
            if cost>=price:
                continue
            updated=surface(k,l,z['u'],z['v'],z['p'],[])
            trial=TopoDS.Face_s(BRepBuilderAPI_Copy(face,False,False).Shape())
            replace(trial,updated,result['err']+1.e-6)
            if BRepCheck_Analyzer(trial).IsValid():
                price=cost
                current=result,result['bound']
        except (ValueError,np.linalg.LinAlgError,FloatingPointError):
            continue
    return current
