"""Projection of turning contact sections for analytical sweep exchange.

For the normalized section parameter tau = t + a*u + b*v, choose a transverse
direction d(tau) in the material plane. Along the corresponding ray
(du,dv,-a*du-b*dv) the scalar contact derivative is (gu-a*gt)*du + (gv-b*gt)*dv.
The direction can turn even when no constant vector is transverse to
the entire circuit. The trim only selects the chart and starting roots.
Every spline interpolation node must solve the source contact equation.
"""
from typing import Callable, NamedTuple

import numpy as np
from scipy.interpolate import BSpline,NdBSpline,make_interp_spline
from scipy.optimize import linprog
from scipy.spatial import cKDTree
from contact_chart import profile,chart_nodes
from chart_sampling import Motion

class RotatingMap(NamedTuple):
    transform: Callable
    cap: Callable


def material_surface(data,params):
    """Select the material spline, including the intended side of repeated knots."""
    du,dv,ku,kv,p,w = data
    c = profile(data,params)
    if c is not None and c.c.shape[-1]==4:
        ku,net = c.t,c.c
    else:
        p = np.asarray(p)
        w = np.asarray(w) if len(w) else np.ones(p.shape[:-1])
        net = np.concatenate([p*w[...,None],w[...,None]],axis=-1)
    return NdBSpline((ku,kv),net,(du,dv))


def contact(data,params,fields):
    """Evaluate the contact equation and gradient in material space-time."""
    spline = material_surface(data,params)
    native = Motion(fields).contact(spline)
    if native is not None:
        return native

    def evaluate(x):
        uv,t = x[:,:2],x[:,2]
        q = spline(uv)
        w = q[:,3:]
        p = q[:,:3]/w
        def tangent(h):
            return h[:,:3]-p*h[:,3:]
        hu,hv = spline(uv,nu=(1,0)),spline(uv,nu=(0,1))
        a,b = tangent(hu),tangent(hv)
        normal = np.cross(a,b)
        omega = fields[3](t)
        velocity = fields[2](t)+np.cross(omega,p)
        def dot(l,r):
            return np.sum(l*r,axis=1)
        def partial(dx,du,dv):
            da = du-dx*hu[:,3:]
            db = dv-dx*hv[:,3:]
            dn = np.cross(da,b)+np.cross(a,db)
            return dot(dn,velocity)+dot(normal,np.cross(omega,dx))
        ab = tangent(spline(uv,nu=(1,1)))
        gu = partial(a/w,tangent(spline(uv,nu=(2,0))),ab)
        gv = partial(b/w,ab,tangent(spline(uv,nu=(0,2))))
        gt = dot(normal,fields[2](t,1)+np.cross(fields[3](t,1),p))
        return p,dot(normal,velocity),np.c_[gu,gv,gt]
    return evaluate


def slopes(x,gradient,turn_profile=False):
    # Fix tau=t+a*u+b*v. At constant tau the normal to a contact section
    # is (gu-a*gt,gv-b*gt). Seek a slow turn of this normal along tau.
    candidates = []
    offsets = (0.,.04,-.04) if turn_profile else (0.,)
    for a,b in ((u,v) for u in np.linspace(-.32,.32,17) for v in offsets):
        t = x[:,2]+a*x[:,0]+b*x[:,1]
        if np.ptp(t)<=0:
            continue
        t = (t-min(t))/np.ptp(t)
        phi = np.unwrap(np.arctan2(gradient[:,1]-b*gradient[:,2],gradient[:,0]-a*gradient[:,2]))
        if abs(phi[-1]-phi[0])>np.pi:
            continue
        bins = np.minimum((t*36).astype(int),35)
        lo = np.full(36,np.inf)
        hi = -lo
        np.minimum.at(lo,bins,phi)
        np.maximum.at(hi,bins,phi)
        variation = (np.maximum(hi[1:],hi[:-1])-np.minimum(lo[1:],lo[:-1])).max()
        if variation<np.pi:
            candidates.append((variation+.125*np.sum(abs(np.diff(t))),(a,b)))
    return [a for _,a in sorted(candidates)]


def rotate(data,params,fields,dense=False,pinches=()):
    origin,size = params.min(0),np.ptp(params,axis=0)
    if size.min()<=0 or min(data[:2])<2:
        return None
    evaluate = contact(data,params,fields)
    x = (params-origin)/size
    gradient = evaluate(params)[2]*size
    # Always try physical time as a section parameter. It admits
    # a predictor from opposite sides of the same contact section.
    candidates = slopes(x,gradient,turn_profile=data[1]>2)[:3]
    # The margin allows local reprojection near a clamped end. It
    # may extend beyond the domain of a real contact root, so retry
    # the exact extent. A pinch must keep its original boundary.
    for pad in ((0.,) if pinches else (1.e-5,0.)):
        for slope in dict.fromkeys([*candidates,(0.,0.)]):
            result = tilted(evaluate,fields,x,gradient,origin,size,slope,dense,pinches,pad)
            if result is not None:
                return result
    return None


