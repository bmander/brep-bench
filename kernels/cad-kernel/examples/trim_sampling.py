"""Batch trim probes on immutable exchange nets, with OCCT fallback."""
import ctypes
import os
import sys
from pathlib import Path
from weakref import WeakKeyDictionary

import numpy as np


def native_kernel():
    """Use the local release example if built alongside this exporter."""
    name = {'darwin': 'libtrim_kernel.dylib', 'win32': 'trim_kernel.dll'}.get(
        sys.platform, 'libtrim_kernel.so')
    target = Path(os.environ.get('CARGO_TARGET_DIR', Path(__file__).resolve().parents[1]/'target'))
    path = target / 'release' / 'examples' / name
    if not path.is_file():
        return None
    kernel = ctypes.CDLL(str(path))
    points = kernel.trim_points
    size, ptr = ctypes.c_size_t, ctypes.c_void_p
    points.argtypes = [size]*4 + [ptr]*4 + [size, ptr, ptr]
    points.restype = ctypes.c_bool
    kernel.trim_slabs.argtypes = [size, size, ptr, ptr, ptr, ptr]
    kernel.trim_slabs.restype = ctypes.c_bool
    return kernel


KERNEL = native_kernel()


class TrimSampler:
    def __init__(self):
        self.points = KERNEL.trim_points if KERNEL else None
        self.nets = WeakKeyDictionary()

    def register(self, sheet, du, dv, u, v, poles, weights):
        if self.points is None:
            return
        # Keep independent, aligned snapshots through the final trim probe.
        # Segment() is applied only to unregistered copies after splitting.
        u, v, p, w = (np.array(x, dtype=np.float64, order='C', copy=True)
                      for x in (u, v, poles, weights))
        if (p.ndim != 3 or p.shape[2] != 3 or
                u.shape != (p.shape[0]+du+1,) or v.shape != (p.shape[1]+dv+1,) or
                (w.size and w.shape != p.shape[:2])):
            return
        self.nets[sheet] = (du, dv, u, v, p, w)

    def evaluate(self, sheet, uv):
        net = self.nets.get(sheet)
        if net is not None:
            du, dv, u, v, p, w = net
            uv = np.require(uv, dtype=np.float64, requirements=['C', 'A'])
            if uv.shape != (len(uv), 2):
                raise ValueError('expected UV pairs')
            result = np.empty((len(uv), 3))
            if self.points(du, dv, *p.shape[:2], u.ctypes.data, v.ctypes.data,
                           p.ctypes.data, w.ctypes.data if w.size else None,
                           len(uv), uv.ctypes.data, result.ctypes.data):
                for i in np.flatnonzero(~np.isfinite(result[:,0])):
                    result[i] = sheet.Value(*uv[i]).Coord()
                return result
        return np.array([sheet.Value(a,b).Coord() for a,b in uv])


def slabs(point, directions, boxes):
    """Intersections of unoriented lines and enlarged, closed face boxes."""
    point, d, boxes = (np.require(x, dtype=np.float64, requirements=['C','A'])
                       for x in (point, directions, boxes))
    if point.shape != (3,) or d.shape != (len(d),3) or boxes.shape != (len(boxes),2,3):
        raise ValueError('invalid slab query')
    if KERNEL is None:
        if not (np.isfinite(point).all() and np.isfinite(d).all()
                and np.isfinite(boxes).all() and np.all(d != 0.)):
            return None
        # Same outward-rounded slab intervals as the Rust kernel.
        d = d[:,None,:]
        a, b = boxes[:,0]-point, boxes[:,1]-point
        lo = np.nextafter(np.where(d>0,a,-b), -np.inf)
        hi = np.nextafter(np.where(d>0,b,-a), np.inf)
        lo = np.nextafter(lo/abs(d), -np.inf).max(2)
        hi = np.nextafter(hi/abs(d), np.inf).min(2)
        return np.stack([lo,hi],axis=-1)
    result = np.empty((len(d), len(boxes), 2))
    if KERNEL.trim_slabs(len(d),len(boxes),point.ctypes.data,d.ctypes.data,
                         boxes.ctypes.data,result.ctypes.data):
        return result
    return None
