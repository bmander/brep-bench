"""Positive rational grid reduction on a common Bernstein refinement."""
import ctypes as ct
import numpy as np
from scipy.ndimage import distance_transform_edt
from scipy.sparse import eye
import exchange_spline as ex
from patch_partition import reduced_basis
from grid_elimination import domain,occupancy


def homogeneous(z):
    w=z['w'][:,:,None]
    return np.concatenate([z['p']*w,w],axis=2)


def image(a,b,h):
    x=(a@h.reshape(len(h),-1)).reshape(a.shape[0],h.shape[1],4)
    return (b@x.transpose(1,0,2).reshape(h.shape[1],-1)).reshape(b.shape[0],-1,4).transpose(1,0,2)


def validate(z):
    k,l=z['k'],z['l']
    for axis,d in [('u',k),('v',l)]:
        t=z[axis]
        if (not 1<=d<=18 or t.ndim!=1 or len(t)<2*d+2 or not np.isfinite(t).all()
                or t[0]!=t[d] or t[-1]!=t[-d-1] or t[0]>=t[-1] or np.any(np.diff(t)<0)
                or np.any(t[d+1:]<=t[:-d-1])
                or np.any(np.unique(t,return_counts=True)[1][1:-1]>d)):
            raise ValueError('expected clamped knots')
    dims=(len(z['u'])-k-1,len(z['v'])-l-1)
    if (z['p'].shape!=(*dims,3) or z['w'].shape!=dims or not np.isfinite(z['p']).all()
            or not np.isfinite(z['w']).all() or z['w'].min()<=0.):
        raise ValueError('invalid rational net')


def cells(src,q,boxes):
    """Joint comparison including the weight variation on every retained rectangle."""
    validate(src)
    validate(q)
    grids={}
    for axis in 'uv':
        if not np.array_equal(src[axis][[0,-1]],q[axis][[0,-1]]):
            raise ValueError('incompatible intervals')
        grids[axis]=np.union1d(src[axis],q[axis])
    x,y,live,rim=domain(grids,boxes,False)
    if not live.any():raise ValueError('empty domain')
    if boxes is not None:
        for j,g in enumerate([x,y]):
            g[0]=min(g[0],boxes[:,0,j].min())
            g[-1]=max(g[-1],boxes[:,1,j].max())
    k=max(src['k'],q['k'])
    l=max(src['l'],q['l'])
    def extract(z):
        a=ex.basis(z['u'],z['k'],x,k,extend=True)
        b=ex.basis(z['v'],z['l'],y,l,extend=True)
        raw=image(a,b,homogeneous(z))
        patches=raw.reshape(len(x)-1,k+1,len(y)-1,l+1,4).transpose(0,2,1,3,4)
        return np.ascontiguousarray(patches[live],dtype=np.float64)
    a,b=extract(src),extract(q)
    out=np.empty(len(a))
    fn=ex.KERNEL.trim_projected_cells
    fn.argtypes=[ct.c_size_t]*2+[ct.c_void_p]*3
    fn.restype=ct.c_bool
    if not fn(len(a),(k+1)*(l+1),a.ctypes.data,b.ctypes.data,out.ctypes.data):
        raise ValueError('nonpositive or invalid restricted weights')
    err=np.zeros(live.shape)
    err[live]=out
    return err


def candidate(src,boxes,degree,tol,steps=6):
    """Lower the second degree. Bisect only intervals with failed cells."""
    validate(src)
    if not (1<=degree<src['l'] and 0<tol<np.inf):
        raise ValueError('invalid reduction parameters')
    g=np.unique(src['v'])
    h=homogeneous(src)
    a=eye(len(h),format='csr')
    for _ in range(steps):
        if (len(g)-1)*degree+1>=h.shape[1]:break
        b,v=reduced_basis(src['v'],src['l'],degree,breaks=g)
        data=image(a,b,h)
        q=dict(src,l=degree,v=v)
        used,_=occupancy(q,domain(q,boxes,False))
        if not used.any():raise ValueError('empty domain')
        # Copy dormant controls from the nearest supported position.
        # Unused positive weights can all be the unit weight.
        if not used.all():
            ix=distance_transform_edt(~used,return_distances=False,return_indices=True)
            data[~used]=data[tuple(ix[:,~used])]
        if not np.isfinite(data).all() or data[:,:,3].min()<=0.:return
        q['p']=np.round(data[:,:,:3]/data[:,:,3:],11)
        q['w']=np.round(data[:,:,3],13)
        q['w'][~used]=1.
        err=cells(src,q,boxes)
        if err.max()<=tol:
            return q,err.max()
        bad=np.flatnonzero(err.max(axis=0).reshape(-1,2).max(axis=1)>tol)
        g=np.unique(np.r_[g,(g[bad]+g[bad+1])*.5])