def _stretch(v):
    # F(0)=0, F(1)=1. F' at the rails is 2/3, so 24 spans have the
    # old 36-span spacing to first order there. See stripSecant in Lean.
    return v + v*(1-v)*(2*v-1)/3


def _inverse_strip(s):
    # F' is between 2/3 and 7/6 on [0,1]. Continue linearly outside
    # the strip for the temporary predictors used in coedge correction.
    z = np.clip(s, 0., 1.)
    x = z.copy()
    for _ in range(6):
        x -= (_stretch(x)-z)/(2./3. + 2*x*(1-x))
    return x + 1.5*(s-z)


def _tensor_grid(solve, y, v, old=None):
    """Reuse solved contact points only at identical parameter pairs."""
    if old is None:
        a, b = np.meshgrid(y, v, indexing='ij')
        points = solve(a.ravel(), b.ravel())
        return None if points is None else points.reshape(len(y), len(v), 3)
    a, b, previous = old
    _, i, ia = np.intersect1d(y, a, return_indices=True)
    _, j, jb = np.intersect1d(v, b, return_indices=True)
    world = np.empty((len(y), len(v), 3))
    world[np.ix_(i, j)] = previous[np.ix_(ia, jb)]
    missing = np.ones(world.shape[:2], bool)
    missing[np.ix_(i, j)] = False
    rows, cols = np.nonzero(missing)
    if len(rows):
        points = solve(y[rows], v[cols])
        if points is None:
            return None
        world[rows, cols] = points
    return world


def _fit(y, v, ys, vs, world, k):
    cu = make_interp_spline(y, world, k=k, t=ys)
    cv = make_interp_spline(v, cu.c.transpose(1, 0, 2), k=k, t=vs)
    return k, k, ys, vs, cv.c.transpose(1, 0, 2), []


def _refine(net, uv, target, by, bv, solve, extended=False):
    """Test intermediate sections and all trim stations against the contact."""
    k, _, ys, vs, poles, _ = net
    spline = NdBSpline((ys, vs), poles, (k, k))

    def probes(b):
        # Between the inner Chebyshev nodes of the degree-eight fit.
        return (b[:-1, None]+np.diff(b)[:, None]*np.array([.222, .402, .598, .778])).ravel()

    def pairs(a, b):
        return np.stack(np.meshgrid(a, b, indexing='ij'), axis=-1).reshape(-1, 2)

    # On a knot line only one interpolant contributes an error. Refine
    # that axis alone. A bad trim station can implicate both axes.
    yprobe = pairs(probes(by), bv)
    vprobe = pairs(by, probes(bv))
    grid = np.vstack((yprobe, vprobe))
    exact = solve(grid[:, 0], grid[:, 1])
    if exact is None:
        return None
    q = np.vstack((uv, grid))
    delta = spline(q)-np.vstack((target, exact))
    normal = np.cross(spline(q, nu=(1, 0)), spline(q, nu=(0, 1)))
    h = np.linalg.norm(normal, axis=1)
    if not np.isfinite(delta).all() or not np.isfinite(h).all() or h.min() <= 0:
        return None
    # Test the normal component before tangential reprojection. Also
    # bound total displacement inside the chart corrector's capture range.
    bad = ((abs(np.sum(delta*normal, axis=1)) > 4.e-7*h)
           | (np.linalg.norm(delta, axis=1) > 1.6e-4))
    # Reprojection cannot step past a clamped chart boundary. Refine
    # the endpoint spans if full displacement exceeds the trim budget.
    boundary = np.any((uv <= 1.e-10) | (uv >= 1.-1.e-10), axis=1)
    bad[:len(uv)] |= boundary & (np.linalg.norm(delta[:len(uv)], axis=1) > 5.e-7)
    if extended:
        # Tangential error can turn into a normal error on a curved
        # strip. Check the residual after one bounded projection.
        j = np.flatnonzero(np.linalg.norm(delta[:len(uv)],axis=1)>4.e-7)
        if len(j):
            a = uv[j]
            jac = np.stack([spline(a,nu=d) for d in ((1,0),(0,1))],axis=2)
            step = (np.linalg.pinv(jac)@delta[j,:,None]).squeeze(2)
            new = np.clip(a-step,0.,1.)
            bad[j] |= np.linalg.norm(spline(new)-target[j],axis=1)>4.e-7
    if not np.any(bad):
        return ()

    def bisect(b, x):
        j = np.unique(np.clip(np.searchsorted(b, x)-1, 0, len(b)-2))
        return np.sort(np.r_[b, (b[j]+b[j+1])*.5])

    a, b = len(uv), len(uv)+len(yprobe)
    ybad = q[:b][bad[:b], 0]
    vbad = np.r_[q[:a][bad[:a], 1], q[b:][bad[b:], 1]]
    return bisect(by, ybad), bisect(bv, vbad)


