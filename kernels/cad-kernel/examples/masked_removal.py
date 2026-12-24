"""Knot removal across trimmed tensor splines with unequal row budgets."""
import numpy as np
from scipy.interpolate import BSpline
from scipy.sparse import csr_matrix

from grouped_fit import solve, nodes
from removal_projection import project
from tensor_reduction import incidence
from tangent_transport import domain, compare
from grid_elimination import finish


def shorten(t, k, p, v, l, grid, inner, edge, rounds=5):
    """One shared knot set, a separate weighted projection per visibility mask."""
    x, y, live, rim = grid
    support = incidence(v, l, y)
    codes = sum((csr_matrix(mask) @ support).toarray().astype(int) for mask in (live, rim))
    masks, labels = np.unique(codes.T, axis=0, return_inverse=True)
    n = k + 1
    xx = nodes(x, n)
    design = BSpline.design_matrix(xx, t, k)
    data = (design @ p.reshape(len(p), -1)).reshape(len(xx), -1, 3)
    groups = []
    for j, mask in enumerate(masks):
        if not mask.any():
            continue
        cols = np.flatnonzero(labels == j)
        w = np.repeat(np.array([.0001, edge/inner, 1.])[mask], n)
        groups.append((cols, w, data[:,cols].reshape(len(xx), -1)))

    def refit(nt):
        a = BSpline.design_matrix(xx, nt, k)
        poles = np.zeros((a.shape[1], p.shape[1], 3))
        for c, w, b in groups:
            q, _ = solve(a, n, w, b)
            if not np.max(abs((a @ q - b) * w[:,None])) <= edge:
                return None
            poles[:,c] = q.reshape(len(q), -1, 3)
        return a, poles

    for _ in range(rounds):
        if len(t) == 2*n:
            break
        scores = None
        for c, w, b in groups:
            q = p[:,c].reshape(len(p), -1)
            # Scaling rows in both the design and the residual converts
            # the common removal score into a per-region error test.
            a = design.multiply(w[:,None]).tocsr()
            ids, err = project(t, k, a, np.ones_like(w), q, (design @ q - b)*w[:,None])
            scores = err if scores is None else np.maximum(scores, err)
            if scores.min() > edge:
                break
        if scores is None:
            break
        chosen = []
        blocked = np.zeros(len(t), bool)
        for i in np.argsort(scores, kind='stable'):
            if scores[i] > edge:
                break
            j = ids[i]
            if not blocked[j]:
                chosen.append(j)
                blocked[max(0,j-k):j+k+1] = True
        while chosen:
            nt = np.delete(t, chosen)
            result = refit(nt)
            if result is not None:
                t = nt
                design, p = result
                break
            chosen = chosen[:len(chosen)//2]
        else:
            break
    return t, p


def reduce(z, q, boxes, inner=.00065, edge=.00018, scale=.46):
    """Start from a same-degree candidate, recheck against the original."""
    if not 0 < edge <= inner < np.inf or not 0 < scale <= 1:
        raise ValueError('invalid budgets')
    grid = domain(z, boxes, False)
    x, y, live, rim = grid
    u, v, k, l, p = [q[a] for a in ('u','v','k','l','p')]
    u, p = shorten(u, k, p, v, l, grid, inner*scale, edge*scale)
    v, p = shorten(v, l, p.transpose(1,0,2), u, k,
                   (y,x,live.T,rim.T), inner*scale, edge*scale)
    fit = dict(u=u, v=v, k=k, l=l, p=p.transpose(1,0,2))
    result = finish(fit, grid, .00021, .00007)
    err, _, lim = compare(z, result, boxes, inner, edge, transport=False)
    if np.all(err <= lim):
        return result
