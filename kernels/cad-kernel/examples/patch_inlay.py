"""Independent rectangular patches on clamped polynomial STEP supports.

Only interior knot intervals disjoint from all original trim hulls are
eligible. All tolerances are in mm. The caller must separately validate
the sewn assembly and readback, including the new shared edge curves.
"""
import ctypes as ct

import numpy as np
from scipy.interpolate import BSpline

from seam_reduction import compare
from tensor_reduction import masks, propose, audit
import exchange_spline as ex


def rectangle(z, boxes):
    """Select a single free rectangle by count of strictly internal poles."""
    u,v,k,l,p = (z[t] for t in ('u','v','k','l','p'))
    if (boxes is None or z.get('closed') or z.get('rational')
            or not 1 <= k <= 12 or not 1 <= l <= 12
            or p.shape != (len(u)-k-1,len(v)-l-1,3)
            or not np.isfinite(p).all()):
        raise ValueError('expected clamped polynomial net with trim hulls')
    offsets = []
    for t,d in ((u,k),(v,l)):
        values, starts, counts = np.unique(t, return_index=True, return_counts=True)
        if (t.ndim != 1 or not 2 <= len(values) <= 8193
                or not np.isfinite(t).all() or np.any(np.diff(t)<0)
                or counts[0] != d+1 or counts[-1] != d+1 or np.any(counts[1:-1]>d)):
            raise ValueError('expected continuous clamped knot vector')
        offsets.append(np.ascontiguousarray(np.c_[starts,starts+counts],dtype=np.uintp))
    x,y,live,rim = masks(u,v,boxes)
    nx,ny = len(x)//2,len(y)//2
    free = (live & ~rim).reshape(nx,2,ny,2).all((1,3))
    # A tile cannot touch a chart endpoint, even on an extrapolated trim.
    free[[0,-1],:] = False
    free[:,[0,-1]] = False
    mask = np.ascontiguousarray(free,dtype=np.uint8)
    out = np.zeros(5,dtype=np.uintp)
    fn = ex.KERNEL.trim_inlay
    fn.argtypes = [ct.c_size_t]*4+[ct.c_void_p]*4
    fn.restype = ct.c_bool
    if not fn(nx,ny,k,l,mask.ctypes.data,offsets[0].ctypes.data,
              offsets[1].ctypes.data,out.ctypes.data):
        raise ValueError('invalid knot windows')
    area,i,h,j,r = map(int,out)
    if not area:
        return None
    if not (0<i<h<nx and 0<j<r<ny and free[i:h,j:r].all()):
        raise ValueError('invalid rectangle')
    return area, np.array([x[[2*i,2*h]],y[[2*j,2*r]]])


def clear(z, rect):
    """Coarsen hidden poles only. Their entire open support must be in the hole."""
    p = z['p'].copy()
    changed = []
    for name,k,(lo,hi) in zip('uv',[z['k'],z['l']],rect,strict=True):
        t = z[name]
        if not (t[0]<lo<hi<t[-1] and lo in t and hi in t):
            raise ValueError('expected interior knot cuts')
        changed.append(np.flatnonzero((t[:-k-1]>=lo)&(t[k+1:]<=hi)))

    def representatives(ids):
        n = min(16,len(ids))
        subset = ids[np.rint(np.linspace(0,len(ids)-1,n)).astype(int)]
        return subset[np.rint(np.linspace(0,n-1,len(ids))).astype(int)]

    i,j = changed
    p[np.ix_(i,j)] = p[np.ix_(representatives(i),representatives(j))]
    return p


def restrict(t,k,p,lo,hi):
    """Insert the two cuts to full multiplicity, then take just that block."""
    if not (t[0]<lo<hi<t[-1] and lo in t and hi in t):
        raise ValueError('expected interior knot cuts')
    spline = BSpline(t,p,k)
    for a in (lo,hi):
        spline = spline.insert_knot(a,int(k+1-np.count_nonzero(t==a)))
    i,j = np.searchsorted(spline.t,[lo,hi])
    return spline.t[i:j+k+1],spline.c[i:j]


def tile(z,box):
    k,l = z['k'],z['l']
    u,p = restrict(z['u'],k,z['p'],*box[0])
    v,q = restrict(z['v'],l,p.transpose(1,0,2),*box[1])
    return dict(u=u,v=v,p=q.transpose(1,0,2),k=k,l=l)


def sides(s):
    """Four fixed boundary curves in increasing knot order, bottom first."""
    p = s['p']
    return [(s['u'],s['k'],p[:,0]), (s['v'],s['l'],p[-1]),
            (s['u'],s['k'],p[:,-1]), (s['v'],s['l'],p[0])]


def gap(a,c):
    err = []
    for (u,k,p),(v,l,q) in zip(sides(a),sides(c),strict=True):
        result = compare(u,k,p,v,l,q)
        if result is None:
            raise ValueError('incompatible seam')
        err.append(np.linalg.norm(result[1],axis=1).max())
    return max(err)


def propose_tile(a):
    """Propose in both directions and measure the complete serialized-precision net."""
    u,v,k,l,p = (a[t] for t in ('u','v','k','l','p'))
    x,y = ex.split(u),ex.split(v)
    full = np.ones((len(x)-1,len(y)-1),bool)
    tol = .000115*.3
    s,r = propose(p,u,k,v,l,x,y,full,full,tol,tol)
    t,q = propose(r.transpose(1,0,2),v,l,s,k,y,x,full.T,full.T,tol,tol)
    c = dict(u=s,v=t,k=k,l=l,p=np.round(q.transpose(1,0,2),6))
    for i in (0,-1):
        for j in (0,-1):
            c['p'][i,j] = p[i,j]
    return c,audit(a,c,None,.00012,.00012)[0],gap(a,c)