def _adaptive(solve, by, bv, uv, target, k, extended=False):
    """Refine a turning strip with a larger budget for fixed-time sections."""
    def warped(y, v):
        return solve(y, _stretch(v))

    if _tensor_grid(warped, by, bv) is None:
        return None
    old = None
    for _ in range(14 if extended else 4):
        if (len(by)-1)*(len(bv)-1) >= (24000 if extended else 96*36):
            break
        y, ys = chart_nodes(by, k)
        v, vs = chart_nodes(bv, k)
        world = _tensor_grid(warped, y, v, old)
        if world is None:
            break
        net = _fit(y, v, ys, vs, world, k)
        split = _refine(net, uv, target, by, bv, warped,extended)
        if split is None:
            break
        if not split:
            return net
        old = y, v, world
        by, bv = split
    return None


def _section_seed(t, strip, r, y, v, guess):
    """Interpolate the extreme visits of the projected trim at each time.

    Nearest samples alone can switch branches inside the strip. Preserve
    that fallback outside the trim and where both visits coincide. Newton
    still has to solve the contact equation at every interpolation node.
    """
    levels,ids = np.unique(y,return_inverse=True)
    left,right = np.full(len(levels),np.inf),np.full(len(levels),-np.inf)
    a,b = np.zeros(len(levels)),np.zeros(len(levels))
    for i in range(len(t)):
        p,q = t[i-1],t[i]
        if p==q:
            continue
        js = np.arange(np.searchsorted(levels,min(p,q)),
                       np.searchsorted(levels,max(p,q),'right'))
        if not len(js):
            continue
        w = (levels[js]-p)/(q-p)
        u = strip[i-1]+(strip[i]-strip[i-1])*w
        d = r[i-1]+(r[i]-r[i-1])*w
        for extreme,value,sign in ((left,a,1),(right,b,-1)):
            take = u*sign<extreme[js]*sign
            extreme[js[take]] = u[take]
            value[js[take]] = d[take]
    good = (right-left>1.e-8)[ids]
    j = ids[good]
    weight = np.clip((v[good]-left[j])/(right[j]-left[j]),0.,1.)
    guess[good] = a[j]+(b[j]-a[j])*weight
    return guess


