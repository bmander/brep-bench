"""Optional batched evaluation of local spline derivatives for Newton solves."""
import ctypes

import numpy as np
from scipy.interpolate import BSpline

from trim_sampling import KERNEL

_size, _ptr = ctypes.c_size_t, ctypes.c_void_p
_available = KERNEL is not None and all(hasattr(KERNEL, name) for name in ('chart_contact', 'chart_twist'))
if _available:
    _path = [_size, _size, _ptr, _ptr]
    _samples = [_size, _ptr, _ptr]
    KERNEL.chart_twist.argtypes = _path + _samples
    KERNEL.chart_twist.restype = ctypes.c_bool
    KERNEL.chart_contact.argtypes = _path + [_size]*4 + [_ptr]*3 + _samples
    KERNEL.chart_contact.restype = ctypes.c_bool


def _array(a):
    return np.require(a, dtype=np.float64, requirements=['C', 'A'])


def _regular_ends(t, k):
    # Continuation uses the first and last polynomial pieces. Defer to
    # SciPy for a zero-width end span (e.g. an unclamped vector).
    return t[k] < t[k+1] and t[-k-2] < t[-k-1]


class Motion:
    """Pair translation and spin on a common time basis when possible."""

    def __init__(self, fields):
        self.fields = fields
        self.args = None
        if not _available:
            return
        v, w = fields[2:]
        if (not all(isinstance(f, BSpline) and f.axis == 0 and f.extrapolate is True
                    and f.c.dtype == np.float64 for f in (v, w))
                or not 1 <= v.k == w.k <= 9 or not np.array_equal(v.t, w.t)):
            return
        n = len(v.t)-v.k-1
        if (n <= v.k or not _regular_ends(v.t, v.k)
                or v.c[:n].shape != (n, 3) or w.c[:n].shape != (n, 3)):
            return
        self.knots = _array(v.t)
        # BSpline.derivative pads the coefficient array with unused
        # rows. Only the first n coefficients enter any active stencil.
        self.coeff = _array(np.hstack((v.c[:n], w.c[:n])))
        self.args = v.k, n, self.knots.ctypes.data, self.coeff.ctypes.data

    def sample(self, t):
        if self.args:
            t = _array(t)
            out = np.empty((*t.shape, 2, 6))
            if KERNEL.chart_twist(*self.args, t.size, t.ctypes.data, out.ctypes.data):
                return out[..., 0, :], out[..., 1, :]
        def pair(order):
            return np.concatenate([f(t, nu=order) for f in self.fields[2:]], axis=-1)
        return pair(0), pair(1)

    def contact(self, spline):
        if (not self.args or len(spline.k) != 2 or not spline.extrapolate
                or spline.c.dtype != np.float64
                or not all(2 <= k <= 3 and _regular_ends(t, k)
                           for t, k in zip(spline.t, spline.k))):
            return None
        u, v = map(_array, spline.t)
        p = _array(spline.c)
        nu, nv = (len(t)-k-1 for t, k in zip((u, v), spline.k))
        if p.shape != (nu, nv, 4):
            return None

        def evaluate(x):
            x = _array(x)
            if x.ndim != 2 or x.shape[1] != 3:
                raise ValueError('expected material coordinates and time')
            out = np.empty((len(x), 7))
            if not KERNEL.chart_contact(*self.args, *spline.k, nu, nv, u.ctypes.data,
                                        v.ctypes.data, p.ctypes.data, len(x),
                                        x.ctypes.data, out.ctypes.data):
                raise ValueError('invalid contact spline')
            return out[:, :3], out[:, 3], out[:, 4:]
        return evaluate


_profile = getattr(KERNEL, 'trim_profile_grid', None)
if _profile is not None:
    _profile.argtypes = [_size]*2 + [_ptr]*6
    _profile.restype = ctypes.c_bool


def profile_grid(h, a, speed, spin, seed):
    """Solve an entire quadratic grid or request the ordinary fallback."""
    if _profile is None:
        return None
    nu, nt = len(h), len(speed)
    h, a, speed, spin = map(_array, (h, a, speed, spin))
    v = np.array(seed, dtype=np.float64, order='C', copy=True)
    if (h.shape != (nu,3,4) or a.shape != h.shape or speed.shape != (nt,3)
            or spin.shape != speed.shape or v.shape != (nu,nt,1)):
        raise ValueError('invalid quadratic contact grid')
    out = np.empty((nu,nt,3))
    if not _profile(nu, nt, h.ctypes.data, a.ctypes.data, speed.ctypes.data,
                    spin.ctypes.data, v.ctypes.data, out.ctypes.data):
        return None
    return out


def reference_profile(h, a, speed, omega, seed):
    """Test the reference arithmetic independently of the Rust solver."""
    if seed.size>=4096:
        i,j = (np.linspace(0,n-1,min(n,k),dtype=int)
               for n,k in zip(seed.shape,(32,16)))
        trial = _profile_iterations(h[i],a[i],speed[j],omega[j],
                                    seed[np.ix_(i,j)],subset=True)
        if trial is None:
            return None
    return _profile_iterations(h,a,speed,omega,seed.copy())


def _profile_iterations(h,a,speed,omega,v,*,subset=False):
    h0,h1,h2 = h.transpose(1,0,2)[:,:,None,:]
    a0,a1,a2 = a.transpose(1,0,2)[:,:,None,:]
    def evaluate(v):
        def quad(a,b,c):
            return (1-v)**2*a+2*v*(1-v)*b+v**2*c
        def diff(a,b,c):
            return 2*((1-v)*(b-a)+v*(c-b))
        h = quad(h0,h1,h2)
        p = h[...,:3]/h[...,3:]
        def project(a):
            return a[...,:3]-p*a[...,3:]
        hu = quad(a0,a1,a2)
        hv = diff(h0,h1,h2)
        a,b = project(hu),project(hv)
        dv = b/h[...,3:]
        normal = np.cross(a,b)
        dn = np.cross(project(diff(a0,a1,a2)),b) + np.cross(a,
             project(2*(h0-2*h1+h2))-dv*hv[...,3:])
        w = speed+np.cross(omega,p)
        def dot(x,y):
            return np.sum(x*y,axis=-1,keepdims=True)
        d = dot(dn,w)+dot(normal,np.cross(omega,dv))
        g = dot(normal,w)
        return p,g/d,d
    with np.errstate(invalid='ignore',divide='ignore',over='ignore'):
        for _ in range(12):
            p,delta,d = evaluate(v)
            if np.max(abs(delta))<1.e-11:
                if not subset:
                    if (not np.isfinite(p).all() or d.min()*d.max()<=0
                            or v.min() < -1 or v.max()>2):
                        return None
                    return p
                # The subset can converge before the remaining rows.
                # Look for a possible stopping time across all steps.
                if (np.isfinite(p).all() and (d.min()>0 or d.max()<0)
                        and v.min()>=-1 and v.max()<=2):
                    return p
            v -= np.clip(delta,-.25,.25)
    return None
