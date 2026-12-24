"""Budgeted exchange of polynomial surfaces. Coordinates are in mm."""
import ctypes as ct
import numpy as np
from scipy.linalg import solveh_banded
from scipy.sparse import csr_matrix, coo_matrix
from scipy.sparse.linalg import spsolve
from trim_sampling import KERNEL

def basis(t,k,breaks,degree,*,extend=False):
    """Sparse restriction to the Bernstein basis, including degree elevation."""
    if KERNEL is None or not hasattr(KERNEL, 'trim_blossom'):
        raise RuntimeError('rebuild the trim_kernel release example')
    if np.ndim(t)!=1 or np.ndim(breaks)!=1 or not 1<=k<=degree<=18 or len(breaks)<2:
        raise ValueError('invalid blossom inputs')
    n=len(breaks)-1
    t,breaks=[np.ascontiguousarray(x,dtype=float) for x in (t,breaks)]
    k,degree=int(k),int(degree)
    first=np.empty(n,dtype=np.uintp)
    a=np.empty((n,degree+1,k+1))
    fn=KERNEL.trim_blossom_extended if extend else KERNEL.trim_blossom
    fn.argtypes=[ct.c_size_t]*4+[ct.c_void_p]*4
    fn.restype=ct.c_bool
    if not fn(len(t),k,degree,n,t.ctypes.data,breaks.ctypes.data,first.ctypes.data,a.ctypes.data):
        raise ValueError('incompatible extraction grid')
    cols=first.astype(int)[:,None,None]+np.arange(k+1)
    cols=np.broadcast_to(cols,a.shape).ravel()
    mat=csr_matrix((a.ravel(),cols,np.arange(0,a.size+1,k+1)),shape=(n*(degree+1),len(t)-k-1))
    mat.eliminate_zeros()
    return mat

def tensor(a,b,p):
    t=(a@p.reshape(len(p),-1)).reshape(a.shape[0],p.shape[1],3)
    return np.ascontiguousarray((b@t.transpose(1,0,2).reshape(t.shape[1],-1)).reshape(b.shape[0],-1,3).transpose(1,0,2))

def projected(boxes,x,y):
    # A pcurve can run entirely outside the parameter rectangle. Its
    # extrapolation still uses the terminal knot cell. Include that cell
    # in the mask, retaining the original chord for the winding test.
    result=boxes.copy()
    result[:,:2]=np.clip(boxes[:,:2],[x[0],y[0]],[x[-1],y[-1]])
    return result


def cells(x,y,boxes):
    """Trimmed domain in local unit cells, conservative for closed bounded wires."""
    if not len(boxes):
        return np.ones((len(x)-1,len(y)-1),np.uint8)
    boxes=projected(boxes,x,y)
    def sweep(b,c,j):
        bounds=boxes[:,:,j]
        across=boxes[:,:,1-j]
        keep=np.zeros((len(b)-1,len(c)-1),bool)
        pad=1e-12*max(1.,np.abs(b).max(),np.abs(c).max())
        for i,(l,r) in enumerate(zip(b,b[1:])):
            ids=(bounds[:,0]<=r+pad)&(bounds[:,1]>=l-pad)
            if ids.any():
                keep[i]=(c[:-1]<=across[ids,1].max()+pad)&(c[1:]>=across[ids,0].min()-pad)
        return keep
    return np.ascontiguousarray(sweep(x,y,0)&sweep(y,x,1).T,dtype=np.uint8)

def errors(a,b,mask):
    n,m=mask.shape
    if not n or not m:
        raise ValueError("empty parameter grid")
    p,q=a.shape[0]//n,a.shape[1]//m
    if (not p or not q or a.shape!=b.shape or a.shape!=(n*p,m*q,3) or mask.dtype!=np.uint8
            or any(z.dtype!=np.float64 for z in [a,b])
            or not all(z.flags.c_contiguous for z in [a,b,mask])):
        raise ValueError('incompatible coefficient buffers')
    f=KERNEL.trim_coeff_error
    f.argtypes=[ct.c_size_t]*4+[ct.c_void_p]*4
    f.restype=None
    out=np.empty((n,m))
    f(n,m,p,q,a.ctypes.data,b.ctypes.data,mask.ctypes.data,out.ctypes.data)
    return out

