"""Local chart and trim decisions for the analytical sweep builder."""
import ctypes

import numpy as np
from scipy.interpolate import make_interp_spline
from scipy.optimize import linprog

from trim_sampling import KERNEL

_native = getattr(KERNEL, 'trim_section_basis', None)
if _native is not None:
    _native.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_void_p]
    _native.restype = ctypes.c_size_t


def basis(n, fixed):
    """Orthonormal columns spanning the normal section with fixed rows removed."""
    n = np.require(n, dtype=np.float64, requirements=['C','A'])
    if n.shape != (4,) or np.shape(fixed) != (4,):
        raise ValueError("expected two pairs of coordinates")
    if _native is not None:
        out = np.empty((3,4))
        mask = sum(1 << int(j) for j in np.flatnonzero(fixed))
        count = _native(n.ctypes.data, mask, out.ctypes.data)
        return out[:count].T
    w = np.where(fixed, 0., n)
    pivot = np.argmax(abs(w))
    if not np.all(np.isfinite(n)) or w[pivot] == 0:
        return np.empty((4,0))
    w /= abs(w[pivot])
    w[pivot] += np.copysign(np.linalg.norm(w), w[pivot])
    reflector = np.eye(4)-2*np.outer(w,w)/(w@w)
    return reflector[:, (~np.asarray(fixed)) & (np.arange(4)!=pivot)]


def separated(rings, curves):
    """A strict half-plane separator of the *actual* UV control polygons."""
    if len(rings) != 2:
        return False
    def poles(wire):
        parts = []
        for r in wire:
            sheet,t,x = curves[int(r['arc']),int(r['side'])]
            parts.append(make_interp_spline(t,x,k=min(3,len(t)-1)).c)
        return np.vstack(parts)
    a,b = map(poles,rings)
    matrix = np.vstack([np.c_[a,np.ones(len(a))],-np.c_[b,np.ones(len(b))]])
    result = linprog(np.zeros(3),matrix,-np.ones(len(matrix)),bounds=(None,None))
    if not result.success:
        return False
    # Check the proposed separator independently of LP feasibility tolerances.
    margin = 32*np.finfo(float).eps*(abs(matrix)@abs(result.x))
    return np.all(matrix@result.x < -margin)


class Crossing(ValueError):
    def __init__(self, keys):
        super().__init__('invalid panel')
        self.keys = keys


def crossing_keys(face, edges):
    from OCP.BRepCheck import BRepCheck_Wire, BRepCheck_SelfIntersectingWire
    from OCP.TopAbs import TopAbs_WIRE
    from OCP.TopoDS import TopoDS, TopoDS_Edge
    from sweep_solid import explore
    for wire in explore(face,TopAbs_WIRE):
        check = BRepCheck_Wire(TopoDS.Wire_s(wire))
        a,b = TopoDS_Edge(),TopoDS_Edge()
        if check.SelfIntersect(face,a,b)==BRepCheck_SelfIntersectingWire:
            return [key for key,e in edges.items() if e.IsSame(a) or e.IsSame(b)]
    return []


def annuli(prepared, curves, cuts, next_id, panel):
    """Cut an isolated pair of opposite windings on a common periodic support."""
    candidates = {}
    for index,(wire,_) in enumerate(prepared):
        source = wire[0]['source']
        if not source.startswith(('Start(','End(','Face(')):
            continue
        def ends(row):
            s,_,uv = curves[int(row['arc']),int(row['side'])]
            return s, uv[::-1] if row['reversed']=='true' else uv
        sheet,x = ends(wire[0])
        if not sheet.IsUPeriodic():
            continue
        period = sheet.UPeriod()
        delta = ends(wire[-1])[1][-1]-x[0]
        if abs(abs(delta[0])-period)<1.e-10 and abs(delta[1])<1.e-10:
            candidates.setdefault(source,[]).append((index, sheet, x[0], delta))
    skipped = set()
    output = list(prepared)
    for group in candidates.values():
        if len(group)!=2:
            continue
        (i,s,a,u),(j,other,b,v) = group
        contact = prepared[i][0][0]['source'].startswith('Face(')
        if contact and s is not other:
            continue
        if u[0]*v[0]>=0:
            continue
        first,ea = prepared[i]
        second,eb = prepared[j]
        period = s.UPeriod()
        # A cut to the first vertex can cross the trim. Changing the
        # starting coedge translates the entire prefix by one deck step.
        original = first
        for start in range(len(original) if contact else 1):
            first = original[start:]+original[:start]
            a = ends(first[0])[1][0]
            shift = np.array([period*np.rint((a[0]+u[0]-b[0])/period),0.])
            trial = {}
            for r in original[:start]:
                key = int(r['arc']),int(r['side'])
                _,t,x = curves[key]
                trial[key] = s,t,x+u
            for r in second:
                key = int(r['arc']),int(r['side'])
                _,t,x = curves[key]
                trial[key] = s,t,x+shift
            # The two pcurves differ by a period, with the same orientation
            # in solver order. Only their traversals on the sheet are opposite.
            for k,points in enumerate(([a+u,b+shift],[a,b+shift+v])):
                trial[next_id,k] = s,np.array([0.,1.]),np.array(points)
            def cut(side):
                return dict(first[0],arc=str(next_id),side=str(side),
                            reversed='true' if side else 'false')
            ring = first+[cut(0)]+second+[cut(1)]
            try:
                checks = panel(ring,curves | trial)
            except ValueError:
                continue
            if not np.all(np.linalg.norm(checks[next_id,0]-checks[next_id,1],axis=1)<=1.e-6):
                continue
            curves.update(trial)
            cuts[next_id] = first[0],second[0]
            output[i] = ring,max(ea,eb)
            skipped.add(j)
            next_id += 1
            break
    return [p for i,p in enumerate(output) if i not in skipped],next_id


def orientations(u,v,velocity,gradient):
    """Relative signed area of a time graph at regular contact stations."""
    records = np.require(np.stack([u,v,velocity,gradient],axis=1),
                         dtype=np.float64,requirements=['C','A'])
    if records.shape != (len(records),4,3):
        raise ValueError("expected four fields of three-vectors")
    native = getattr(KERNEL,'trim_orientations',None)
    if native is not None:
        native.argtypes = [ctypes.c_size_t,ctypes.c_void_p,ctypes.c_void_p]
        native.restype = ctypes.c_bool
        result = np.empty(len(records))
        if not native(len(records),records.ctypes.data,result.ctypes.data):
            raise ValueError("singular time graph")
        return result
    u,v,w,g = records.transpose(1,0,2)
    def dot(a,b):
        return (a*b).sum(axis=1)
    n = np.cross(u,v)
    mass = dot(n,n)
    if np.any(mass<=np.finfo(float).eps*dot(u,u)*dot(v,v)) or np.any(g[:,2]==0):
        raise ValueError("singular time graph")
    a = dot(np.cross(w,v),n)/mass
    b = dot(np.cross(u,w),n)/mass
    result = (g[:,2]-a*g[:,0]-b*g[:,1])/g[:,2]
    if not np.isfinite(result).all():
        raise ValueError("singular time graph")
    return result
