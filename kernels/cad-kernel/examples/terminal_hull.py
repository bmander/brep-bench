"""Exact Bernstein hull for a short degenerate trim in one polynomial cell."""
from bisect import bisect_right
from fractions import Fraction
from math import inf, isfinite, nextafter, sqrt


def restricted_rows(knots, degree, lo, hi):
    """Blossom the selected span on [lo,hi], including terminal extensions."""
    t = list(map(Fraction, knots))
    p = degree
    if (not 1 <= p <= 12 or len(t) < 2*p+2 or t[0] != t[p] or t[-1] != t[-p-1]
            or not t[0] < t[-1] or any(a > b for a,b in zip(t,t[1:])) or hi < lo):
        raise ValueError('invalid clamped span')
    k = min(max(bisect_right(t, lo)-1, p), len(t)-p-2)
    if hi > t[k+1] and t[k+1] != t[-1]:
        raise ValueError('interval crosses an interior knot')
    start = k-p
    # Each row is the value of the polar form with i copies of hi.
    left, right = Fraction(lo), Fraction(hi)
    rows = []
    for i in range(p+1):
        row = [Fraction(0)]*p + [Fraction(1)]
        for level in range(p, 0, -1):
            x = right if level <= i else left
            for j in range(level, p+1):
                a = t[start+j]
                b = t[start+j+p-level+1]
                w = row[j]*(x-a)/(b-a)
                row[j-1] += row[j]-w
                row[j] = w
        rows.append(row)
    return start, rows


def radius(u, v, point, center):
    """Upper bound using exact binary input values through the squared norm."""
    i, a = u
    j, b = v
    peak = Fraction(0)
    for d, c in enumerate(center):
        grid = [[Fraction(point(i+h,j+k)[d])-Fraction(c) for k in range(len(b))]
                for h in range(len(a))]
        if d == 0:
            radii = [[Fraction(0)]*len(b) for _ in a]
        for r, weights in enumerate(a):
            line = [sum(w*q for w,q in zip(weights,column)) for column in zip(*grid)]
            for s, coeff in enumerate(b):
                radii[r][s] += sum(w*q for w,q in zip(coeff,line))**2
                peak = max(peak, radii[r][s])
    result = sqrt(float(peak))
    if Fraction(result)**2 < peak:
        result = nextafter(result, inf)
    return result if Fraction(result)**2 >= peak else inf


def terminal_line_bound(face, edge):
    """A last resort when a floating restriction declines extrapolation."""
    from OCP.BRep import BRep_Tool as tool
    from OCP.Geom import Geom_BSplineSurface
    from OCP.Geom2d import Geom2d_Line
    from OCP.TopAbs import TopAbs_VERTEX
    from OCP.TopoDS import TopoDS
    from sweep_solid import explore

    f = TopoDS.Face_s(face)
    verts = [TopoDS.Vertex_s(v) for v in explore(edge,TopAbs_VERTEX)]
    s = tool.Surface_s(f)
    c = tool.CurveOnSurface_s(edge,f,0.,0.)
    if (not tool.Degenerated_s(edge) or len(verts)!=2 or not verts[0].IsSame(verts[1])
            or not isinstance(c,Geom2d_Line) or not isinstance(s,Geom_BSplineSurface)
            or s.IsUPeriodic() or s.IsVPeriodic() or s.IsURational() or s.IsVRational()):
        return inf
    low,high = tool.Range_s(edge,f)
    if not (isfinite(low) and isfinite(high) and low <= high):
        return inf
    origin, direction = c.Location().Coord(), c.Direction().Coord()
    maps = []
    try:
        for d,(seq,k) in enumerate(((s.UKnotSequence(),s.UDegree()),(s.VKnotSequence(),s.VDegree()))):
            ends = [Fraction(origin[d])+Fraction(t)*Fraction(direction[d]) for t in (low,high)]
            knots = [seq(i+1) for i in range(seq.Length())]
            maps.append(restricted_rows(knots,k,min(ends),max(ends)))
        return radius(*maps,lambda i,j:s.Pole(i+1,j+1).Coord(),tool.Pnt_s(verts[0]).Coord())
    except (ValueError,ArithmeticError):
        return inf
