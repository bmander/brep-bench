"""Spatial correspondence with a regular moving projection of G(u,v,t)=0.

Coordinates on this chart are (u,v) - shift(t). Each step is a predictor.
Only actual oriented contact roots provide distance witnesses. No winding,
global visibility, or branch uniqueness is inferred from the correction.
"""
import ctypes as ct

import numpy as np

from rotating_chart import material_surface
from trim_sampling import KERNEL


def predict(gradient, velocity, u, v, time, residual):
    """Map world residuals to chart displacements. NaN means singular."""
    n = len(gradient)
    cols = gradient, velocity, u, v, time, residual
    if any(np.shape(a) != (n, w) for a,w in zip(cols, (3,2,3,3,3,3))):
        raise ValueError('expected contact jets and one residual per row')
    rows = np.ascontiguousarray(np.column_stack(cols), dtype=np.float64)
    out = np.empty((n,2))
    kernel = KERNEL.trim_contact_correspondence
    kernel.argtypes = [ct.c_size_t,ct.c_void_p,ct.c_void_p]
    kernel.restype = None
    kernel(n,rows.ctypes.data,out.ctypes.data)
    return out


def correction(chart, surface, q, target):
    """Exact first derivatives of the interpolated pose and source patch."""
    t = q[:,2]
    uv = q[:,:2]
    xyz, _, grad = chart.evaluate(q)
    offsets, rotations = chart.fields[:2]
    rot = rotations(t)

    def world(local, matrix):
        return np.einsum('ij,ijk->ik', local, matrix)

    weight = surface(uv)[:,3:]

    def tangent(orders):
        jet = surface(uv, nu=orders)
        return world((jet[:,:3]-jet[:,3:]*xyz)/weight, rot)

    time = offsets(t,1) + world(xyz, rotations(t,1))
    residual = target - (offsets(t) + world(xyz,rot))
    return predict(grad,chart.velocity(t),tangent((1,0)),tangent((0,1)),time,residual)


def boundary_root(chart, q, lo, hi):
    """Constrained correction of extrapolated rim roots. Clipping alone
    would leave the contact manifold, so recheck the pivot and equation.
    """
    trial = np.clip(q,lo,hi)
    fixed = trial != q
    success = np.zeros(len(q),bool)
    ids = np.arange(len(q))
    kernel = KERNEL.trim_contact_boundary
    kernel.argtypes = [ct.c_size_t]+[ct.c_void_p]*3
    kernel.restype = None
    for _ in range(12):
        if not len(ids):
            break
        a = trial[ids]
        _,g,grad = chart.evaluate(a)
        pivot = grad[:,2] + (chart.velocity(a[:,2])*grad[:,:2]).sum(1)
        done = (chart.sign*pivot > 0) & (abs(g) < 2.e-12*abs(pivot))
        done &= np.isfinite(pivot)
        success[ids[done]] = True
        rows = np.ascontiguousarray(np.c_[g,grad][~done],dtype=np.float64)
        ids = ids[~done]
        if not len(ids):
            break
        masks = (fixed[ids] @ np.array([1,2,4],dtype=np.uint8))
        delta = np.empty((len(ids),3))
        kernel(len(ids),rows.ctypes.data,masks.ctypes.data,delta.ctypes.data)
        new = trial[ids] + delta
        valid = np.isfinite(new).all(1) & (abs(new-q[ids]).max(1) <= .002)
        ids,new = ids[valid],new[valid]
        trial[ids] = np.clip(new,lo,hi)
        fixed[ids] |= trial[ids] != new
    return trial,success


