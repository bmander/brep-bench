"""Adaptive pcurve sections in the product of two surface charts.

See PairedSection.lean. Only the two *new* inverse visits are solved.
The two lifts always share a clock and retain the original stations.
"""
import numpy as np
from scipy.interpolate import make_interp_spline

from trim_accel import section_midpoints


def paired_section(left, right, sampler, derivative, axis=4):
    """Use a monotone coordinate for crossings or a chord section at a fold."""
    (a,t,x),(b,_,y) = left,right
    q = np.c_[x,y]
    fixed = axis < 4
    scale = np.ones(4)
    if fixed:
        delta = np.diff(q[:,axis])
        if not (np.all(delta>0) or np.all(delta<0)):
            return None
    else:
        bounds = np.array([a.Bounds(),b.Bounds()]).reshape(4,2)
        scale = bounds[:,1]-bounds[:,0]
        if not np.all(np.isfinite(scale) & (scale>0)):
            return None

    def midpoint(l,r):
        mid = (l+r)*.5
        chord = (r-l)/scale
        length = np.linalg.norm(chord)
        normal = np.eye(4)[axis] if fixed else chord/length
        project = np.eye(4)-np.outer(normal,normal)
        best,err = mid,np.inf
        uv = mid
        for _ in range(24):
            p,u = derivative(a,uv[:2])
            z,v = derivative(b,uv[2:])
            gap = np.linalg.norm(z-p)
            if gap<err:
                best,err = uv,gap
            if gap<1.e-8:
                break
            jac = (np.c_[u,-v]*scale)@project
            step = np.linalg.lstsq(jac,z-p,rcond=1.e-10 if fixed else 1.e-6)[0]
            if not fixed and np.linalg.norm(step)>.5*length:
                step = np.linalg.lstsq(jac,z-p,rcond=.01)[0]
            if np.linalg.norm(step)<1.e-14:
                break
            uv = uv+scale*(project@step)
            if (not np.isfinite(uv).all() or
                    (not fixed and np.linalg.norm((uv-mid)/scale)>.75*length)):
                break
        return best

    def images(rows):
        return sampler.evaluate(a,rows[:,:2]),sampler.evaluate(b,rows[:,2:])

    # Near tangencies can have a residual floor even at the best
    # section. Leave room for interpolation below the 1e-6 mm audit.
    target = 7.e-7 if fixed else 9.6e-7
    for _ in range(32):
        steps = (abs(np.diff(q[:,axis])) if fixed else
                 np.linalg.norm(np.diff(q/scale,axis=0),axis=1))
        if len(q)>4096 or not np.all(steps>0):
            return None
        u = np.r_[0.,np.cumsum(steps)]
        u *= t[-1]/u[-1]
        if not np.all(np.diff(u)>0):
            return None
        c = make_interp_spline(u,q,k=min(3,len(q)-1))
        probes = u[:-1,None]+np.diff(u)[:,None]*np.arange(1,32)/32
        p,z = images(c(probes.ravel()))
        gap = np.linalg.norm(p-z,axis=1).reshape(-1,31)
        if not np.isfinite(gap).all():
            return None
        ids = np.flatnonzero(gap.max(1)>target)
        if not len(ids):
            return (a,u,q[:,:2]),(b,u,q[:,2:])
        pairs = np.stack([q[ids],q[ids+1]],axis=1)
        extra = section_midpoints(sampler,a,b,pairs,scale,axis,midpoint)
        if not np.isfinite(extra).all():
            return None
        p,z = images(extra)
        if not np.all(np.linalg.norm(p-z,axis=1)<1.e-6):
            return None
        if fixed:
            # A coordinate plane may meet a different branch far from
            # the local crossing. Require both spatial subchords to shrink.
            l,r = [sampler.evaluate(a,pts[:,:2]) for pts in (q[ids],q[ids+1])]
            d = np.linalg.norm(r-l,axis=1)
            if any(np.any(np.linalg.norm(p-w,axis=1)>=d) for w in (l,r)):
                return None
        q = np.insert(q,ids+1,extra,axis=0)
    return None
