"""Circular contact sections in a moving body frame. See RoundContact.lean."""
import ctypes

import numpy as np
from scipy.interpolate import make_interp_spline

from contact_chart import chart_nodes
from trim_sampling import KERNEL


_native = getattr(KERNEL, 'trim_circle', None)
if _native is not None:
    _native.argtypes = [ctypes.c_size_t, ctypes.c_int, ctypes.c_void_p, ctypes.c_void_p]
    _native.restype = ctypes.c_bool


_torus = getattr(KERNEL, 'trim_torus', None)
if _torus is not None:
    _torus.argtypes = [ctypes.c_size_t]*2+[ctypes.c_int]*2+[ctypes.c_void_p]*3
    _torus.restype = ctypes.c_bool


def circle(a, b, d, sign):
    rows = np.stack(np.broadcast_arrays(a, b, d), axis=-1)
    if _native is not None:
        rows = np.ascontiguousarray(rows, dtype=np.float64)
        result = np.empty((*rows.shape[:-1], 2))
        if not _native(rows.size//3, int(sign), rows.ctypes.data, result.ctypes.data):
            return None
        return result
    scale = np.max(abs(rows[..., :2]), axis=-1)
    if not np.all(np.isfinite(rows)) or np.any(scale == 0):
        return None
    a, b, d = np.moveaxis(rows/scale[..., None], -1, 0)
    norm = a*a+b*b
    delta = norm-d*d
    if np.any(delta <= 64*np.finfo(float).eps*norm):
        return None
    h = sign*np.sqrt(delta)
    return np.stack([(d*a-h*b)/norm, (d*b+h*a)/norm], axis=-1)


def unit(x):
    length = np.linalg.norm(x, axis=-1, keepdims=True)
    if np.any(length <= 1.e-12):
        raise ValueError("singular circular frame")
    return x/length


def round_chart(kind, data, params, fields, dense, scale, lift, starts):
    o, z, x = np.asarray(data[0])
    basis = np.stack([x, np.cross(z, x), z])
    u, v, t = params.T
    if np.ptp(t) <= 0:
        return None

    def twist(time):
        w = fields[3](time)
        return (fields[2](time)+np.cross(w, o)) @ basis.T, w @ basis.T

    def world(p, time):
        return np.einsum('utj,tjk->utk', o+p@basis, fields[1](time))+fields[0](time)

    k = 10
    def grid(values, width):
        n = max(1, int(np.ceil(np.ptp(values)/width)))
        return chart_nodes(np.linspace(min(values), max(values), n+1), k)

    time, kt = grid(t, .018 if dense else .042)
    if kind == 'sphere':
        # The normal can be any unit vector perpendicular to centre
        # velocity. Select a single reference axis over the entire ring.
        d = unit(twist(np.r_[t, time])[0])
        ref = np.eye(3)[np.argmin(np.max(abs(d), axis=0))]
        e = unit(np.cross(d, ref))
        f = np.cross(d, e)
        n = np.c_[np.cos(u)*np.cos(v), np.sin(u)*np.cos(v), np.sin(v)]
        angle = lift(np.arctan2((n*f[:len(t)]).sum(1), (n*e[:len(t)]).sum(1)),
                     2*np.pi, starts)
        if not 0 < np.ptp(angle) < np.pi:
            return None
        mid = .5*(max(angle)+min(angle))
        s = np.tan(.5*(angle-mid))
        h = np.tan(.25*np.ptp(angle))
        a, b = data[1]*e[len(t):], data[1]*f[len(t):]
        r = np.cos(mid)*a + np.sin(mid)*b
        q = np.cos(mid)*b - np.sin(mid)*a
        # Bernstein coefficients of (1-s²)r+2s q, denominator 1+s².
        weights = np.array([1+h*h, 1-h*h, 1+h*h])
        p = np.stack([(1-h*h)*r-2*h*q, (1+h*h)*r, (1-h*h)*r+2*h*q])
        p /= weights[:, None, None]
        ct = make_interp_spline(time, world(p, time).transpose(1, 0, 2), k=k, t=kt)
        net = (2, k, np.repeat([-h, h], 3), kt*scale, ct.c.transpose(1, 0, 2),
               np.repeat(weights[:, None], len(ct.c), axis=1))
        return net, np.c_[s, t*scale]

    major, minor = data[1:]
    def coefficients(axis, angle, velocity, spin):
        a, b, d = np.moveaxis(velocity, -1, 0)
        p, q, _ = np.moveaxis(spin, -1, 0)
        c, s = np.cos(angle), np.sin(angle)
        if axis == 0:
            return a*c+b*s, d+major*(p*s-q*c), 0.
        return c*a-s*major*q, c*b+s*major*p, -s*d

    # Complete the square in the azimuth discriminant. Parametrize
    # the resulting conic instead of extrapolating a square root
    # beyond the real contact region of a rectangular chart.
    def conic(time):
        velocity, spin = twist(time)
        a, b, d = velocity.T
        p, q, _ = major*spin.T
        norm = a*a+b*b
        if np.any(norm <= 1.e-20):
            raise ValueError("stationary radial frame")
        e = (b*p-a*q)/norm
        return a, b, d, p, q, np.sqrt(norm), e, (p*p+q*q-d*d)/norm-e*e

    a, b, d, p, q, length, e, _ = conic(t)
    c, s = np.cos(v), np.sin(v)
    h = ((a*c-q*s)*np.sin(u)-(b*c+p*s)*np.cos(u))/length
    for sign in (1, -1):
        base = c+e*s+sign*h
        if min(base) <= 1.e-5 and max(base) >= -1.e-5:
            continue
        orientation = np.sign(base[0])
        coord = np.arctan2(orientation*2*s, orientation*base)
        if np.ptp(coord) <= 0:
            continue
        angle, ku = grid(coord, .12 if dense else .25)
        a, b, d, p, q, length, e, delta = conic(time)
        x, y = np.cos(angle[:, None]), .5*np.sin(angle[:, None])
        if _torus is not None:
            xy = np.ascontiguousarray(np.c_[x,y])
            frames = np.ascontiguousarray(np.c_[a,b,d,p,q])
            unit_pairs = np.empty((len(angle),len(time),4))
            if not _torus(len(angle),len(time),sign,int(orientation),xy.ctypes.data,
                          frames.ctypes.data,unit_pairs.ctypes.data):
                continue
            ux, uy, c, s = np.moveaxis(unit_pairs, -1, 0)
        else:
            s = 2*x*y
            c = x*x-delta*y*y-e*s
            h = sign*length*(x*x+delta*y*y)
            norm = orientation*np.hypot(c, s)
            if np.any(abs(norm) <= 1.e-10):
                continue
            c, s, h = c/norm, s/norm, h/norm
            l, m, rhs = a*c-q*s, b*c+p*s, -s*d
            den = l*l+m*m
            if np.any(den <= 1.e-16):
                continue
            ux, uy = (rhs*l-h*m)/den, (rhs*m+h*l)/den
            if not np.all(abs(ux*ux+uy*uy-1.) < 1.e-10):
                continue
        radius = major+minor*c
        pts = np.stack([ux*radius, uy*radius, minor*s], axis=-1)
        cu = make_interp_spline(angle, world(pts, time), k=k, t=ku)
        ct = make_interp_spline(time, cu.c.transpose(1, 0, 2), k=k, t=kt)
        return (k, k, ku, kt*scale, ct.c.transpose(1, 0, 2), []), np.c_[coord, t*scale]

    # Prefer the graph whose dependent angle is most transverse.
    choices = []
    for axis, (free, dep) in enumerate(((u, v), (v, u))):
        a, b, _ = coefficients(axis, free, *twist(t))
        h = a*np.sin(dep)-b*np.cos(dep)
        if np.all(h > 0) or np.all(h < 0):
            choices.append((min(abs(h)), axis, np.sign(h[0])))
    for _, axis, sign in sorted(choices, reverse=True):
        coord = lift((u, v)[axis], 2*np.pi, starts)
        if np.ptp(coord) <= 0:
            continue
        if axis == 0:
            # The smallest profile velocity occurs near a radial
            # zero. Follow that azimuth in time so the steep part
            # stays near the same spline span.
            def phase(t):
                a, b, _ = np.moveaxis(twist(t)[0],-1,0)
                return np.arctan2(b, a)
            coord = lift(u-phase(t), 2*np.pi, starts)
            if np.ptp(coord) <= 0:
                continue
            count = max(6, int(np.ceil(np.ptp(coord)/(.11 if dense else .24))))
            br = min(coord)+np.ptp(coord)*(.5-.5*np.cos(np.linspace(0,np.pi,count+1)))
            br[-1] = max(coord)
            angle, ku = chart_nodes(br, k)
            free = angle[:,None]+phase(time)
            if dense:
                # A radial zero can meet a zero of the axial velocity
                # just outside the trimmed range. Use the upper and
                # lower supporting lines of the visits to keep that
                # singular corner outside the interpolation rectangle.
                def end_grid(n):
                    a = np.linspace(0.,1.,n+1)
                    return a**3/(a**3+(1-a)**3)
                lo, hi = min(coord), max(coord)
                br = lo+(hi-lo)*end_grid(count)
                br[-1] = hi
                angle, ku = chart_nodes(br,k)
                fraction = (coord-lo)/(hi-lo)
                A, B, D = twist(t)[0].T
                P, Q, _ = major*twist(t)[1].T
                H = (A*np.cos(u)+B*np.sin(u))*np.sin(v)-(D+P*np.sin(u)-Q*np.cos(u))*np.cos(v)
                end = fraction[np.argmin(abs(H))]>.5
                def line(sign):
                    # Select a supporting line by minimizing the height
                    # at the end of smallest contact derivative.
                    slopes = np.linspace(0.,.25,65)*np.ptp(t)*(1 if end else -1)
                    heights = np.max(sign*t[:,None]+fraction[:,None]*slopes,axis=0)
                    j = np.argmin(heights-int(end)*slopes+.005*abs(slopes))
                    return lambda x: sign*(heights[j]-x*slopes[j]+1.e-7)
                low, high = line(-1), line(1)
                r = (angle[:,None]-lo)/(hi-lo)
                tau,kt = chart_nodes(end_grid(32),k)
                tt = low(r)+tau*(high(r)-low(r))
                if tt.min() < -.05 or tt.max() > 1.05 or np.min(high(r)-low(r))<=0:
                    continue
                free = angle[:,None]+phase(tt)
                roots = circle(*coefficients(axis,free,*twist(tt)),sign)
                if roots is None:
                    continue
                radial = np.stack([np.cos(free),np.sin(free)],axis=-1)
                p = np.empty((*tt.shape,3))
                p[...,:2] = radial*(major+minor*roots[...,:1])
                p[...,2] = minor*roots[...,1]
                xyz = np.einsum('utj,utjk->utk',o+p@basis,fields[1](tt))+fields[0](tt)
                cu = make_interp_spline(angle,xyz,k=k,t=ku)
                ct = make_interp_spline(tau,cu.c.transpose(1,0,2),k=k,t=kt)
                depth = (t-low(fraction))/(high(fraction)-low(fraction))
                return (k,k,ku,kt*scale,ct.c.transpose(1,0,2),[]),np.c_[coord,depth*scale]
        else:
            angle, ku = grid(coord, .16 if dense else .4)
            free = angle[:,None]
        coeff = coefficients(axis, free, *twist(time))
        solution = circle(*coeff, sign)
        if solution is None:
            continue
        fixed = np.stack([np.cos(free), np.sin(free)], axis=-1)
        radial, profile = (fixed, solution) if axis == 0 else (solution, fixed)
        p = np.empty((len(angle), len(time), 3))
        p[..., :2] = radial*(major+minor*profile[..., :1])
        p[..., 2] = minor*profile[..., 1]
        cu = make_interp_spline(angle, world(p, time), k=k, t=ku)
        ct = make_interp_spline(time, cu.c.transpose(1, 0, 2), k=k, t=kt)
        return (k, k, ku, kt*scale, ct.c.transpose(1, 0, 2), []), np.c_[coord, t*scale]
    return None


def crossing_stations(arc,side,torus,spline,fields):
    """Resolve large angular jumps on torus/spline intersections.

    A regular material section on the spline stays well conditioned
    even when a short spatial chord spans a large part of the tube.
    Use only interior stations. Keep all original records and vertices.
    """
    from rotating_chart import contact
    from scipy.optimize import root
    keys = [c+str(j) for j in (side,3-side) for c in 'uvt']
    data = np.array([[float(row[k]) for k in keys] for row in arc])
    steps = np.abs(np.diff(data[:,:2],axis=0))
    if not steps.size or steps.max()<=np.pi/12 or steps.max()>=np.pi:
        return arc
    dv = np.diff(data[:,4])
    if not (np.all(dv>0) or np.all(dv<0)):
        return arc
    axes,major,minor = torus
    o,z,x = np.array(axes)
    y = np.cross(z,x)
    evaluate = contact(spline,data[:,3:],fields)

    def equations(q):
        u,v,t,a,b,w = q
        radial = x*np.cos(u)+y*np.sin(u)
        normal = radial*np.cos(v)+z*np.sin(v)
        p = o+major*radial+minor*normal
        velocity = fields[2](t)+np.cross(fields[3](t),p)
        r,g,dg = evaluate(q[None,3:])
        target = p@fields[1](t)+fields[0](t)
        diff = target-r[0]@fields[1](w)-fields[0](w)
        return np.r_[diff,velocity@normal/np.linalg.norm(velocity),
                     g[0]/np.linalg.norm(dg)],target

    rows = list(arc)
    for _ in range(10):
        spans = np.abs(np.diff(data[:,:2],axis=0)).max(axis=1)
        ids = np.flatnonzero(spans>np.pi/90)
        if not len(ids):
            return rows
        if len(data)+len(ids)>4096:
            break
        added = []
        for count,i in enumerate(ids):
            mid = .5*(data[i]+data[i+1])
            ans = root(lambda q:np.r_[equations(q)[0],q[4]-mid[4]],mid,tol=1.e-12)
            q = ans.x
            residual,xyz = equations(q)
            if (not np.all(abs(residual)<1.e-9) or
                    np.max(abs(data[i:i+2,:2]-q[:2]))>=spans[i] or
                    not np.all((q[[2,5]]>=0)&(q[[2,5]]<=1))):
                return arc
            # This is a private panel interpolation station. Tangent
            # and normal data on the tracer's records remain unchanged.
            row = {k:str(val) for k,val in zip([*keys,*'xyz'],[*q,*xyz])}
            rows.insert(i+1+count,row)
            added.append(q)
        data = np.insert(data,ids+1,added,axis=0)
    return arc
