"""Condition spline charts for STEP on the private exchange copy only."""
import numpy as np
from scipy.interpolate import BSpline

from OCP.BRep import BRep_Tool as B
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.Geom import Geom_BSplineSurface
from OCP.Geom2d import Geom2d_BSplineCurve, Geom2d_Line
from OCP.TopAbs import TopAbs_FORWARD
from OCP.TopExp import TopExp
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt2d, gp_Vec

from compact_step import boxes, knots, replace
from exchange_spline import extension, KERNEL
from sweep_solid import explore, TopAbs_FACE, TopAbs_EDGE


def endpoints(face, *, allow_lines=False):
    """Pair the forward vertices with their own oriented coedge's pcurve."""
    rows = []
    seam = loop = short = False
    for item in explore(face, TopAbs_EDGE):
        edge = TopoDS.Edge_s(item)
        c = B.CurveOnSurface_s(edge, face, 0., 0.)
        if B.Degenerated_s(edge):
            return None
        if not isinstance(c, Geom2d_BSplineCurve) and not (allow_lines and isinstance(c, Geom2d_Line)):
            return None
        v, w = TopExp.FirstVertex_s(edge), TopExp.LastVertex_s(edge)
        a, b = B.Pnt_s(v), B.Pnt_s(w)
        seam |= B.IsClosed_s(edge, face)
        loop |= v.IsSame(w)
        short |= not v.IsSame(w) and a.Distance(b) < 1.e-4
        for t, pt in zip(B.Range_s(edge, face), (a, b)):
            rows.append((*c.Value(t).Coord(), *pt.Coord()))
    if not rows:
        return None
    return np.asarray(rows), short or (seam and loop)


def bounded_solution(matrix, d, limit):
    """Alternate projections on the pole balls and endpoint equations."""
    try:
        inverse = np.linalg.pinv(matrix, rcond=1.e-5)
    except np.linalg.LinAlgError:
        return None
    changes = inverse @ d
    for _ in range(24):
        size = np.linalg.norm(changes, axis=1)
        if size.max() <= limit:
            return changes
        # Clip radially with headroom for final pole rounding. Restore
        # the endpoint constraints by the least Euclidean adjustment.
        shift = changes * np.maximum(0., 1.-.98*limit/np.maximum(size,1.e-30))[:,None]
        changes -= shift - inverse @ (matrix @ shift)
    return None


def corrections(surface, rows, face, budget):
    """Solve only for poles influencing endpoints, constraining neighbors too."""
    # Limit the dense least-squares workspace for very large wire sets.
    # Each row touches at most (du+1)*(dv+1) columns.
    if len(rows)**2 * (surface.UDegree()+1) * (surface.VDegree()+1) > 8_000_000:
        return None
    uv = rows[:, :2]
    d = rows[:, 2:] - [surface.Value(*xy).Coord() for xy in uv]
    if np.max(np.linalg.norm(d, axis=1)) <= 1.e-7:
        return None
    if not hasattr(KERNEL, 'trim_blossom'):
        return None
    hull = boxes(face, True)
    if hull is None:
        return None
    bases = []
    growth = 1.
    for axis, (seq, degree) in enumerate(((surface.UKnotSequence(), surface.UDegree()),
                                          (surface.VKnotSequence(), surface.VDegree()))):
        t = knots(seq)
        if t[0] != t[degree] or t[-1] != t[-degree-1]:
            return None
        growth *= extension(np.unique(t), degree, hull[:, :2, axis]).max()
        bases.append(BSpline.design_matrix(uv[:, axis], t, degree, extrapolate=True))
    a, b = bases
    cols = {}
    for r in range(len(rows)):
        sa = slice(a.indptr[r], a.indptr[r+1])
        sb = slice(b.indptr[r], b.indptr[r+1])
        for i, x in zip(a.indices[sa], a.data[sa]):
            for j, y in zip(b.indices[sb], b.data[sb]):
                if x*y:
                    cols.setdefault((int(i)+1, int(j)+1), np.zeros(len(rows)))[r] = x*y
    matrix = np.array(list(cols.values())).T
    if not np.isfinite(matrix).all() or not np.isfinite(d).all():
        return None
    changes = bounded_solution(matrix, d, budget/growth)
    if changes is None:
        return None
    if not np.max(np.linalg.norm(matrix @ changes - d, axis=1)) <= 1.e-8:
        return None
    result = surface.Copy()
    worst = 0.
    for (i, j), delta in zip(cols, changes):
        pt = surface.Pole(i, j)
        result.SetPole(i, j, pt.Translated(gp_Vec(*delta)))
        worst = max(worst, pt.Distance(result.Pole(i, j)))
    # B-spline values are convex combinations inside the chart. Include
    # extrapolation on terminal knot cells where trims go beyond it.
    if not worst*growth <= budget:
        return None
    return result, worst*growth


def _scale_pcurve(scale):
    def transform(curve, interval):
        z = curve.Copy()
        z.Scale(gp_Pnt2d(0., 0.), scale)
        return z
    return transform


def rescale(surface, scale):
    """Change the UV unit, preserving all 3D points and edge parameters."""
    result = surface.Copy()
    for get, put in ((result.UKnots, result.SetUKnots), (result.VKnots, result.SetVKnots)):
        t = get()
        for i in range(1, t.Length()+1):
            t.SetValue(i, t(i)*scale)
        put(t)
    return result, _scale_pcurve(scale)


def condition(part, budget=2.e-6):
    """Limit incremental surface motion in mm. Always check the written STEP."""
    if not np.isfinite(budget) or budget < 0:
        raise ValueError('expected a finite, nonnegative displacement budget')
    count = units = 0
    worst = 0.
    for i, item in enumerate(explore(part, TopAbs_FACE)):
        f = TopoDS.Face_s(item.Oriented(TopAbs_FORWARD))
        s = B.Surface_s(f)
        if not isinstance(s, Geom_BSplineSurface) or not f.Location().IsIdentity():
            continue
        info = endpoints(f)
        if info is None:
            continue
        rows, scale = info
        edit = None
        if not (s.IsUPeriodic() or s.IsVPeriodic() or s.IsURational() or s.IsVRational()):
            edit = corrections(s, rows, f, budget)
        if edit is None and not scale:
            continue
        z, cost = edit or (s, 0.)
        transform = None
        if scale:
            # A power of two keeps the binary significands unchanged.
            z, transform = rescale(z, 128.)
        replace(f, z, 1.e-7, transform)
        if not BRepCheck_Analyzer(f).IsValid():
            undo = _scale_pcurve(1./128.) if scale else None
            replace(f, s, 1.e-7, undo)
            if not BRepCheck_Analyzer(f).IsValid():
                raise ValueError(f'cannot restore chart {i}')
            continue
        count += int(edit is not None)
        units += int(scale)
        worst = max(worst, cost)
    return count, units, worst
