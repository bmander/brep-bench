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

class RotatingMap(NamedTuple):
    transform: Callable
    cap: Callable


def contact(data,params,fields):
    """Evaluate the contact equation and gradient in material space-time."""
    du,dv,ku,kv,p,w = data
    c = profile(data,params)
    if c is not None and c.c.shape[-1]==4:
        ku,net = c.t,c.c
    else:
        p = np.asarray(p)
        w = np.asarray(w) if len(w) else np.ones(p.shape[:-1])
        net = np.concatenate([p*w[...,None],w[...,None]],axis=-1)
    spline = NdBSpline((ku,kv),net,(du,dv))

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
    for slope in slopes(x,gradient,turn_profile=data[1]>2)[:3]:
        result = tilted(evaluate,fields,x,gradient,origin,size,slope,dense,pinches)
        if result is not None:
            return result
    return None


def tilted(evaluate,fields,x,gradient,origin,size,slope,dense,pinches):
    tau = x[:,2]+x[:,:2]@slope
    low,span = tau.min(),np.ptp(tau)
    if span<=0:
        return None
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
    s = (z-lower(t))/width(t)
    # Prefer the same section over a distant section with a similar
    # lateral coordinate when initializing a new contact root.
    seed = cKDTree(np.c_[15*t,s])
    def solve(y,v):
        y,v = np.meshgrid(y,v,indexing='ij')
        shape = y.shape
        y,v = y.ravel(),v.ravel()
        h = width(y)
        if min(h)<=0:
            return None
        guess = r[seed.query(np.c_[15*y,v])[1]]
        dr,ds = axes(y)
        foot = .5+ds*(lower(y)+v*h)[:,None]
        base = origin+size*np.c_[foot,low+y*span-foot@slope]
        axis = size*np.c_[dr,-dr@np.array(slope)]
        for _ in range(16):
            q = base+axis*guess[:,None]
            p,g,d = evaluate(q)
            pivot = np.sum(d*axis,axis=1)
            if np.any(pivot==0):
                return None
            step = g/pivot
            if not np.isfinite(step).all():
                return None
            if abs(step).max()<5.e-11:
                if pivot.min()<=0:
                    return None
                time = q[:,2]
                world = np.einsum('ij,ijk->ik',p,fields[1](time))+fields[0](time)
                return world.reshape(shape+(3,))
            guess -= np.clip(step,-.2,.2)
        return None

    k = 8
    ny,nv = (96,36) if dense else (48,16)
    # A vertex at a pinch has no regular inverse on the swept
    # surface. Interpolate at its actual parameter to keep a STEP
    # importer from choosing another preimage of the same vertex.
    def axis(n,q):
        breaks = np.linspace(0.,1.,n+1)
        for value in q[list(pinches)]:
            if np.min(abs(breaks-value))>1.e-8:
                breaks = np.sort(np.r_[breaks,value])
        return chart_nodes(breaks,k)
    y,ys = axis(ny,t)
    v,vs = axis(nv,s)
    if solve(y[::k],v[::k]) is None:
        return None
    world = solve(y,v)
    if world is None:
        return None
    cu = make_interp_spline(y,world,k=k,t=ys)
    cv = make_interp_spline(v,cu.c.transpose(1,0,2),k=k,t=vs)
    def transform(q):
        a=(q-origin)/size
        y=(a[:,2]+a[:,:2]@slope-low)/span
        z=np.sum(axes(y)[1]*(a[:,:2]-.5),axis=1)
        return np.c_[y,(z-lower(y))/width(y)]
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
    return (k,k,ys,vs,cv.c.transpose(1,0,2),[]),np.c_[t,s],RotatingMap(transform,cap)