def correspond(chart, surface, uv, target, seed, *, steps=6, stop=1.e-8):
    """Find nearby material contacts. Returns best distances and (u,v,t).

    The caller supplies chart coordinates and initial times on the intended
    branch. Unresolved rows retain infinity. Resolve out-of-domain roots on the
    active boundary and reject unresolved or nonlocal steps.
    """
    n = len(uv)
    if (uv.shape != (n,2) or target.shape != (n,3) or seed.shape != (n,)
            or not 0 <= stop < np.inf or steps < 0
            or not all(np.isfinite(a).all() for a in (uv,target,seed))):
        raise ValueError('invalid correspondence input')
    lo = np.array([t[k] for t,k in zip(surface.t,surface.k)])
    hi = np.array([t[-k-1] for t,k in zip(surface.t,surface.k)])
    pose = chart.fields[0]
    lo,hi = np.r_[lo,pose.t[pose.k]],np.r_[hi,pose.t[-1-pose.k]]
    best = np.full(n, np.inf)
    result = np.full((n,3), np.nan)
    ids = np.arange(n)
    x,t = uv,seed
    for step in range(steps+1):
        if not len(ids):
            break
        q,ok = chart.roots(x,t)
        outside = ok & ((q < lo) | (q > hi)).any(1)
        if outside.any():
            trial,done = boundary_root(chart,q[outside],lo,hi)
            q[outside],ok[outside] = trial,done
        ok &= ((q >= lo) & (q <= hi)).all(1)
        ids,q,x = ids[ok],q[ok],x[ok]
        if not len(ids):
            break
        err = np.linalg.norm(chart.world(q)-target[ids],axis=1)
        better = err < best[ids]
        best[ids[better]] = err[better]
        result[ids[better]] = q[better]
        if step == steps:
            break
        keep = better & (err > stop)
        ids,q,x = ids[keep],q[keep],x[keep]
        if not len(ids):
            break
        delta = correction(chart,surface,q,target[ids])
        trial = chart.transform(q) + delta
        valid = np.isfinite(delta).all(1) & (abs(trial-uv[ids]).max(1) <= .002)
        ids,x,t = ids[valid],trial[valid],q[valid,2]
    return best,result


def seam_witness(arcs, contact, targets, *, candidates=12):
    """Seek spatial witnesses along a known adjacent contact trim.

    Supply just the spans of the shared edge, in curve_guard.capture
    format. contact(uv) maps to world XYZ and must return NaNs outside
    its valid branch. Only actual trim evaluations are witnesses. A
    missed minimum can leave a row unresolved. Synthetic connectors
    and bounding boxes without Bezier data cannot supply witnesses.
    """
    from math import comb
    from scipy.spatial import cKDTree

    p, counts = arcs['p'], arcs['counts']
    if (p.shape != (len(counts),13,2) or counts.shape != (len(p),)
            or counts.dtype != np.uint8 or np.any(counts > 13)
            or targets.shape != (len(targets),3) or candidates < 1
            or not np.isfinite(targets).all()):
        raise ValueError('invalid shared trim')
    best = np.full(len(targets), np.inf)
    witness = np.full((len(targets),2), np.nan)
    active = np.flatnonzero(counts >= 2)
    if not len(active) or not len(targets):
        return best, witness

    def at(ids, t):
        degrees = counts[ids].astype(int) - 1
        uv = np.empty((len(ids),2))
        for degree in np.unique(degrees):
            keep = degrees == degree
            r = t[keep]
            basis = np.stack([comb(degree,i)*r**i*(1-r)**(degree-i)
                              for i in range(degree+1)],axis=1)
            uv[keep] = np.einsum('ij,ijk->ik',basis,p[ids[keep],:degree+1])
        return uv

    seeds = np.repeat(active,5)
    grid = np.tile(np.linspace(0,1,5),len(active))
    pos = contact(at(seeds,grid))
    valid = np.isfinite(pos).all(1)
    width = min(candidates, int(valid.sum()))
    if not width:
        return best, witness
    nearest = cKDTree(pos[valid]).query(targets,width)[1].ravel()
    ids = seeds[valid][nearest]
    goals = np.repeat(targets,width,axis=0)

    def error(t):
        d = np.linalg.norm(contact(at(ids,t))-goals,axis=1)
        return np.where(np.isfinite(d),d,np.inf)

    lo,hi = np.zeros(len(ids)),np.ones(len(ids))
    for _ in range(46):
        x,y = (2*lo+hi)/3,(lo+2*hi)/3
        left = error(x) < error(y)
        lo,hi = np.where(left,lo,x),np.where(left,y,hi)
    for t in (grid[valid][nearest], (lo+hi)/2):
        distances = error(t).reshape(-1,width)
        pick = distances.argmin(1)
        d = distances[np.arange(len(targets)),pick]
        improved = d < best
        chosen = (width*np.arange(len(targets))+pick)[improved]
        best[improved] = d[improved]
        witness[improved] = at(ids[chosen],t[chosen])
    return best, witness
