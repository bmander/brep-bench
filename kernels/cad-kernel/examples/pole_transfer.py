"""Transfer large polynomial control grids to OCCT in one stream.

This is an in-memory adapter, never a persisted file format. Enable it
only after checking the installed BinTools writer against a known net.
"""
from functools import lru_cache
from io import BytesIO
from struct import pack

import numpy as np
from OCP.BinTools import BinTools_SurfaceSet
from OCP.Geom import Geom_BSplineSurface


def _header(du, dv, nu, nv, ku, kv):
    # Type, two rational flags, two periodic flags, degrees and sizes.
    return b'Surfaces 1\n' + pack('=5B2H4i', 9, 0, 0, 0, 0, du, dv, nu, nv, ku, kv)


def _record(du, dv, u, v, poles):
    nu, nv, _ = poles.shape

    def knots(axis):
        values, counts = np.unique(axis, return_counts=True)
        entries = np.empty(len(values), dtype=[('knot', '=f8'), ('mult', '=i4')])
        entries['knot'], entries['mult'] = values, counts
        return entries

    ku, kv = knots(u), knots(v)
    hdr = _header(du, dv, nu, nv, len(ku), len(kv))
    return b''.join((hdr, np.ascontiguousarray(poles, dtype='=f8'), ku, kv))


def _bytes(sheet):
    table = BinTools_SurfaceSet()
    table.Add(sheet)
    buf = BytesIO()
    table.Write(buf)
    return buf.getvalue()


@lru_cache(maxsize=1)
def _compatible(surface):
    # Different degrees, row counts, and multiplicities on the two axes.
    args = (1, 2, [0., 0., 1., 1.], [0., 0., 0., .25, 1., 1., 1.],
            np.arange(24.).reshape(2, 4, 3))
    return _bytes(surface(*args, [])) == _record(*args)


def transfer(du, dv, u, v, poles, reference):
    """Return None for unrecognized layouts or invalid input dimensions."""
    if (poles.ndim != 3 or poles.shape[2] != 3 or
            not 1 <= du <= 25 or not 1 <= dv <= 25):
        return None
    for axis, degree, n in zip((u, v), (du, dv), poles.shape):
        if (n <= degree or np.shape(axis) != (n + degree + 1,) or
                not np.isfinite(axis).all() or not np.all(np.diff(axis) >= 0)):
            return None
    if not _compatible(reference):
        return None
    data = _record(du, dv, u, v, poles)
    table = BinTools_SurfaceSet()
    table.Read(BytesIO(data))
    sheet = table.Surface(1)
    if isinstance(sheet, Geom_BSplineSurface) and _bytes(sheet) == data:
        return sheet
    return None


def read_poles(sheet):
    """Extract an independent grid from a polynomial OCCT surface."""
    nu, nv = sheet.NbUPoles(), sheet.NbVPoles()
    if (nu*nv >= 16384 and isinstance(sheet, Geom_BSplineSurface)
            and not (sheet.IsURational() or sheet.IsVRational()
                     or sheet.IsUPeriodic() or sheet.IsVPeriodic())):
        from trim_panels import _surface_by_row
        try:
            if _compatible(_surface_by_row):
                data = _bytes(sheet)
                ku, kv = sheet.NbUKnots(), sheet.NbVKnots()
                prefix = _header(sheet.UDegree(), sheet.VDegree(), nu, nv, ku, kv)
                if (data.startswith(prefix) and
                        len(data) == len(prefix) + nu*nv*24 + (ku+kv)*12):
                    values = np.frombuffer(data, '=f8', nu*nv*3, len(prefix))
                    return values.reshape(nu, nv, 3).copy()
        except (AttributeError, TypeError, RuntimeError):
            pass
    return np.array([[sheet.Pole(i+1, j+1).Coord() for j in range(nv)]
                     for i in range(nu)])
