"""Regular inverse graph of an extruded source, parameterized by (u,time)."""
import numpy as np
from scipy.interpolate import BSpline, make_interp_spline
from contact_chart import chart_nodes


def extrusion(data, params, fields, scale, dense):
    # For X=C(u)+v*z the normal does not depend on v. The normal
    # speed is affine in v even when the spine has rational weights.
    z, degree, knots, points, weights = data
    w = np.array(weights) if len(weights) else np.ones(len(points))
    spine = BSpline(knots, np.c_[points*w[:, None], w], degree)
    u, _, t = params.T
    if np.ptp(u) <= 0 or np.ptp(t) <= 0:
        return None
    k = 10 if dense else 8
    lo, hi = min(u), max(u)
    breaks = np.unique(knots)
    inside = breaks[(breaks>lo+1.e-10) & (breaks<hi-1.e-10)]
    breaks = np.r_[lo, inside, hi]
    if dense:
        breaks = np.sort(np.r_[breaks, .5*(breaks[1:]+breaks[:-1])])
    x, ku = chart_nodes(breaks, k)
    n = max(2, int(np.ceil(np.ptp(t)/(.02 if dense else .04))))
    time, kt = chart_nodes(np.linspace(min(t)-1.e-5, max(t)+1.e-5, n+1), k)
    a, b = spine(x), spine(x, nu=1)
    if np.any(a[:, 3] <= 0):
        return None
    c = a[:, :3]/a[:, 3:]
    normal = np.cross(b[:, :3]-c*b[:, 3:], z)
    shift, rot, vel, spin = (f(time) for f in fields)
    slope = normal @ np.cross(spin, z).T
    if not (np.all(slope > 0) or np.all(slope < 0)):
        return None
    v = -(normal @ vel.T + np.cross(c, normal) @ spin.T)/slope
    p = c[:, None, :]+v[..., None]*z
    world = np.einsum('utj,tjk->utk', p, rot)+shift
    cu = make_interp_spline(x, world, k=k, t=ku)
    ct = make_interp_spline(time, cu.c.transpose(1, 0, 2), k=k, t=kt)
    return (k, k, ku, kt*scale, ct.c.transpose(1, 0, 2), []), np.c_[u, t*scale]


def cylinder(data, params, fields, scale):
    """Resolve a fast turn in the transverse velocity of a moving axis."""
    from round_chart import circle
    o, z, x = np.asarray(data[0])
    y = np.cross(z, x)
    u, v, t = params.T
    if np.ptp(v) <= 0 or np.ptp(t) <= 0:
        return None

    def velocity(time, height):
        w = fields[3](time)
        d = fields[2](time)+np.cross(w, o)+height[..., None]*np.cross(w, z)
        return d@x, d@y

    a, b = velocity(t, v)
    h = a*np.sin(u)-b*np.cos(u)
    if not (np.all(h > 0) or np.all(h < 0)):
        return None
    k = 10
    heights, kv = chart_nodes(np.linspace(min(v), max(v), 4), k)
    steps = max(4, int(np.ceil(np.ptp(t)/.006)))
    time, kt = chart_nodes(np.linspace(min(t), max(t), steps+1), k)
    a, b = velocity(time, heights[:, None])
    root = circle(a, b, 0., np.sign(h[0]))
    if root is None:
        return None
    p = o+heights[:, None, None]*z+data[1]*(root @ np.stack([x, y]))
    world = np.einsum('utj,tjk->utk', p, fields[1](time))+fields[0](time)
    cu = make_interp_spline(heights, world,k=k,t=kv)
    ct = make_interp_spline(time,cu.c.transpose(1,0,2),k=k,t=kt)
    return (k,k,kv,kt*scale,ct.c.transpose(1,0,2),[]), np.c_[v,t*scale]
