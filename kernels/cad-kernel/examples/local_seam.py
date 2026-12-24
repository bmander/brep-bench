"""Local displacement checks for STEP trim curves on polynomial charts."""
import numpy as np
from exchange_spline import basis, tensor
from seam_reduction import compare, reduce_curve


class CellSpeeds:
    """Bernstein derivative bounds on individual knot rectangles."""
    def __init__(self, chart, extension=.02):
        if 'w' in chart or 'ends' in chart or not 0 <= extension <= .1:
            raise ValueError('expected an open polynomial chart')
        self.grid = []
        matrices = []
        k, l = chart['k'], chart['l']
        for t, d in ((chart['u'], k), (chart['v'], l)):
            grid = np.unique(np.asarray(t,dtype=float))
            if t[d] != grid[0] or t[-d-1] != grid[-1] or np.max(
                    np.unique(t, return_counts=True)[1][1:-1], initial=0) > d:
                raise ValueError('expected continuous clamped knots')
            grid[[0,-1]] += extension*np.diff(grid)[[0,-1]]*[-1,1]
            matrices.append(basis(t, d, grid, d, extend=True))
            self.grid.append(grid)
        dx, dy = map(np.diff, self.grid)
        p = tensor(*matrices, chart['p']).reshape(len(dx),k+1,len(dy),l+1,3)
        def speed(axis):
            return np.linalg.norm(np.diff(p,axis=axis),axis=-1).max((1,3))
        self.table = np.stack([speed(1)*k/dx[:,None], speed(3)*l/dy], axis=-1)
        if not np.isfinite(self.table).all():
            raise ValueError('nonfinite derivative bound')

    def bounds(self, t, p, points, budget):
        # Enclose every source span. The candidate is allowed to move by
        # at most pad in each coordinate. Reject if it leaves this tube.
        grid = np.unique(np.asarray(t,dtype=float))
        if (not 0 < budget <= .001 or points.shape != (len(t)-p-1,2)
                or not np.isfinite(points).all()):
            raise ValueError('invalid tube budget or curve')
        b = (basis(t,p,grid,p) @ points).reshape(-1,p+1,2)
        lo, hi = b.min(1), b.max(1)
        pad = np.minimum(budget, np.ptp(np.array([g[[0,-1]] for g in self.grid]),axis=1)*1.e-4)
        start, end = [], []
        for j,g in enumerate(self.grid):
            if np.any(lo[:,j]-pad[j] < g[0]) or np.any(hi[:,j]+pad[j] > g[-1]):
                return None
            start.append(np.maximum(0,np.searchsorted(g,lo[:,j]-pad[j])-1))
            end.append(np.searchsorted(g,hi[:,j]+pad[j],'right'))
        speeds = np.array([self.table[a:b,c:d].max((0,1))
                           for a,b,c,d in zip(start[0],end[0],start[1],end[1])])
        return LocalMetric(speeds, pad, budget)


class LocalMetric:
    def __init__(self, speeds, pad, budget):
        if (speeds.ndim != 2 or speeds.shape[1] != 2 or not 0 < budget <= .001
                or pad.shape != (2,) or not np.isfinite(pad).all() or np.any(pad <= 0)
                or not np.isfinite(speeds).all() or np.any(speeds < 0)):
            raise ValueError('invalid local metric')
        self.speeds = speeds
        self.pad = pad
        self.budget = budget

    def cost(self, errors):
        if self.speeds.shape != errors.shape:
            raise ValueError('one derivative pair per source span required')
        return np.maximum((errors*self.speeds).sum(1),
                          self.budget*(errors/self.pad).max(1))


def fit_trim(t, degree, points, limit, metric=None):
    """Refit at fixed parameter, then check the rounded controls anew."""
    if (points.ndim != 2 or points.shape[1] not in (2,3)
            or (metric is not None and not isinstance(metric, LocalMetric))):
        raise ValueError('invalid points or metric')
    if points.shape[1] == 2 and metric is None:
        raise ValueError('missing support metric')
    if isinstance(metric,LocalMetric) and limit != metric.budget:
        raise ValueError('inconsistent displacement budget')
    spans = np.flatnonzero(np.diff(t)>0)
    fit = reduce_curve(t,degree,points,limit,metric)
    u,k,q = (t,degree,points) if fit is None else fit[:3]
    def check(r):
        result = compare(t,degree,points,u,k,r)
        if result is None:
            return np.inf
        err = result[1][spans]
        if metric is None:
            return np.linalg.norm(err,axis=1).max()
        return metric.cost(err).max()
    for digits in ([5,6,7] if metric is None else [5,6,7,8,9,10,11]):
        r = q.copy()
        r[1:-1] = np.round(q[1:-1],digits)
        bound = check(r)
        if bound <= limit:
            return u,k,r,bound
    if fit is not None and check(q) <= limit:
        return fit
    return None
