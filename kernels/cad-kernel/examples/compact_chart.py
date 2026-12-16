"""Remove redundant interior knot copies from dense polynomial contact charts.

The comparison is to the uncompressed exchange spline at the same parameters.
Each axis gets 0.01 nm of additional position error (model units are mm).
The calculation is in binary64. See SplineBudget.lean for the exact-arithmetic
bounds and analytical_benchy.md for limitations.
"""
from functools import lru_cache
from math import comb

import numpy as np
from scipy.interpolate import BSpline
from scipy.linalg import LinAlgError, solveh_banded
from scipy.sparse import csr_matrix, eye, kron


# sqrt(3) * 5.75e-9 < 1e-8 per axis. Leave headroom for roundoff.
_LIMIT = 5.75e-9


@lru_cache(maxsize=32)
def _halves(k, spans):
    """Map a C0 Bézier chain to the control vectors on its half spans."""
    left = np.array([[comb(i, j) / 2**i for j in range(k+1)] for i in range(k+1)])
    halves = np.vstack((left, left[-2::-1, ::-1]))
    # Duplicate the common endpoints before applying the block diagonal map.
    cols = np.arange(spans)[:, None]*k + np.arange(k+1)
    gather = csr_matrix((np.ones(cols.size), (np.arange(cols.size), cols.ravel())),
                        shape=(cols.size, spans*k+1))
    return kron(eye(spans), csr_matrix(halves), format='csr') @ gather


def _multiplicities(breaks, k, points):
    """Propose continuity from jumps of the one-sided Bézier derivatives."""
    widths = np.diff(breaks)
    left, right = widths[:-1], widths[1:]
    j = np.arange(1, len(breaks)-1)*k
    # A C1 replacement must put the join on the chord between its
    # neighbouring controls, with weights proportional to opposite spans.
    # A large discrepancy already rules out removing the first copy.
    w = (right / (left+right))[:, None]
    jump = points[j] - points[j+1] - w*(points[j-1] - points[j+1])
    active = np.max(abs(jump), axis=1) <= 4*_LIMIT
    counts = np.full(len(breaks), k)
    if not active.any():
        return counts
    # Differences of order r scale as span^(-r). Cancel the common
    # factors and normalize before taking powers on very short spans.
    scale = np.maximum(left, right)[active]
    a, b = right[active, None]/scale[:, None], left[active, None]/scale[:, None]
    jumps = np.zeros((len(a), 2*k+1, k-1))
    for r in range(1, k):
        weights = np.array([(-1)**i * comb(r, i) for i in range(r+1)])
        jumps[:, k-r:k+1, r-1] += weights[::-1] * a**r
        jumps[:, k:k+r+1, r-1] -= weights * (-b)**r
    # Orthogonalize in increasing order. Each additional column measures
    # the component removed by one more continuity constraint.
    basis, _ = np.linalg.qr(jumps, mode='reduced')
    rows = j[active, None] + np.arange(-k, k+1)
    projections = basis.transpose(0, 2, 1) @ points[rows]
    small = np.max(abs(projections), axis=2) <= 1.2e-7
    counts[np.flatnonzero(active)+1] -= np.logical_and.accumulate(small, axis=1).sum(axis=1)
    return counts


def _extraction(breaks, counts, k):
    """Sparse knot insertion from the proposed basis back to the input."""
    knots = np.r_[breaks[0], np.repeat(breaks, counts), breaks[-1]]
    n = len(knots)-k-1
    # Each span sees k+1 consecutive columns. Colour columns modulo k+1
    # to recover every coefficient without constructing a dense identity.
    spline = BSpline(knots, np.eye(k+1)[np.arange(n) % (k+1)], k)
    for t, m in zip(breaks[1:-1], counts[1:-1]):
        if m < k:
            spline = spline.insert_knot(t, int(k-m))
    first = np.r_[np.repeat(np.cumsum(counts[:-1])-k, k), n-k-1]
    columns = first[:, None] + np.arange(k+1)
    weights = np.take_along_axis(spline.c, columns % (k+1), axis=1)
    matrix = csr_matrix((weights.ravel(), columns.ravel(),
                         np.arange(0, columns.size+1, k+1)), shape=(len(first), n))
    matrix.eliminate_zeros()
    return knots, matrix


def _axis(t, k, poles):
    breaks, repeats = np.unique(t, return_counts=True)
    if (len(breaks) < 3 or repeats[0] != k+1 or repeats[-1] != k+1
            or not np.all(repeats[1:-1] == k)):
        return t, poles
    points = poles.reshape(len(poles), -1)
    counts = _multiplicities(breaks, k, points)
    halves = _halves(k, len(breaks)-1)
    for _ in range(6):
        if counts[:-1].sum()+1 >= .97*len(points):
            break
        knots, insert = _extraction(breaks, counts, k)
        # Minimize half-span coefficient residuals. Each row uses at
        # most k+1 consecutive poles, so the normal matrix is banded.
        basis = halves @ insert
        gram = basis.T @ basis
        n = gram.shape[0]
        bands = np.zeros((k+1, n))
        for j in range(k+1):
            bands[j, :n-j] = gram.diagonal(j)
        try:
            fit = solveh_banded(bands, (basis.T @ halves) @ points,
                                lower=True, check_finite=False)
        except LinAlgError:
            break
        # Accept by the worst coefficient over all components and all
        # transverse poles, independently of the least-squares objective.
        if not np.isfinite(fit).all():
            break
        residual = halves @ (insert @ fit - points)
        worst = np.max(abs(residual).reshape(len(breaks)-1, -1), axis=1)
        pad = 512*np.finfo(float).eps * max(1., np.max(abs(fit)), np.max(abs(points)))
        if not np.isfinite(worst).all() or pad >= _LIMIT:
            break
        bad = worst + pad > _LIMIT
        if not bad.any():
            return knots, fit.reshape(-1, *poles.shape[1:])
        # Restore continuity breaks on both sides of each rejected span.
        for end in (counts[:-1], counts[1:]):
            end[bad] = np.minimum(k, end[bad]+2)
    return t, poles


def compact(du, dv, u, v, poles):
    """Compress a polynomial chart, preserving degrees and all break locations."""
    if not (2 <= du <= 10 and 2 <= dv <= 10):
        return u, v, poles
    try:
        with np.errstate(over='raise', invalid='raise', divide='raise'):
            ku, q = _axis(u, du, poles)
            kv, r = _axis(v, dv, q.transpose(1, 0, 2))
            return ku, kv, r.transpose(1, 0, 2)
    except (FloatingPointError, LinAlgError, ValueError):
        return u, v, poles
