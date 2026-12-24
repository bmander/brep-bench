"""Propose a smaller non-rational tensor spline from a rebuilt contact band.

This is a search heuristic. Recheck across the common polynomial cells and
validate the trims and the solid on the serialized result before accepting.
"""
import numpy as np
from scipy.interpolate import BSpline
from scipy.ndimage import maximum_filter1d

from grouped_fit import solve
from removal_projection import prune


def nodes(t, degree):
    g = np.unique(t)
    s = .5 - .5*np.cos(np.arange(degree+1)*np.pi/degree)
    return (g[:-1, None] + np.diff(g)[:, None]*s).ravel()


def basis(t, k, x):
    return BSpline.design_matrix(x, t, k, extrapolate=True)


def qr(t, k, x, b, w=None):
    if w is None:
        w = np.ones(len(x))
    return solve(basis(t, k, x), k+1, w, b)[0]


def seed(t, k, x, b, tol):
    """Add multiplicity near peaks in a transverse subset of the samples."""
    g = np.unique(t)
    mult = np.zeros(len(g), dtype=int)
    mult[::max(1, len(g)//4)] = 1
    mult[0] = mult[-1] = k+1
    for _ in range(60):
        knots = np.repeat(g, mult)
        p = qr(knots, k, x, b)
        err = abs(basis(knots, k, x) @ p - b).reshape(len(g)-1, -1).max(1)
        peaks = np.flatnonzero((err >= maximum_filter1d(err, 7)) & (err >= tol))
        loc = np.flatnonzero(mult < k)
        if not len(loc) or not len(peaks):
            break
        dist = abs(peaks[:, None] + .5 - loc[None, :])
        ids = loc[(dist + .14*mult[loc]).argmin(1)]
        mult[np.unique(ids)] += 1
    return knots


def reduce_band(u, v, poles, budget=.001):
    """Fit a degree (5,10) grid to a clamped degree (10,10) source in mm."""
    k, l = 5, 10
    if (not 0 < budget < np.inf or poles.shape != (len(u)-11, len(v)-11, 3)
            or not np.all(np.isfinite(poles))):
        raise ValueError('invalid grid or budget')
    for t in (u, v):
        if (len(t) < 22 or t[0] != t[l] or t[-1] != t[-1-l] or t[0] >= t[-1]
                or not np.all(np.diff(t) >= 0)):
            raise ValueError('expected clamped knots')
    x, y = nodes(u, l), nodes(v, l)
    along = BSpline(u, poles, l)(x)
    b = BSpline(v, along.transpose(1, 0, 2), l)(y).transpose(1, 0, 2)
    # Select knots on interleaved columns, then refit using all columns.
    raw = seed(u, k, x, b[:, ::9].reshape(len(x), -1), budget*.48*.75)
    a = prune(raw, k, x, b[:, ::6].reshape(len(x), -1), budget*.48)
    c = prune(np.r_[[v[0]]*l, np.unique(v), [v[-1]]*l], l, y,
              b[::10].transpose(1, 0, 2).reshape(len(y), -1), budget*.64)
    wx, wy = np.ones(len(x)), np.ones(len(y))
    A, C = basis(a, k, x), basis(c, l, y)
    best = np.inf
    for _ in range(9):
        cv = qr(c, l, y, b.transpose(1, 0, 2).reshape(len(y), -1), wy).reshape(-1, len(x), 3)
        p = qr(a, k, x, cv.transpose(1, 0, 2).reshape(len(x), -1), wx).reshape(-1, len(cv), 3)
        q = (A @ p.reshape(len(p), -1)).reshape(len(x), len(cv), 3)
        values = (C @ q.transpose(1, 0, 2).reshape(len(cv), -1)).reshape(len(y), len(x), 3)
        err = np.linalg.norm(values.transpose(1, 0, 2) - b, axis=2)
        wx *= np.clip(err.max(1)/(budget*.6), .5, 1.45)**.45
        wy *= np.clip(err.max(0)/(budget*.6), .5, 1.45)**.45
        if err.max() < best:
            best, selected = err.max(), p
    if not best < budget*.84:
        raise ValueError("insufficient sample margin")
    return dict(u=a, v=c, p=selected, k=k, l=l)
