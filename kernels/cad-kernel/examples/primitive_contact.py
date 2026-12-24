"""Exact source placement and normal speed for plane and cylinder crossings."""
import ctypes
import numpy as np
from trim_sampling import KERNEL

_native = getattr(KERNEL,'trim_primitive_contact',None)
if _native is not None:
    _native.argtypes = [ctypes.c_void_p,ctypes.c_void_p]
    _native.restype = None


def primitive(source,fields):
    kind,(o,z,x),*data = source
    o,z,x = np.asarray([o,z,x],dtype=float)
    y = np.cross(z,x)
    if kind=='plane':
        radius = 0.
    elif kind=='cylinder' and data[0]>0:
        radius = data[0]
    else:
        raise ValueError('unsupported primitive')
    def evaluate(q):
        u,v,t = q
        velocity,spin = fields[2](t),fields[3](t)
        if _native is not None:
            row = np.r_[o,z,x,velocity,spin,u,v,radius].astype(np.float64)
            if row.shape!=(18,):
                raise ValueError('invalid primitive frame')
            result = np.empty(4)
            _native(row.ctypes.data,result.ctypes.data)
            return result[:3],result[3]
        if radius:
            n = np.cos(u)*x+np.sin(u)*y
            base = o+v*z
        else:
            n = z
            base = o+u*x+v*y
        return base+radius*n,n@(velocity+np.cross(spin,base))
    return evaluate
