"""Low-degree approximation on a dyadic refinement of native tensor spans."""
import numpy as np
from patch_partition import reduced_basis
import exchange_spline as ex


def axis(t, k, p, degree, goal=4.e-5):
    # Limit the temporary coefficient differences to a strip of grid cells.
    # These tests only propose knots. Always re-extract the final net.
    flat = np.ascontiguousarray(p).reshape(len(p), -1)
    grid = np.unique(t)
    if (degree >= k or t[k] != t[0] or t[-k-1] != t[-1] or
            np.any(np.unique(t, return_counts=True)[1][1:-1] > k)):
        return None
    for _ in range(6):
        if degree*(len(grid)-1)+1 >= len(p):
            return None
        op, knots = reduced_basis(t, k, degree, breaks=grid)
        midpoint = (grid[:-1]+grid[1:])*.5
        if np.any((midpoint <= grid[:-1]) | (midpoint >= grid[1:])):
            return None
        half = np.sort(np.r_[grid,midpoint])
        diff = ex.basis(t,k,half,k) - ex.basis(knots,degree,half,k) @ op
        bad = []
        rows = 2*(k+1)
        strip = max(1, min(64, 2_000_000//(rows*flat.shape[1])))
        for i in range(0,len(grid)-1,strip):
            delta = diff[i*rows:(i+strip)*rows] @ flat
            errs = np.max(np.abs(delta.reshape(-1,rows*flat.shape[1])), axis=1)
            bad.extend((np.flatnonzero(~(errs<=goal))+i).tolist())
        if not bad:
            return op, knots
        grid = np.sort(np.r_[grid,midpoint[bad]])
    return None


def lower(face, s, limit=.00018):
    from compact_step import boxes, knots, read_poles, surface
    from step_condition import endpoints, corrections
    from OCP.Geom import Geom_BSplineSurface
    if not isinstance(s, Geom_BSplineSurface) or not face.Location().IsIdentity():
        return None
    if s.IsURational() or s.IsVRational() or s.IsUPeriodic() or s.IsVPeriodic():
        return None
    k, l = s.UDegree(), s.VDegree()
    if min(k,l) < 5 or max(k,l)>12:
        return None
    info = endpoints(face)
    if info is None:
        return None
    u, v = knots(s.UKnotSequence()), knots(s.VKnotSequence())
    p = read_poles(s)
    a = axis(u,k,p,3)
    if a is None:
        return None
    left, tu = a
    first = (left @ p.reshape(len(p),-1)).reshape(left.shape[0],-1,3)
    b = axis(v,l,first.transpose(1,0,2),4)
    if b is None:
        return None
    right, tv = b
    hull = boxes(face,True)
    if hull is None:
        return None
    q = ex.tensor(left,right,p)
    src = dict(u=u,v=v,k=k,l=l,p=p)
    candidate = dict(u=tu,v=tv,k=3,l=4,p=q)
    x,y = ex.split(tu),ex.split(tv)
    mask = np.ones((len(x)-1,len(y)-1), dtype=np.uint8)
    err = ex.audit(src,candidate,x,y,mask,hull)
    if not err<=limit:
        return None
    z = surface(3,4,tu,tv,q,[])
    correction = corrections(z,info[0],face,limit-err)
    if correction is not None:
        z,bound = correction
        err += bound
    return z, err
