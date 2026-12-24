"""Compare polynomial patches on sampled contact sections in two charts.

The original chart fits all three coordinates over material parameters.
The local graph fits height over a plane. Neither experiment constructs
the inverse trims or sews adjacent patches.
"""
import ctypes as ct
from dataclasses import dataclass
import numpy as np
from numpy.polynomial.chebyshev import chebvander


def obstructions(kernel, samples, degree, tolerance=.001001):
    """Disjoint intervals where a continuous polynomial spline needs knots."""
    data=np.ascontiguousarray(samples,dtype=np.float64)
    if data.ndim!=3 or data.shape[2]!=3 or min(data.shape)<1 or max(data.shape)>8192:
        raise ValueError('expected a grid of 3D samples')
    if not 1<=degree<=12 or not 0<tolerance<np.inf:
        raise ValueError('invalid degree or tolerance')
    fn=kernel.trim_witnesses
    fn.argtypes=[ct.c_size_t]*3+[ct.c_double,ct.c_void_p,ct.c_void_p]
    fn.restype=ct.c_size_t
    m,n=data.shape[:2]
    out=np.zeros((n,3),np.uintp)
    count=fn(m,n,degree,tolerance,data.ctypes.data,out.ctypes.data)
    return out[:count].copy()


def cloud(grid):
    """NaN marks samples outside the tested domain."""
    if grid.ndim!=3 or grid.shape[-1]!=3:
        raise ValueError('expected a grid of 3D samples')
    ok=np.isfinite(grid).all(2)
    return (np.argwhere(ok)+.5)/grid.shape[:2],grid[ok]


def design(uv,degrees):
    x,y=[chebvander(u,d) for u,d in zip(uv.T,degrees)]
    return (x[:,:,None]*y[:,None,:]).reshape(len(x),-1)


@dataclass
class Patch:
    origin: np.ndarray
    frame: np.ndarray
    center: np.ndarray
    scale: np.ndarray
    degrees: tuple
    poles: np.ndarray

    def residual(self,u,p):
        if not len(u):
            return np.empty(0)
        local=(p-self.origin)@self.frame
        graph=local.shape[1]==3 and self.poles.shape[1]==1
        xy=local[:,:2] if graph else u
        target=local[:,2:] if graph else local
        a=design((xy-self.center)/self.scale,self.degrees)
        return np.linalg.norm(a@self.poles-target,axis=1)


def fit(uv,points,graph,degree):
    """Fit a single patch. A planar rotation is an isometry."""
    origin=points.mean(0)
    p=points-origin
    frame=np.eye(3)
    if graph:
        frame=np.linalg.eigh(p.T@p)[1][:,::-1].copy()
        local=p@frame
        xy=local[:,:2]
        target=local[:,2:]
    else:
        xy,target=uv,p
    center=(xy.max(0)+xy.min(0))/2
    scale=np.abs(xy-center).max(0)
    scale[scale==0]=1.
    t=(xy-center)/scale
    degrees=tuple(min(degree,max(1,len(np.unique(a))-1)) for a in xy.T)
    a=design(t,degrees)
    net=np.linalg.lstsq(a,target,rcond=1.e-11)[0]
    return Patch(origin,frame,center,scale,degrees,net),np.linalg.norm(a@net-target,axis=1)


def decompose(train,holdout,*,graph,degree=5,budget=.0003):
    """Compare adaptive fits. The holdout never selects cuts or degrees.

    Take the longest remaining interval in the original normalized chart.
    Keep both halves of every cut disjoint and account for uncovered
    validation samples, including those falling outside a fitted graph.
    """
    if not 1<=degree<=12 or not 0<budget<np.inf:
        raise ValueError('invalid degree or budget')
    u,p=cloud(train)
    v,q=cloud(holdout)
    if not len(u) or not len(v):
        raise ValueError('no samples')
    errors=np.full(len(v),np.inf)
    patches=[]
    def visit(ix,jx,lo,hi):
        if not len(ix):return
        x=u[ix]
        patch,res=fit(x,p[ix],graph,degree)
        if res.max()<=budget or len(ix)==1:
            patches.append((lo,hi,patch,float(res.max())))
            errors[jx]=patch.residual(v[jx],q[jx])
            return
        axis=np.ptp(x,axis=0).argmax()
        cut=(x[:,axis].min()+x[:,axis].max())/2
        left=x[:,axis]<cut
        if not left.any() or left.all():
            raise ValueError('cannot separate samples')
        test=v[jx,axis]<cut
        a,b=lo.copy(),hi.copy()
        a[axis]=b[axis]=cut
        visit(ix[left],jx[test],lo,b)
        visit(ix[~left],jx[~test],a,hi)
    visit(np.arange(len(u)),np.arange(len(v)),np.zeros(2),np.ones(2))
    return patches,errors


