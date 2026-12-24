"""Experimental reducer for the compact ASCII STEP emitted by compact_points.rs.

Only rewrite polynomial curves with private, adjacent point records.
Leave topology, surfaces, unsupported curves and all entity references
outside those records unchanged. Validate by STEP readback separately.
"""
from collections import Counter
import re
import numpy as np
from seam_reduction import reduce_curve, support_bounds, SurfaceBounds, compare


def floats(field):
    return np.fromstring(field.replace(b'\n', b''), sep=',')


def knots(m, t):
    counts = np.fromstring(m, sep=',', dtype=np.int64)
    values = floats(t)
    if len(counts) != len(values) or np.any(counts < 1) or np.any(counts > 17):
        raise ValueError('bad knot counts')
    return np.repeat(values, counts)


def number(x):
    # Shortest roundtrip, with a STEP real literal even for powers of ten.
    a, sep, b = repr(float(x)).partition('e')
    if a.endswith('.0'):
        a = a[:-1]
    if '.' not in a:
        a += '.'
    return (a + ('E'+b if sep else '')).encode()


def serialize(i, u, k, points):
    vals, mult = np.unique(u, return_counts=True)
    ids = list(range(i+1, i+1+len(points)))
    refs = b','.join(b'#%d' % j for j in ids)
    header = (b"#%d=B_SPLINE_CURVE_WITH_KNOTS('',%d,(%s),.UNSPECIFIED.,.F.,.F.,(%s),(%s),.UNSPECIFIED.);"
              % (i, k, refs, b','.join(b'%d' % j for j in mult), b','.join(map(number, vals))))
    records = [b"#%d=CARTESIAN_POINT('',(%s));" % (j, b','.join(map(number, x)))
               for j, x in zip(ids, points)]
    return b'\n'.join([header, *records])


CURVE = re.compile(rb"#(\d+)=B_SPLINE_CURVE_WITH_KNOTS\('',(\d+),\(([^)]+)\),"
                   rb"\.UNSPECIFIED\.,\.F\.,\.F\.,\(([^)]+)\),\(([^)]+)\),\.[A-Z_]+\.\);")
SURFACE = re.compile(rb"#(\d+)=B_SPLINE_SURFACE_WITH_KNOTS\('',(\d+),(\d+),"
                     rb"(\(\(.*?\)\)),\.UNSPECIFIED\.,\.F\.,\.F\.,\.F\.,"
                     rb"\(([^)]+)\),\(([^)]+)\),\(([^)]+)\),\(([^)]+)\),\.[A-Z_]+\.\);")
POINT = re.compile(rb"#(\d+)=CARTESIAN_POINT\('',\(([^)]+)\)\);")


def ids(field):
    return np.fromstring(field.translate(None, b'#()'), sep=',', dtype=np.int64)


def records(data):
    # Split only at semicolons in this writer's DATA section. The header
    # and footer are opaque. Never renumber surviving entities.
    start = data.index(b'\nDATA;') + 6
    end = data.rindex(b'ENDSEC;')
    positions = np.flatnonzero(np.frombuffer(data, dtype='u1', count=end-start, offset=start) == 59)
    cuts = np.r_[start, positions + start + 1]
    return cuts


def inventory(data, cuts):
    # Numeric index lets extraction skip millions of point records.
    points = np.full((len(cuts), 3), np.nan)
    index = {}
    parents, representations, surfaces = {}, {}, {}
    refs = np.zeros(len(cuts), dtype=np.int32)
    for j in range(1, len(cuts)):
        a, b = cuts[j-1], cuts[j]
        record = data[a:b].strip()
        if b'=CARTESIAN_POINT(' in record:
            m = POINT.fullmatch(record.replace(b'\n', b''))
            if m is None:
                raise ValueError('unexpected point')
            i = int(m[1])
            if i != j:
                raise ValueError('requires dense OCCT entity numbers')
            row = m[2].split(b',')
            points[i, :len(row)] = row
            continue
        i, body = record.split(b'=', 1)
        if int(i[1:]) != j:
            raise ValueError('unexpected numbering')
        body = body.replace(b'\n', b'').replace(b' ', b'')
        r = np.fromiter((int(x) for x in re.findall(rb'#(\d+)', body)), dtype=np.int64)
        np.add.at(refs, r, 1)
        if body.startswith(b'PCURVE('):
            parents[r[1]] = r[0]
        elif body.startswith(b'DEFINITIONAL_REPRESENTATION('):
            representations[r[0]] = j
        elif body.startswith(b'B_SPLINE_CURVE_WITH_KNOTS('):
            index[j] = i+b'='+body
        elif body.startswith(b'B_SPLINE_SURFACE_WITH_KNOTS('):
            surfaces[j] = i+b'='+body
        elif body.startswith(b'PLANE('):
            surfaces[j] = None
    mapping = {i:parents[rep] for i,rep in representations.items() if rep in parents and refs[rep] == 1 and refs[i] == 1}
    return points, refs, index, mapping, surfaces


