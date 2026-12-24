"""Predict and batch knot deletions in a common least-squares space.

A deletion changes every fitted column, even when the insertion stencil
is short. See RemovalProjection.lean. Recheck each batch by a fresh QR.
The caller must bound the resulting chart and validate STEP readback.
"""
import ctypes as ct

import numpy as np
from scipy.interpolate import BSpline
from scipy.linalg import solveh_banded
from scipy.sparse import csr_matrix

from grouped_fit import solve
from trim_sampling import KERNEL


def constraints(t, k):
    """One left null vector per distinct internal knot, last copy deleted."""
    first = k + 1
    n = len(t) - first
    if (not 1 <= k <= 12 or t.ndim != 1 or n < first or
            not np.isfinite(t).all() or np.any(np.diff(t) < 0) or
            t[0] != t[k] or t[-1] != t[n] or t[0] >= t[-1]):
        raise ValueError('expected a clamped knot vector')
    cols, values, ends, knots = [], [], [0], []
    while first < n:
        j = int(np.searchsorted(t, t[first], side='right')) - 1
        if j-first >= k or not t[0] < t[j] < t[-1]:
            raise ValueError('invalid knot multiplicity')
        lo = j - k - 1
        i = np.arange(lo+1, first)
        a = np.r_[1., (t[j]-t[i])/(t[i+k+1]-t[i]), 0.]
        w = np.r_[1., np.cumprod(-a[:-1]/(1.-a[1:]))]
        w /= abs(w).max()
        if not np.isfinite(w).all():
            raise ValueError('ill-conditioned knot insertion')
        cols.extend(range(lo, first+1))
        values.extend(w)
        ends.append(len(cols))
        knots.append(j)
        first = j + 1
    return np.array(knots, dtype=int), csr_matrix((values, cols, ends), shape=(len(knots), n))


def project(t, k, design, weights, p, residual):
    """Predict the maximum unweighted sample error of each single deletion."""
    indices, c = constraints(t, k)
    if not len(indices):
        return indices, np.empty(0)
    if (design.shape != (len(weights), c.shape[1]) or p.ndim != 2 or
            residual.shape != (len(weights), p.shape[1]) or p.shape[0] != c.shape[1]):
        raise ValueError('inconsistent design dimensions')
    a = design.multiply(weights[:, None])
    h = a.T @ a
    band = np.zeros((k+1, h.shape[0]))
    for j in range(k+1):
        band[j,:h.shape[0]-j] = h.diagonal(j)
    # H is independent of the transverse coordinates. Compute one direction
    # per knot, normalizing it to unit response to the deletion constraint.
    d = solveh_banded(band, c.T.toarray(), lower=True)
    denom = np.asarray(c.multiply(d.T).sum(axis=1)).ravel()
    if not (np.isfinite(denom) & (denom > 0)).all():
        raise ValueError('singular deletion constraint')
    amp = (c @ (p-p[:1])) / denom[:,None]
    res = np.require(residual, dtype=float, requirements=['C', 'A'])
    out = np.empty(len(indices))
    fn = KERNEL.trim_removal_scores
    fn.argtypes = [ct.c_size_t]*3 + [ct.c_void_p]*4
    fn.restype = ct.c_bool
    for start in range(0, len(indices), 128):
        part = slice(start, start+128)
        response = np.require((design @ d[:,part]).T, dtype=float, requirements=['C','A'])
        change = np.require(amp[part], dtype=float, requirements=['C','A'])
        if not fn(*res.shape, len(change),
                  *(w.ctypes.data for w in (res, response, change, out[part]))):
            raise ValueError('invalid projection')
    return indices, out


def prune(t, k, x, samples, tol, *, weights=None, rounds=24):
    """Delete well-separated knots together. Back off on interacting updates."""
    if not 0 < tol < np.inf or samples.ndim != 2 or samples.shape[0] != len(x):
        raise ValueError('invalid sample budget')
    if weights is None:
        weights = np.ones(len(x))

    def refit(knots):
        a = BSpline.design_matrix(x, knots, k, extrapolate=True)
        p, _ = solve(a, k+1, weights, samples)
        return a, p, a @ p - samples

    a, p, residual = refit(t)
    if not np.max(abs(residual)) <= tol:
        return t
    for _ in range(rounds):
        ids, score = project(t, k, a, weights, p, residual)
        chosen = []
        blocked = np.zeros(len(t), bool)
        for i in np.argsort(score, kind='stable'):
            if score[i] > tol:
                break
            j = ids[i]
            if not blocked[j]:
                chosen.append(j)
                blocked[max(0,j-k):j+k+1] = True
        while chosen:
            knots = np.delete(t, chosen)
            test = refit(knots)
            if np.max(abs(test[2])) <= tol:
                t = knots
                a, p, residual = test
                break
            chosen = chosen[:len(chosen)//2]
        else:
            break
    return t
