"""Bounded common-parameter simplification of polynomial STEP trims."""
import ctypes as ct
from dataclasses import dataclass
import numpy as np
from trim_sampling import KERNEL


@dataclass
class SurfaceBounds:
    lo: np.ndarray
    hi: np.ndarray
    speed: np.ndarray

    def covers(self, points):
        return np.all((points >= self.lo) & (points <= self.hi))


def support_bounds(net, degrees, knots):
    """Convex-hull derivative bounds on a clamped polynomial support."""
    if net.ndim != 3 or net.shape[2] != 3 or not np.isfinite(net).all():
        raise ValueError('invalid control net')
    speed = []
    for j, (p, t) in enumerate(zip(degrees, knots, strict=True)):
        n = net.shape[j]
        if (not 1 <= p < n or len(t) != n+p+1 or not np.isfinite(t).all()
                or np.any(np.diff(t) < 0) or t[p] != t[0] or t[n] != t[-1]):
            raise ValueError('expected clamped polynomial spline')
        dt = t[p+1:n+p] - t[1:n]
        if np.any(dt <= 0):
            raise ValueError('discontinuous support')
        delta = np.diff(np.moveaxis(net, j, 0), axis=0)
        speed.append(p * (np.linalg.norm(delta, axis=2).max(axis=1) / dt).max())
    return SurfaceBounds(np.array([t[0] for t in knots]), np.array([t[-1] for t in knots]),
                         np.array(speed))


def compare(t, p, points, u, k, candidate=None):
    """Return endpoint-constrained fit and component bounds by source interval.

    With a candidate, only audit the supplied coefficients. A zero third
    component lets the same kernel handle planar parameter curves.
    """
    t, u = [np.ascontiguousarray(v, dtype=np.float64) for v in (t, u)]
    points = np.asarray(points, dtype=np.float64)
    if (t.ndim != 1 or u.ndim != 1 or points.ndim != 2 or points.shape[1] not in (2, 3)
            or not 1 <= p <= 16 or not 1 <= k <= 16 or len(t) != len(points)+p+1
            or len(u) < 2*k+2):
        raise ValueError('invalid seam buffers')
    dim = points.shape[1]
    src = np.zeros((len(points), 3))
    src[:, :dim] = points
    out = np.zeros((len(u)-k-1, 3))
    if candidate is not None:
        if candidate.shape != (len(out), dim):
            raise ValueError('invalid candidate')
        out[:, :dim] = candidate
    err = np.empty((len(t)-1, 3))
    fn = KERNEL.trim_seam
    n, a = ct.c_size_t, ct.c_void_p
    fn.argtypes = [n,n,a,a,n,n,a,a,a,ct.c_bool]
    fn.restype = ct.c_bool
    if not fn(len(t), int(p), t.ctypes.data, src.ctypes.data,
              len(u), int(k), u.ctypes.data, out.ctypes.data, err.ctypes.data,
              candidate is not None):
        return None
    return out[:, :dim], err[:, :dim]


def reduce_curve(t, p, points, limit, surface=None):
    """Try adaptive knot multiplicities, adding source breaks where bounds fail.

    The domain and endpoints are fixed. All candidates are compared
    directly to the input, never to a previous approximation.
    """
    if not hasattr(KERNEL, 'trim_seam'):
        raise RuntimeError('rebuild the release trim kernel')
    if (not 0 < limit <= .001 or not np.isfinite(points).all()
            or len(t) != len(points)+p+1 or not 1 <= p <= 16
            or (points.shape[1] == 3 and surface is not None)):
        raise ValueError('invalid budget or poles')
    local = hasattr(surface, 'cost')
    if points.shape[1] == 2 and (surface is None or (not local and not surface.covers(points))):
        return None
    def physical(bounds):
        if surface is None:
            return np.linalg.norm(bounds, axis=1)
        return surface.cost(bounds) if local else bounds @ surface.speed

    grid, idx = np.unique(t, return_index=True)
    if len(grid) < 2:
        return None
    spans = idx[1:]-1
    source_mult = np.diff(np.r_[idx, len(t)])
    best = None
    size = len(points)
    for k in dict.fromkeys((min(p, 5), 3 if p > 3 else 5, min(p, 8), p)):
        # Preserve isolated tangent breaks. A chain of fully repeated
        # breaks often encodes a smooth curve in piecewise Bezier form.
        # Let the error test rediscover only the necessary ones.
        mult = np.zeros(len(grid), dtype=int)
        corners = source_mult[1:-1] == p
        if corners.sum()*3 < len(grid):
            mult[1:-1][corners] = k
        mult[[0,-1]] = k+1
        for _ in range(18):
            split = np.flatnonzero(mult)
            if mult.sum()-k-1 >= size:
                break
            u = np.repeat(grid, mult)
            fit = compare(t, p, points, u, k)
            if fit is None:
                break
            poles, err = fit
            cost = physical(err[spans])
            if cost.max() <= limit and (surface is None or local or surface.covers(poles)):
                size = len(poles)
                best = u, k, poles, cost.max()
                break
            # Bisect failed intervals. Where there is no finer source
            # span, relax continuity locally rather than throwing away
            # a good approximation over the rest of the curve.
            bad = np.maximum.reduceat(cost, split[:-1]) > limit
            mid = (split[:-1]+split[1:])//2
            new = mid[bad & (mid > split[:-1])]
            stuck = np.flatnonzero(bad & (mid == split[:-1]))
            ends = np.unique(np.r_[split[stuck], split[stuck+1]])
            grow = ends[mult[ends] < (source_mult[ends] if k == p else k)]
            if not len(new) and not len(grow):
                break
            mult[new] = 1
            if k == p:
                # High order detail can be localized to a handful of
                # spans. Restore the source continuity at those breaks.
                mult[grow] = source_mult[grow]
            else:
                mult[grow] = np.minimum(k, mult[grow]+2)
    return best


