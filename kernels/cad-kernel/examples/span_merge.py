"""Remove complete spans without introducing new faces or new parameters.

The directional passes only choose knots. The joint comparison uses the
finished OCCT surface, including endpoint edits and periodic conversion.
"""
import numpy as np
from scipy.interpolate import BSpline
from scipy.sparse import csr_matrix, eye, kron

import exchange_spline as ex
from grid_elimination import finish
from tensor_reduction import incidence


def interpolation(t, k, grid):
    """Map the original poles directly to C0 pieces on a subset of breaks."""
    a = (1 - np.cos(np.pi * np.arange(k+1) / k)) * .5
    bernstein = BSpline.design_matrix(a, np.repeat([0., 1.], k+1), k)
    weights = np.linalg.inv(bernstein.toarray())
    weights[[0, -1]] = np.eye(k+1)[[0, -1]]
    nodes = grid[:-1, None] + np.diff(grid)[:, None] * a
    nodes[:, -1] = grid[1:]
    operator = (kron(eye(len(grid)-1), weights, format='csr')
                @ BSpline.design_matrix(nodes.ravel(), t, k))
    keep = np.arange(operator.shape[0]) % (k+1) != k
    keep[-1] = True
    return operator[keep], np.r_[grid[0], np.repeat(grid, k), grid[-1]]


def merge_axis(t, k, p, allowance, pins=()):
    """Try disjoint adjacent pairs, screening each on all its old spans."""
    x = ex.split(t)
    orig = ex.basis(t, k, x, k)
    n = (len(x)-1)//2
    flat = p.reshape(len(p), -1)
    used = np.arange(n+1)
    # Keep both ends of each span supporting a coedge endpoint. At a
    # breakpoint the common pole suffices, even on a periodic seam.
    cells = (np.searchsorted(x[::2], pins, side='right')-1).clip(0, n-1)
    locked = np.zeros(n+1, dtype=bool)
    locked[cells] = locked[cells+1] = True
    for _ in range(8):
        if len(used) < 3:
            break
        ends = used[::2]
        if ends[-1] != n:
            ends = np.r_[ends, n]
        op, nt = interpolation(t, k, x[2*ends])
        diff = ex.basis(nt, k, x, k) @ op - orig
        worst = np.zeros(n)
        # Limit the temporary coefficient array on long, narrow charts.
        stride = 2*(k+1)
        batch = max(1, min(64, 2_000_000//(stride*flat.shape[1])))
        for i in range(0, n, batch):
            j = min(i+batch, n)
            residual = abs(diff[i*stride:j*stride] @ flat).reshape(-1, k+1, p.shape[1], 3)
            ratios = residual.max((1, 3)) / allowance[2*i:2*j]
            worst[i:j] = ratios.max(1).reshape(-1, 2).max(1)
        # An unpaired final span has no middle break to erase.
        middle = used[1:-1:2]
        good = np.maximum.reduceat(worst, ends[:-1])[:len(middle)] <= 1.
        remove = middle[good & ~locked[middle]]
        if not len(remove):
            break
        used = used[~np.isin(used, remove)]
    op, nt = interpolation(t, k, x[2*used])
    return nt, (op @ flat).reshape(-1, p.shape[1], 3)


def fit(z, grid, pins):
    x, y, live, rim = grid
    p, u, v, k, l = (z[key] for key in ('p', 'u', 'v', 'k', 'l'))

    def limits(across, inside, edge):
        def touched(cells):
            return (csr_matrix(cells.astype(bool)) @ across).toarray()
        return np.where(touched(edge), 4.2e-5, np.where(touched(inside), .000155, np.inf))

    tu, tmp = merge_axis(u, k, p, limits(incidence(v, l, y), live, rim), pins[:, 0])
    tv, q = merge_axis(v, l, tmp.transpose(1, 0, 2),
                       limits(incidence(tu, k, x), live.T, rim.T), pins[:, 1])
    return dict(z, u=tu, v=tv, p=q.transpose(1, 0, 2))


def net(s):
    from compact_step import knots, read_poles
    if s.IsUPeriodic():
        s = s.Copy()
        s.Segment(*s.Bounds())
    return dict(k=s.UDegree(), l=s.VDegree(), u=knots(s.UKnotSequence()),
                v=knots(s.VKnotSequence()), p=read_poles(s))


def merged(face, s, limit, *, protect=False):
    """Return support, trim bound and full bound, or decline the edit."""
    from compact_step import boxes, surface
    from step_condition import corrections, endpoints
    if (s.IsURational() or s.IsVRational() or s.IsVPeriodic()
            or min(s.UDegree(), s.VDegree()) < 3 or max(s.UDegree(), s.VDegree()) > 12):
        return None
    periodic = s.IsUPeriodic()
    h = boxes(face, True, allow_seams=periodic)
    if h is None:
        return None
    z = net(s)
    for t, k in ((z['u'], z['k']), (z['v'], z['l'])):
        if t[0] != t[k] or t[-1] != t[-1-k]:
            return None
    x, y = ex.split(z['u']), ex.split(z['v'])
    if periodic:
        # Cover every translated wire by testing a full period. Only
        # the nonperiodic axis can extrapolate beyond its terminal spans.
        mask = rim = np.ones((len(x)-1, len(y)-1), np.uint8)
    else:
        mask = ex.winding(x, y, h)
        rim = ex.winding(x, y, h, boundary=True)
        if not rim.any() or np.any(rim & ~mask):
            return None
    grid = (x, y, mask.astype(bool), rim.astype(bool))
    info = endpoints(face, allow_lines=True)
    if info is None:
        return None
    rows = info[0]
    pins = rows[:, :2].copy() if protect else np.empty((0, 2))
    if periodic:
        pins[:, 0] = x[0] + (pins[:, 0]-x[0]) % (x[-1]-x[0])
    c = fit(z, grid, pins)
    # Leave marginal wins to the cheaper representation already available.
    if c['p'].size//3 >= .65*limit:
        return None
    if periodic:
        c['p'][-1] = c['p'][0]
    else:
        c = finish(c, grid, .00065, 1.e-9 if protect else .00001)
    result = surface(c['k'], c['l'], c['u'], c['v'], c['p'], [])
    if periodic:
        result.SetUPeriodic()
    else:
        edit = corrections(result, rows, face, .00012)
        if edit is not None:
            result = edit[0]
    # A small displacement alone can make a reader insert degenerate
    # edges. Require the coedges to agree on their shared vertices.
    gap = rows[:, 2:] - [result.Value(*xy).Coord() for xy in rows[:, :2]]
    if not np.max(np.linalg.norm(gap, axis=1)) <= 1.e-7:
        if protect:
            return None
        return merged(face, s, limit, protect=True)

    actual = net(result)
    if any(not np.array_equal(actual[a][[0,-1]], z[a][[0,-1]])
           or not np.isin(actual[a], z[a]).all() for a in 'uv'):
        return None
    # Restrict the terminal polynomials over the actual UV hull. A test
    # confined to the nominal knot rectangle could miss part of a trim.
    for j, g in enumerate((x, y)):
        if periodic and j == 0:
            continue
        g[0] = min(g[0], h[:, 0, j].min())
        g[-1] = max(g[-1], h[:, 1, j].max())
    bound = ex.audit(z, actual, x, y, mask, extend=True)
    edge = bound if periodic else ex.audit(z, actual, x, y, rim, extend=True)
    if bound <= .00083 and edge <= .00021:
        return result, edge, bound
    return None