def products(a,n,k):
    # One Gram matrix per parameter interval, stored by nonempty band.
    m=a.shape[1]
    r=a.shape[0]//n
    starts=np.arange(m)[:,None]+np.arange(-k,k+1)
    row,col=np.where((starts>=0)&(starts<m))
    col=starts[row,col]
    block=a[:,row].multiply(a[:,col]).tocoo()
    return csr_matrix((block.data,(block.col,block.row//r)),(len(row),n)),row,col

def fit(a,b,rhs,mask,du,dv):
    x,y=a.shape[1],b.shape[1]
    if mask.all():
        g=(a.T@a).toarray()
        h=(b.T@b).toarray()
        t=np.linalg.solve(g,rhs.reshape(x,-1)).reshape(x,y,3)
        return np.linalg.solve(h,t.transpose(1,0,2).reshape(y,-1)).reshape(y,x,3).transpose(1,0,2)
    gx,i,j=products(a,mask.shape[0],du)
    gy,k,l=products(b,mask.shape[1],dv)
    cross=(gx@csr_matrix(mask)@gy.T).tocoo()
    normal=coo_matrix((cross.data,(i[cross.row]*y+k[cross.col],j[cross.row]*y+l[cross.col])),(x*y,x*y)).tocsc()
    diag=normal.diagonal()
    normal.setdiag(diag+1e-13*max(1.,diag.max()))
    return spsolve(normal,rhs.reshape(-1,3),permc_spec='MMD_AT_PLUS_A').reshape(x,y,3)

def refine(counts, bad, degree):
    selected=np.flatnonzero(counts)
    result=counts.copy()
    for i,j in zip(selected,selected[1:]):
        if bad[i:j].any():
            if j>i+1:
                result[(i+j)//2]=1
            else:
                for l in [i,j]:
                    if 0<l<len(counts)-1:
                        result[l]=min(degree,counts[l]+1)
    return result

def simplify(p,u,v,k,l,boxes,tol=1.5e-7):
    k,l=int(k),int(l)
    x,y=np.unique(u),np.unique(v)
    du,dv=min(5,k),min(5,l)
    mask=cells(x,y,boxes)
    if not mask.any():return
    aa=basis(u,k,x,k)
    bb=basis(v,l,y,l)
    src=tensor(aa,bb,p)
    weighted=src.copy().reshape(len(x)-1,k+1,len(y)-1,l+1,3)
    weighted*=mask[:,None,:,None,None]
    weighted=weighted.reshape(src.shape)
    cx,cy=np.zeros(len(x),int),np.zeros(len(y),int)
    cx[[0,-1]]=du+1
    cy[[0,-1]]=dv+1
    for _ in range(25):
        tx,ty=np.repeat(x,cx),np.repeat(y,cy)
        size=(len(tx)-du-1)*(len(ty)-dv-1)
        if size*3>=p.size or (not mask.all() and size>15000):return
        a=basis(tx,du,x,k)
        b=basis(ty,dv,y,l)
        result=fit(a,b,tensor(a.T,b.T,weighted),mask,du,dv)
        if not np.isfinite(result).all():return
        candidate=tensor(a,b,result)
        err=errors(src,candidate,mask)
        bad=err>tol/np.sqrt(3)
        if not bad.any():
            return dict(p=result,u=tx,v=ty,k=du,l=dv,err=err.max()*np.sqrt(3),coverage=mask.mean())
        a1=refine(cx,bad.any(1),du)
        b1=refine(cy,bad.any(0),dv)
        if np.array_equal(a1,cx) and np.array_equal(b1,cy):return
        cx,cy=a1,b1


def solve(a, rhs,k):
    gram=a.T@a
    bands=np.zeros((k+1,gram.shape[0]))
    for d in range(k+1):
        bands[d,:gram.shape[0]-d]=gram.diagonal(d)
    return solveh_banded(bands,rhs,lower=True,check_finite=False)

def axis(x,k,degree,src,tol):
    c=np.zeros(len(x),int)
    c[[0,-1]]=degree+1
    mat=src.reshape(len(src),-1)
    # Guide refinement on representative sections. Only a full net can pass.
    inds=np.linspace(0,src.shape[1]-1,min(28,src.shape[1])).astype(int)
    sample=src[:,inds].reshape(len(src),-1)
    for j in range(30):
        t=np.repeat(x,c)
        a=basis(t,degree,x,k)
        def trial(z):
            sol=solve(a,a.T@z,degree)
            err=np.max(abs(a@sol-z).reshape(len(x)-1,-1),1)
            return sol,err
        _,d=trial(sample)
        if d.max()<tol:
            p,d=trial(mat)
            if d.max()<tol:return t,p.reshape(a.shape[1],src.shape[1],3),d.max()
        nxt=refine(c,d>=tol,degree)
        if np.array_equal(c,nxt):break
        c=nxt

def unmasked(p,u,v,k,l,tol=1.5e-7,periodic=False):
    k,l=int(k),int(l)
    x,y=np.unique(u),np.unique(v)
    lim=tol/(2*np.sqrt(3))
    def compress(p,t,br,k):
        a=basis(t,k,br,k)
        src=(a@p.reshape(len(p),-1)).reshape(a.shape[0],p.shape[1],3)
        best=(t,p,0.,k)
        for degree in sorted(set([min(k,5),min(k,8),k])):
            z=axis(br,k,degree,src,lim)
            if z and len(z[1])<len(best[1]):
                best=(*z,degree)
        return best
    tx,p1,e,du=compress(p,u,x,k)
    ty,p2,h,dv=compress(p1.transpose(1,0,2),v,y,l)
    q=p2.transpose(1,0,2).copy()
    if periodic:
        mid=(q[0]+q[-1])/2
        h+=np.max(abs(mid-q[0]))
        q[0]=q[-1]=mid
    if q.size<p.size and (e+h)*np.sqrt(3)<=tol:
        return dict(p=q,u=tx,v=ty,k=du,l=dv,err=(e+h)*np.sqrt(3),coverage=1.)

def winding(x,y,boxes,*,boundary=False):
    # Include every cell touching a boundary box. Else replace each span
    # by its chord inside that box, preserving winding at the query point.
    a,b=(x[:-1]+x[1:])/2,(y[:-1]+y[1:])/2
    mask=np.zeros((len(a),len(b)),bool)
    x0,y0=boxes[:,2].T
    x1,y1=boxes[:,3].T
    for i,h in enumerate(b if not boundary else []):
        cross=(y0>h)!=(y1>h)
        intersections=(x0[cross]+(x1[cross]-x0[cross])*(h-y0[cross])/(y1[cross]-y0[cross]))
        mask[:,i]=np.searchsorted(np.sort(intersections),a)%2!=0
    r=1.e-12*max(1.,np.max(abs(boxes)))
    boxes=projected(boxes,x,y)
    l=np.searchsorted(x[1:],boxes[:,0,0]-r)
    u=np.searchsorted(x[:-1],boxes[:,1,0]+r,'right')
    d=np.searchsorted(y[1:],boxes[:,0,1]-r)
    t=np.searchsorted(y[:-1],boxes[:,1,1]+r,'right')
    for i,j,k,m in zip(l,u,d,t):mask[i:j,k:m]=True
    return mask.astype(np.uint8)

def split(t):
    a=np.unique(t)
    return np.sort(np.r_[a,(a[1:]+a[:-1])/2])

def fit_direction(t,k,p,mask,b,eps):
    """Group transverse poles by identical active half-spans.

    Fit once per group. A span must pass for every pole whose transverse
    basis function is nonzero anywhere in a retained cell.
    """
    x=np.unique(t)
    A=basis(t,k,split(t),k)
    full=(A@p.reshape(len(p),-1)).reshape(A.shape[0],p.shape[1],3)
    hits=(csr_matrix(mask)@csr_matrix(b.astype(bool))).toarray()
    c=np.ones(len(x),int)
    c[[0,-1]]=k+1
    for step in range(k+3):
        nt=np.repeat(x,c)
        if len(nt)>=len(t):break
        a=basis(nt,k,split(t),k)
        sol=np.zeros((a.shape[1],p.shape[1],3))
        worst=np.zeros(2*(len(x)-1))
        groups,indices=np.unique(hits.T,axis=0,return_inverse=True)
        for ii,valid in enumerate(groups):
            if not valid.any():continue
            j=np.flatnonzero(indices==ii)
            keep=np.repeat(valid,k+1)
            m=a[keep]
            v=full[:,j][keep].reshape(m.shape[0],-1)
            y=m.T@v
            if not valid.all():
                mat=m.T@m
                mat.setdiag(mat.diagonal()+1.e-13)
                bands=np.zeros((k+1,mat.shape[0]))
                for r in range(k+1):
                    bands[r,:mat.shape[0]-r]=mat.diagonal(r)
                q=solveh_banded(bands,y,lower=True)
            else:q=solve(m,y,k)
            sol[:,j]=q.reshape(q.shape[0],len(j),3)
            e=abs(m@q-v).reshape(valid.sum(),-1).max(1)
            worst[valid]=np.maximum(worst[valid],e)
        bad=(worst>eps).reshape(-1,2).any(1)
        if not bad.any():return nt,sol,worst.max()
        c[1:-1]=np.minimum(k,c[1:-1]+2*(bad[1:]|bad[:-1]))
    return t,p,0.
def incidence(t,k):
    s=basis(t,k,split(t),k)
    rows,cols=s.nonzero()
    shape=(s.shape[0]//(k+1),s.shape[1])
    hits=csr_matrix((np.ones(len(rows)),(rows//(k+1),cols)),shape=shape)
    return (hits>0).toarray()

def local_fit(p,u,v,k,l,boxes):
    """Protect all trim cells at native accuracy, then round only the interior."""
    x,y=split(u),split(v)
    mask=winding(x,y,boxes).astype(bool)
    if not mask.any():
        return
    nu,q,e=fit_direction(u,k,p,mask,incidence(v,l),4.e-8)
    nv,r,f=fit_direction(v,l,q.transpose(1,0,2),mask.T,incidence(nu,k),4.e-8)
    s=r.transpose(1,0,2).copy()
    if not np.isfinite(s).all():
        return
    def support(cells):
        return (csr_matrix(incidence(nu,k).T) @ csr_matrix(cells)
                @ csr_matrix(incidence(nv,l))).toarray().astype(bool)
    active=support(mask)
    if not active.any():
        return
    fixed=support(winding(x,y,boxes,boundary=True).astype(bool))
    # No control point affecting a boundary cell is changed by this pass.
    # The two grid sizes cost at most 0.00045 mm per component together.
    interior=active & ~fixed
    fine=np.round(s[interior],4)
    coarse=np.round(fine,3)
    s[interior]=np.where(abs(coarse-fine)<.00041,coarse,fine)
    if not active.all():
        # Extend with nearby active values. A common remote placeholder
        # causes spurious ray hits in solid orientation on STEP import.
        from scipy.ndimage import distance_transform_edt
        idx=distance_transform_edt(~active,return_distances=False,return_indices=True)
        s[~active]=s[tuple(idx[:,~active])]
    return dict(p=s,u=nu,v=nv,k=k,l=l,err=(e+f)*1.733,coverage=mask.mean())


def extension(grid,degree,intervals):
    """Growth in absolute Bernstein weight outside a clamped domain."""
    scale=np.ones(len(grid)-1)
    for i,distance in ((0,grid[0]-intervals[:,0].min()),
                       (-1,intervals[:,1].max()-grid[-1])):
        if distance>0:
            width=np.diff(grid)[i]
            scale[i]=max(scale[i],(1+2*distance/width)**degree)
    return scale


def audit(original,candidate,x,y,mask,boxes=None,*,extend=False):
    """Independently re-extract both final tensor nets, in bounded batches."""
    k,l=original['k'],original['l']
    def matrices(a):
        return (basis(a['u'],a['k'],x,k,extend=extend),
                basis(a['v'],a['l'],y,l,extend=extend),a['p'])
    a,b=matrices(original),matrices(candidate)
    if boxes is not None:
        ex=extension(x,k,boxes[:,:,0])
        ey=extension(y,l,boxes[:,:,1])
    worst=0.
    for start in range(0,len(x)-1,20):
        w=mask[start:start+20]
        def data(o):
            return tensor(o[0][start*(k+1):(start+len(w))*(k+1)],o[1],o[2])
        delta=errors(data(a),data(b),w)
        if boxes is not None:
            delta*=ex[start:start+len(w),None]*ey
        if not np.isfinite(delta).all():
            return np.inf
        worst=max(worst,delta.max())
    return worst*np.sqrt(3)