def tilted(evaluate,fields,x,gradient,origin,size,slope,dense,pinches,pad=0.):
    tau = x[:,2]+x[:,:2]@slope
    low,span = tau.min(),np.ptp(tau)
    if span<=0:
        return None
    low,span = low-pad,span+2*pad
    fixed_time = tuple(slope)==(0.,0.)
    t = (tau-low)/span
    unit = gradient[:,:2].copy()
    unit -= np.outer(gradient[:,2],slope)
    length = np.linalg.norm(unit,axis=1)
    if min(length)<=0:
        return None
    unit /= length[:,None]

    def basis(n):
        knots = np.r_[np.zeros(3),np.linspace(0,1,n+1),np.ones(3)]
        return BSpline(knots,np.eye(n+3),3)

    # Maximize the minimum directional derivative at all trim stations.
    basis_d = basis(8)
    b = basis_d(t)
    a = np.c_[b*unit[:,:1],b*unit[:,1:]]
    lp = linprog(np.r_[np.zeros(a.shape[1]),-1.],np.c_[-a,np.ones(len(a))],
                 np.zeros(len(a)),bounds=(-1.,1.))
    if not lp.success or lp.fun>=0:
        return None
    line = BSpline(basis_d.t,lp.x[:-1].reshape(2,-1).T,3)
    def axes(y):
        r = line(y)
        r /= np.linalg.norm(r,axis=1)[:,None]
        return r,np.c_[-r[:,1],r[:,0]]

    if np.any(np.linalg.norm(line(t),axis=1)==0):
        return None
    fr,fs = axes(t)
    r = np.sum(fr*(x[:,:2]-.5),axis=1)
    z = np.sum(fs*(x[:,:2]-.5),axis=1)
    band = basis(24)
    # Cover the projected chords too, including sparse endpoint traces.
    steps = np.maximum(1,np.ceil(abs(np.diff(t))*300)).astype(int)
    loc = np.r_[np.concatenate([np.linspace(i,i+1,count,endpoint=False)
                                for i,count in enumerate(steps)]),len(t)-1]
    idx = np.arange(len(t))
    mat = band(np.interp(loc,idx,t))
    targets = np.interp(loc,idx,z)
    def bound(sign):
        y = sign*targets
        lp = linprog(-np.ones(mat.shape[1]),mat,y-.008,bounds=(y.min()-.05,y.max()))
        return sign*lp.x if lp.success else None
    left,right = bound(1),bound(-1)
    if left is None or right is None:
        return None
    width = BSpline(band.t,right-left,3)
    lower = BSpline(band.t,left,3)
    from scipy.interpolate import PPoly
    extrema = PPoly.from_spline(width).derivative().roots(extrapolate=False)
    if np.min(width(np.r_[band.t,extrema[np.isfinite(extrema)]]))<=0:
        return None
    strip = (z-lower(t))/width(t)
    # Prefer the same section over a distant section with a similar
    # lateral coordinate when initializing a new contact root.
    seed = cKDTree(np.c_[15*t,strip])
    def solve(y,v):
        h = width(y)
        if min(h)<=0:
            return None
        guess = r[seed.query(np.c_[15*y,v])[1]]
        if fixed_time:
            guess = _section_seed(t,strip,r,y,v,guess)
        dr,ds = axes(y)
        foot = .5+ds*(lower(y)+v*h)[:,None]
        base = origin+size*np.c_[foot,low+y*span-foot@slope]
        axis = size*np.c_[dr,-dr@np.array(slope)]
        world = np.empty_like(base)
        # Once a station converges more tightly than the batch criterion
        # it no longer needs surface second derivatives on subsequent steps.
        # Near a turning contact a few stations can need more than 16
        # clipped Newton steps. Only unresolved stations keep iterating.
        ids = np.arange(len(y))
        for _ in range(48):
            q = base[ids]+axis[ids]*guess[ids,None]
            p,g,d = evaluate(q)
            pivot = np.sum(d*axis[ids],axis=1)
            if not np.isfinite(pivot).all() or np.any(pivot==0):
                return None
            step = g/pivot
            if not np.isfinite(step).all():
                return None
            done = abs(step)<2.e-13
            if abs(step).max()<5.e-11:
                done[:] = True
            if np.any(done):
                if pivot[done].min()<=0:
                    return None
                time = q[done,2]
                world[ids[done]] = np.einsum('ij,ijk->ik',p[done],fields[1](time))+fields[0](time)
                ids = ids[~done]
                if len(ids)==0:
                    return world
            guess[ids] -= np.clip(step[~done],-.2,.2)
        return None

    k = 8
    def axis(n,q):
        breaks = np.linspace(0.,1.,n+1)
        for value in q[list(pinches)]:
            if np.min(abs(breaks-value))>1.e-8:
                breaks = np.sort(np.r_[breaks,value])
        return breaks
    # Keep the fitted strip's section axis, including every break of
    # the direction and width splines. Only the transverse coordinate
    # changes. The pinch knots must follow the same inverse as the trim.
    net = None
    if dense and np.all((0. <= strip) & (strip <= 1.)):
        inverse = _inverse_strip
        s = inverse(strip)
        if fixed_time:
            target = solve(t,strip)
            if target is None:
                return None
        else:
            q = origin+x*size
            target = np.einsum('ij,ijk->ik', evaluate(q)[0], fields[1](q[:,2])) + fields[0](q[:,2])
        net = _adaptive(solve, axis(72,t), axis(24,s), np.c_[t,s], target, k, extended=fixed_time)
    if net is None:
        inverse = np.asarray
        ny,nv = (96,36) if dense else (48,16)
        s = strip
        by,bv = axis(ny,t),axis(nv,s)
        if _tensor_grid(solve, by, bv) is None:
            return None
        y,ys = chart_nodes(by,k)
        v,vs = chart_nodes(bv,k)
        world = _tensor_grid(solve, y, v)
        if world is None:
            return None
        net = _fit(y, v, ys, vs, world, k)

    def transform(q):
        a=(q-origin)/size
        y=(a[:,2]+a[:,:2]@slope-low)/span
        z=np.sum(axes(y)[1]*(a[:,:2]-.5),axis=1)
        return np.c_[y,inverse((z-lower(y))/width(y))]
    def cap(q):
        q=q.copy()
        for _ in range(12):
            _,g,d=evaluate(q)
            f=d[:,:2]*size[:2]
            den = np.sum(f*f,axis=1)
            if min(den)<=0:
                return None
            delta = g[:,None]*f/den[:,None]
            q[:,:2]-=delta*size[:2]
            if np.max(abs(delta))<1.e-11:
                return q
        return None
    return net,np.c_[t,s],RotatingMap(transform,cap)
