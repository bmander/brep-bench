"""Exchange of trimmed tensor-product B-splines on unchanged UV charts."""
import ctypes as ct
import numpy as np
from scipy.interpolate import BSpline
from scipy.sparse import csr_matrix
from scipy.linalg import solveh_banded
from scipy.ndimage import distance_transform_edt
import exchange_spline as ex


def incidence(t,k,grid):
    # The support is nonnegative and positive precisely in its open
    # knot interval. Testing the interior of each common cell suffices.
    m=BSpline.design_matrix((grid[1:]+grid[:-1])*.5,t,k)
    return csr_matrix(m.astype(bool))


def masks(u,v,b):
    x,y=ex.split(u),ex.split(v)
    if b is not None and (b.ndim!=3 or b.shape[1:]!=(4,2) or not len(b)
                          or not np.isfinite(b).all() or np.any(b[:,0]>b[:,1])):
        raise ValueError('invalid trim hulls')
    if b is None:
        active=np.ones((len(x)-1,len(y)-1),bool)
        return x,y,active,active
    live=ex.winding(x,y,b).astype(bool)
    rim=ex.winding(x,y,b,boundary=True).astype(bool)
    return x,y,live,rim


def propose(p,t,k,s,l,x,y,live,rim,inner,edge):
    """Select multiplicities for one direction, grouped by transverse support."""
    grid,cap=np.unique(t,return_counts=True)
    if len(grid)<3:
        return t,p
    # Solve at Chebyshev–Lobatto nodes in each source cell. This is only a proposal.
    nodes=-np.cos(np.linspace(0.,np.pi,k+1))
    xx=np.linspace(grid[:-1],grid[1:],k+1).T
    xx[:,1:-1]=grid[:-1,None]+np.diff(grid)[:,None]*((1+nodes[1:-1])*.5)
    xx=xx.ravel()
    across=incidence(s,l,y)
    active=(csr_matrix(live.reshape(len(grid)-1,2,-1).any(1))@across).toarray()
    valid,groups=np.unique(active.T,axis=0,return_inverse=True)
    src=(BSpline.design_matrix(xx,t,k)@p.reshape(len(p),-1)).reshape(len(xx),-1,3)
    base=[]
    for j,rows in enumerate(valid):
        if not rows.any():continue
        ii=np.flatnonzero(groups==j)
        mask=np.repeat(rows,k+1)
        vals=src[:,ii][mask].reshape(mask.sum(),-1)
        base.append((ii,mask,vals))
    # Direct the refinement with a transverse sample of the actual
    # surface, rather than the potentially much larger pole movement.
    yy=np.linspace(y[:-1],y[1:],4).T.ravel()
    b=BSpline.design_matrix(yy,s,l)
    limits=np.where(rim,edge,np.where(live,inner,np.inf))
    mult=np.ones_like(cap)
    mult[[0,-1]]=k+1
    for step in range(k+6):
        nt=np.repeat(grid,mult)
        if len(nt)>=len(t):break
        design=csr_matrix(BSpline.design_matrix(xx,nt,k))
        sol=np.zeros((design.shape[1],p.shape[1],3))
        for ii,mask,vals in base:
            m=design[mask]
            gram=m.T@m
            bands=np.zeros((k+1,m.shape[1]))
            for h in range(k+1):
                bands[h,:m.shape[1]-h]=gram.diagonal(h)
            bands[0]+=1.e-15
            q=solveh_banded(bands,m.T@vals,lower=True,check_finite=False)
            sol[:,ii]=q.reshape(len(sol),-1,3)
        diff=(design@sol.reshape(len(sol),-1)).reshape(src.shape)-src
        residual=(b@diff.transpose(1,0,2).reshape(p.shape[1],-1))
        err=abs(residual).reshape(len(y)-1,4,len(grid)-1,k+1,3).max((1,4)).transpose(1,2,0)
        cost=np.maximum(err[:,:((k+2)//2)].max(1)/limits[::2],
                        err[:,((k+1)//2):].max(1)/limits[1::2]).max(1)
        if cost.max()<=1:
            return nt,sol
        bad=cost>1
        hit=np.r_[False,bad]|np.r_[bad,False]
        for _ in range(k):
            grow=hit&(mult<cap)
            if grow.any():break
            hit|=np.r_[False,hit[:-1]]|np.r_[hit[1:],False]
        if not grow.any():break
        mult[grow]=np.minimum(cap[grow],mult[grow]+(2 if step<2 else 1))
    return t,p


def audit(z,fit,boxes,inner,edge,depth=8,failures=None):
    u,v,k,l,p=[z[t] for t in ('u','v','k','l','p')]
    if not 0<edge<=inner or not np.isfinite(inner) or not 0<=depth<=10:
        raise ValueError('invalid budget or depth')
    for shape in (z,fit):
        if (shape['k'],shape['l'])!=(k,l) or not (1<=k<=12 and 1<=l<=12):
            raise ValueError('incompatible degrees')
        for name,h in [('u',k),('v',l)]:
            t=shape[name]
            if (t.ndim!=1 or len(t)<2*(h+1) or not np.isfinite(t).all()
                    or np.any(np.diff(t)<0) or t[0]!=t[h] or t[-1]!=t[-h-1]
                    or t[0]>=t[-1] or t[0]!=z[name][0] or t[-1]!=z[name][-1]):
                raise ValueError('incompatible clamped knots')
        if (shape['p'].shape!=(len(shape['u'])-k-1,len(shape['v'])-l-1,3)
                or not np.isfinite(shape['p']).all()):
            raise ValueError('invalid control net')
    x,y,live,rim=masks(u,v,boxes)
    if not live.any() or not rim.any():raise ValueError('empty domain')
    # Explicitly cover the outermost terminal polynomials where trim
    # hulls extend beyond the surface's natural parameter interval.
    for j,g in enumerate((x,y)):
        if boxes is None:continue
        lo,hi=boxes[:,0,j].min(),boxes[:,1,j].max()
        if lo<g[0]:g[0]=lo
        if hi>g[-1]:g[-1]=hi
    def coeff(src):
        a=ex.basis(src['u'],src['k'],x,k,extend=True)
        b=ex.basis(src['v'],src['l'],y,l,extend=True)
        return ex.tensor(a,b,src['p'])
    a,b=coeff(z),coeff(fit)
    limits=np.ascontiguousarray(np.where(rim,edge,np.where(live,inner,0.))/np.sqrt(3))
    expected=((len(x)-1)*(k+1),(len(y)-1)*(l+1),3)
    if (any(buf.shape!=expected or buf.dtype!=np.float64
            or not buf.flags.c_contiguous or not buf.flags.aligned for buf in (a,b))
            or limits.dtype!=np.float64 or np.any(limits[live]<=0)):
        raise ValueError('incompatible coefficient buffers')
    errors=np.empty_like(limits)
    func=ex.KERNEL.trim_tensor_bound
    func.argtypes=[ct.c_size_t]*5+[ct.c_void_p]*4
    func.restype=ct.c_bool
    if not func(*limits.shape,k+1,l+1,depth,a.ctypes.data,b.ctypes.data,limits.ctypes.data,errors.ctypes.data):
        raise ValueError('invalid input')
    if failures is not None:
        failures[:]=errors>limits
    return errors.max()*np.sqrt(3),errors[rim].max()*np.sqrt(3)



def candidate(z,boxes,inner=.00012,edge=2.e-8):
    u,v,k,l,p=[z[t] for t in ('u','v','k','l','p')]
    x,y,live,rim=masks(u,v,boxes)
    if not live.any() or not rim.any():return
    nu,r=propose(p,u,k,v,l,x,y,live,rim,inner*.23,edge*.23)
    nv,q=propose(r.transpose(1,0,2),v,l,nu,k,y,x,live.T,rim.T,inner*.23,edge*.23)
    # Fall back to precision-only reduction if both axis changes
    # together fail the full tensor check.
    for a,b,net in [(nu,nv,q.transpose(1,0,2)),(u,v,p)]:
        aa,bb=incidence(a,k,x),incidence(b,l,y)
        used=(aa.T@csr_matrix(live)@bb).toarray()
        fixed=(aa.T@csr_matrix(rim)@bb).toarray()
        if not used.any():return
        net=net.copy()
        net[~fixed]=np.round(net[~fixed],4 if a is u and b is v else 5)
        net[fixed]=np.round(net[fixed],9)
        if z.get('closed'):
            net[0]=net[-1]=np.round((net[0]+net[-1])*.5,9)
        if not used.all() and not (a is u and b is v):
            ix=distance_transform_edt(~used,return_distances=False,return_indices=True)
            net[~used]=net[tuple(ix[:,~used])]
        if not np.isfinite(net).all():continue
        fit=dict(z,p=net,u=a,v=b)
        for step in range(4):
            failed=np.empty_like(live)
            mx,ed=audit(z,fit,boxes,inner,edge,failures=failed)
            if mx<=inner and ed<=edge:
                return fit,(mx,ed)
            if z.get('closed') or step==3 or failed.sum()>1500:break
            fit=restore(z,fit,failed)
            if fit is None:break
        if a is u and b is v:break


def restore(src,fit,failed):
    """Reinstate original basis functions near rejected cells.

    Insert missing knots in the proposal before overwriting coefficients.
    A pole is copied only after matching its entire k+2 knot window.
    Recheck all cells because the copied poles may influence neighbors.
    """
    from scipy.sparse import eye,diags
    axes=[]
    ids=[]
    changes=[]
    for name,order,hit in [('u','k',failed.any(1)),('v','l',failed.any(0))]:
        k=src[order]
        orig,t=src[name],fit[name]
        span=np.flatnonzero(np.diff(orig))[np.flatnonzero(hit.reshape(-1,2).any(1))]
        windows=span[:,None]-k+np.arange(k+1)
        row=np.unique(windows)
        wanted=np.zeros(len(orig),dtype=bool)
        wanted[(row[:,None]+np.arange(k+2)).ravel()]=True
        grid,old=np.unique(orig,return_counts=True)
        points,counts=np.unique(t,return_counts=True)
        if not np.array_equal(grid,points) or np.any(counts>old):return
        extra=np.repeat(grid,np.where(wanted[np.searchsorted(orig,grid)],old-counts,0))
        # Expand the support on both sides of the failing span. Retain
        # the proposal when this would entail rebuilding most of the net.
        if len(extra)>256:return
        op=eye(len(t)-k-1,format='csr')
        for a in extra:
            n=len(t)-k-1
            j=np.searchsorted(t,a,'right')-1
            weights=np.zeros(n)
            weights[:j-k+1]=1.
            r=np.arange(j-k+1,j+1)
            weights[r]=(a-t[r])/(t[r+k]-t[r])
            op=diags((weights,1.-np.r_[weights[1:],0.]),(0,-1),shape=(n+1,n),format='csr')@op
            t=np.insert(t,j+1,a)
        j=np.searchsorted(t,orig[span],'right')-1
        cols=j[:,None]-k+np.arange(k+1)
        if not np.array_equal(t[cols[:,:,None]+np.arange(k+2)],orig[windows[:,:,None]+np.arange(k+2)]):
            return
        changes.append(op)
        axes.append(t)
        ids.append((span,j,k))
    net=ex.tensor(*changes,fit['p'])
    # Map each failed cell to the overlapping source and target poles.
    target=[]
    source=[]
    for dim,(sp,j,k) in enumerate(ids):
        x=np.flatnonzero(np.diff(src['uv'[dim]]))
        rows=np.searchsorted(sp,x[np.nonzero(failed)[dim]//2])
        source.append(sp[rows,None]-k+np.arange(k+1))
        target.append(j[rows,None]-k+np.arange(k+1))
    net[target[0][:,:,None],target[1][:,None,:]]=src['p'][source[0][:,:,None],source[1][:,None,:]]
    return dict(fit,u=axes[0],v=axes[1],p=net)