def collapsed_line_bound(face, edge, *, interval=None):
    """Tight enclosure of a degenerate linear trim via polynomial restriction.

    A generic bounding strip can be much wider than the tiny imported
    segment. Cover its actual parameter box, including the terminal
    polynomial if the reader extrapolates just past a clamped knot.
    """
    from OCP.BRep import BRep_Tool as B
    from OCP.Geom import Geom_BSplineSurface
    from OCP.Geom2d import Geom2d_Line
    from OCP.TopAbs import TopAbs_VERTEX
    from OCP.TopoDS import TopoDS
    from sweep_solid import explore
    from exchange_spline import basis,tensor

    f = TopoDS.Face_s(face)
    verts = [TopoDS.Vertex_s(v) for v in explore(edge,TopAbs_VERTEX)]
    s = B.Surface_s(f)
    curve = B.CurveOnSurface_s(edge,f,0.,0.)
    if (not B.Degenerated_s(edge) or len(verts) != 2 or not verts[0].IsSame(verts[1])
            or not isinstance(curve,Geom2d_Line) or not isinstance(s,Geom_BSplineSurface)
            or max(s.UDegree(),s.VDegree()) > 18):
        return np.inf
    a,b = B.Range_s(edge,f)
    if interval is not None:
        if not a <= interval[0] < interval[1] <= b:
            raise ValueError('subinterval outside trim')
        a,b = interval
    ends = np.array([curve.Value(t).Coord() for t in (a,b)])
    periodic = s.IsUPeriodic(), s.IsVPeriodic()
    if any(periodic):
        limits = s.Bounds()
        for j in range(2):
            if ends[:,j].min() < limits[2*j] or ends[:,j].max() > limits[2*j+1]:
                return np.inf
        s = s.Copy()
        if periodic[0]:
            s.SetUNotPeriodic()
        if periodic[1]:
            s.SetVNotPeriodic()
        s.Segment(*limits,1.e-13,1.e-13)
    maps = []
    for j,(seq,k) in enumerate(((s.UKnotSequence(),s.UDegree()),(s.VKnotSequence(),s.VDegree()))):
        t = np.array([seq(i+1) for i in range(seq.Length())])
        lo,hi = ends[:,j].min(), ends[:,j].max()
        if t[k]!=t[0] or t[-k-1]!=t[-1]:
            return np.inf
        if periodic[j] and (lo < t[0] or hi > t[-1]):
            return np.inf
        # Limit the extrapolation to a small fraction of one end span.
        if lo < t[0]-.001*(t[k+1]-t[0]) or hi > t[-1]+.001*(t[-1]-t[-k-2]):
            return np.inf
        pad = max(1.,abs(lo),abs(hi))*1.e-13
        grid = np.unique(np.r_[lo-pad,t[(lo-pad<t)&(t<hi+pad)],hi+pad])
        maps.append(basis(t,k,grid,k,extend=True))
    rows,cols = [np.unique(m.indices) for m in maps]
    p = np.array(B.Pnt_s(verts[0]).Coord())
    poles = np.array([[s.Pole(int(i)+1,int(j)+1).Coord() for j in cols] for i in rows])
    if s.IsURational() or s.IsVRational():
        # Restrict the homogeneous displacement about the vertex, then
        # dehomogenize. Every value lies in the convex hull of the
        # Cartesian image controls if all restricted weights are positive.
        weights = np.array([[s.Weight(int(i)+1,int(j)+1) for j in cols] for i in rows])
        return rational_radius(maps[0][:,rows],maps[1][:,cols],poles-p,weights)
    hull = tensor(maps[0][:,rows],maps[1][:,cols],poles-p)
    return np.linalg.norm(hull,axis=2).max()


def rational_radius(a,b,offsets,weights):
    from exchange_spline import tensor
    den = (b@(a@weights).T).T
    if not np.isfinite(den).all() or np.any(den<=0.):
        return np.inf
    num = tensor(a,b,offsets*weights[:,:,None])
    if not np.isfinite(num).all():
        return np.inf
    return np.linalg.norm(num/den[:,:,None],axis=2).max()