def graph_atlas(train,validation,*,degree=5,budget=.0003,domains=None,tree=None):
    """Split in physical space, allowing narrow parameter strips to turn.

    An atlas here is a collection of independent polynomial supports. The
    binary spatial cuts assign samples only. They do not sew the supports.
    Penalize high powers in a poorly sampled direction by scaling both
    local coordinates by the same radius before a truncated SVD.
    """
    if not 1<=degree<=12 or not 0<budget<np.inf:
        raise ValueError('invalid degree or budget')
    p,q=[np.asarray(x,dtype=float) for x in (train,validation)]
    if any(x.ndim!=2 or x.shape[1]!=3 or not len(x) or
           not np.isfinite(x).all() for x in [p,q]):
        raise ValueError('expected finite 3D samples')
    if domains is not None:
        u,v=domains
        if any(x.shape!=(len(y),2) or not np.isfinite(x).all()
               for x,y in ((u,p),(v,q))):
            raise ValueError('expected corresponding UV coordinates')
    errors=np.full(len(q),np.inf)
    patches=[]
    # Optional prefix tree. Branches store a plane in XYZ or a UV cut.
    # A leaf stores the index of its fitted polynomial.
    def visit(ix,jx):
        origin=p[ix].mean(0)
        z=p[ix]-origin
        frame=np.linalg.eigh(z.T@z)[1][:,::-1].copy()
        local=z@frame
        test=(q[jx]-origin)@frame
        lo,hi=local[:,:2].min(0),local[:,:2].max(0)
        center=(lo+hi)/2
        scale=max((hi-lo).max()/2,1.e-12)
        # Subsample only the regression system. Check all training values.
        # At most 2048 points enter one least-squares solve.
        idx=np.linspace(0,len(ix)-1,min(2048,len(ix)),dtype=int)
        t=(local[idx,:2]-center)/scale
        d=min(degree,max(1,int(np.sqrt(len(ix)/2))-1))
        a=design(t,(d,d))
        coeff=np.linalg.lstsq(a,local[idx,2:],rcond=1.e-8)[0]
        patch=Patch(origin,frame,center,np.full(2,scale),(d,d),coeff)
        if np.abs((a@coeff)[:,0]-local[idx,2]).max()<=budget:
            err=patch.residual(p[ix],p[ix])
            if err.max()<=budget:
                if tree is not None:tree.append(('leaf',len(patches)))
                patches.append((patch,len(ix),float(err.max())))
                errors[jx]=patch.residual(q[jx],q[jx])
                return
        if domains is None:
            left=local[:,0]<center[0]
            check=test[:,0]<center[0]
            if tree is not None:tree.append(('space',frame[:,0].tolist(),float(origin@frame[:,0]+center[0])))
        else:
            # Avoid assigning distinct lobes to the same chart solely
            # because they come close in space. Split in UV along the
            # direction explaining most of the local spatial variation.
            xy=u[ix]
            offset=xy-xy.mean(0)
            norm=np.linalg.norm(offset,axis=0)
            scores=np.linalg.norm(offset.T@z,axis=1)/np.maximum(norm,1.e-15)
            width=np.ptp(xy,axis=0)
            axis=np.argmax(np.where(width>0,scores,-1))
            cut=xy[:,axis].min()+width[axis]/2
            left=xy[:,axis]<cut
            check=v[jx,axis]<cut
            if tree is not None:tree.append(('uv',int(axis),float(cut)))
        if not left.any() or left.all():
            raise ValueError('cannot separate samples')
        visit(ix[left],jx[check])
        visit(ix[~left],jx[~check])
    visit(np.arange(len(p)),np.arange(len(q)))
    return patches,errors
