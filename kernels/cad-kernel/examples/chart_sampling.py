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
                or v.c.shape != (n, 3) or w.c.shape != (n, 3)):
            return
        self.knots = _array(v.t)
        self.coeff = _array(np.hstack((v.c, w.c)))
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