def bounds(record, points):
    if record is None:
        return SurfaceBounds(np.full(2, -np.inf), np.full(2, np.inf), np.ones(2))
    m = SURFACE.fullmatch(record)
    if not m:
        return None
    degrees = int(m[2]), int(m[3])
    t = knots(m[5], m[7]), knots(m[6], m[8])
    n, l = (len(x)-p-1 for x,p in zip(t, degrees))
    net = points[ids(m[4])].reshape(n,l,3)
    return support_bounds(net, degrees, t)


def simplify(data, report, *, space=0.00003, parameter=0.00002, exclude=()):
    if not 0 < space or not 0 < parameter or not space + parameter <= .001:
        raise ValueError('invalid combined displacement budget')
    cuts = records(data)
    points, refs, curves, support, surfaces = inventory(data, cuts)
    bounds_cache = {}
    print('inventory', len(curves), len(support), len(surfaces), flush=True)
    last = 0
    output = bytearray()
    skipped = Counter()
    for i, record in curves.items():
        if i in exclude:
            continue
        m = CURVE.fullmatch(record)
        if not m:
            skipped['representation'] += 1
            continue
        ix = ids(m[3])
        count = len(ix)
        if count < 9 or not np.array_equal(ix, np.arange(i+1, i+count+1)) or np.any(refs[ix]!=1):
            skipped['small or shared'] += count
            continue
        surface = None
        dim = 3
        if np.isnan(points[ix[0], 2]):
            dim = 2
            sid = support.get(i)
            if sid not in surfaces:
                skipped['unsupported surface'] += count
                continue
            if sid not in bounds_cache:
                try:
                    bounds_cache[sid] = bounds(surfaces[sid], points)
                except ValueError:
                    bounds_cache[sid] = None
            surface = bounds_cache[sid]
            if surface is None:
                skipped['unbounded support'] += count
                continue
        src = points[ix, :dim]
        p, t = int(m[2]), knots(m[4], m[5])
        limit = space if dim == 3 else parameter
        fit = reduce_curve(t, p, src, limit, surface)
        if fit is None:
            skipped['no reduction '+str(dim)] += count
            continue
        u, k, q, gap = fit
        encoded = serialize(i, u, k, q)
        a,b = cuts[i-1], cuts[i+count]
        if len(encoded)+1 >= b-a:
            skipped['cost'] += count
            continue
        # Check what we will write, including endpoint and decimal transport.
        cm = CURVE.match(encoded)
        rt = knots(cm[4], cm[5])
        rq = np.array([floats(h[2]) for h in POINT.finditer(encoded)])
        if not np.array_equal(rt,u) or not np.array_equal(rq,q) or not np.array_equal(rq[[0,-1]],src[[0,-1]]):
            raise ValueError('serialization mismatch')
        _, err = compare(t,p,src,rt,k,rq)
        audited = np.linalg.norm(err,axis=1) if dim == 3 else err @ surface.speed
        if not audited.max() <= limit:
            raise ValueError('physical budget exceeded')
        output.extend(memoryview(data)[last:a])
        output.extend(b'\n')
        output.extend(encoded)
        last = b
        print(i, dim, p, k, count, len(q), b-a, len(encoded)+1, gap, file=report)
    print('skipped', skipped, flush=True)
    output.extend(memoryview(data)[last:])
    return output
