"""Decompose a spline contact circuit along regular g = g_t = 0 curves.

These are material-domain regions. No claim of visibility, exclusion of
closed interior folds, or STEP representability follows from a circuit.
"""
from typing import NamedTuple

import numpy as np
from scipy.interpolate import BSpline
from scipy.optimize import root

from contact_folds import _correct
from rotating_chart import contact


class Branch(NamedTuple):
    start: int
    end: int
    path: np.ndarray
    events: list


def correction(jet,section,values):
    """Intersect two differential planes in a fixed predictor section."""
    if _correct is None:
        matrix = np.vstack([jet,section])
        if abs(np.linalg.det(matrix))<=1.e-12*np.prod(np.linalg.norm(matrix,axis=1)):
            return None
        return np.linalg.solve(matrix,np.r_[values,0.])
    data = np.require(np.r_[jet.ravel(),section,values],dtype=np.float64,requirements=['C','A'])
    if data.shape!=(11,):
        raise ValueError('invalid fold correction')
    out = np.empty(3)
    if _correct(data.ctypes.data,out.ctypes.data):
        return out
    return None


def fold_jet(data,params,fields):
    # g is linear in the twist. Differentiating its coefficients gives
    # an evaluator for g_t with the same rational surface derivatives.
    normal = contact(data,params,fields)
    rate = contact(data,params,[*fields[:2],*(f.derivative() for f in fields[2:])])

    def evaluate(q):
        _,a,p = normal(q)
        _,b,r = rate(q)
        return np.c_[a,b],np.stack([p,r],axis=1)

    evaluate.breaks = np.unique(data[2])
    return evaluate


def boundary_root(evaluate,a,b,other=None,locked=None,partner=None):
    """Solve on the original cap, smooth boundary or second contact."""
    values,_ = evaluate(np.array([a,b]))
    f,h = values[:,1]
    if not f*h<0:
        raise ValueError('unbracketed time turn')
    weight = f/(f-h)
    guess = a+weight*(b-a)
    scale = np.max(np.linalg.norm(evaluate(np.array([a,b]))[1],axis=2),axis=0)
    if not np.all(scale>0):
        raise ValueError('singular fold bracket')
    if locked is not None:
        def residual(x):
            return np.r_[evaluate(x[None])[0][0]/scale,x[locked]-a[locked]]
    else:
        left,right,condition = other
        guess = np.r_[guess,left+weight*(right-left)]

        def residual(x):
            return np.r_[evaluate(x[None,:3])[0][0]/scale,condition(x[:3],x[3:])]

    chord = b-a
    seeds = [guess]
    if locked is None:
        seeds.extend(np.r_[a+x*chord,left+x*(right-left)] for x in (.5,.75,.25,1.,0.))
    for seed in seeds:
        result = root(residual,seed,tol=1.e-11)
        q = result.x[:3]
        t = (q-a)@chord/(chord@chord)
        if (np.max(abs(result.fun))<1.e-9 and -.01<=t<=1.01 and
                np.linalg.norm(q-(a+t*chord))<=.3*np.linalg.norm(chord)):
            if partner is not None:
                partner.append(result.x[3:].copy())
            return q
    raise ValueError('time turn left bracket')


def crossing(data,params,fields,other,stations):
    """Require coincidence on the second support at its independent time."""
    kind,*args = other
    source = contact(data,params,fields)

    def world(p,t):
        return p@fields[1](t)+fields[0](t)

    if kind=='spline':
        neighbor = contact(args,stations,fields)

        def other_point(q):
            p,g,j = neighbor(q[None])
            return world(p[0],q[2]),[g[0]/np.linalg.norm(j[0])]
    elif kind=='extrusion':
        axis,degree,knots,points,weights = args
        axis = np.asarray(axis)
        weights = np.array(weights) if len(weights) else np.ones(len(points))
        spine = BSpline(knots,np.c_[points*weights[:,None],weights],degree)

        def other_point(q):
            h = spine(q[0])
            p = h[:3]/h[3]
            d = spine(q[0],1)
            n = np.cross(d[:3]-p*d[3],axis)
            p += q[1]*axis
            v = fields[2](q[2])+np.cross(fields[3](q[2]),p)
            return world(p,q[2]),[n@v/np.linalg.norm(n)]
    elif kind in ('plane','cylinder'):
        from primitive_contact import primitive
        evaluate = primitive(other,fields)

        def other_point(q):
            p,g = evaluate(q)
            return world(p,q[2]),[g]
    elif kind=='line':
        (lo,hi),points = args
        start,end = np.asarray(points)
        stations = stations[:,[0,2]]

        def other_point(q):
            p = start+(end-start)*((q[0]-lo)/(hi-lo))
            return world(p,q[1]),[]
    else:
        raise ValueError('unsupported fold boundary')

    def condition(q,r):
        p = world(source(q[None])[0][0],q[2])
        y,g = other_point(r)
        return np.r_[p-y,g]

    return *stations,condition


def anchors(data,params,fields,uses,traces,sources,partners=None):
    """Locate simple time turns along a single ordered input circuit."""
    evaluate = fold_jet(data,params,fields)
    f = evaluate(params)[0][:,1]
    found = {}
    base = 0
    for row in uses:
        samples = traces[int(row['arc'])]
        if row['reversed']=='true':
            samples = samples[::-1]
        end = base+len(samples)
        for k in np.flatnonzero(f[base:end-1]*f[base+1:end]<0):
            a,b = params[base+k:base+k+2]
            info = samples[k]
            if info['kind']=='Cap':
                q = boundary_root(evaluate,a,b,locked=2)
                if partners is not None:
                    partners[base+k] = q
            elif info['kind']=='Smooth':
                fixed = np.flatnonzero(abs(a[:2]-b[:2])<1.e-10)
                if len(fixed)!=1:
                    raise ValueError('ambiguous smooth boundary')
                q = boundary_root(evaluate,a,b,locked=fixed[0])
                if partners is not None:
                    side = str(2-int(row['side']))
                    label,index = info['source'+side][:-1].split('(')
                    other = sources[label.lower(),int(index)]
                    if other[0]=='sphere':
                        pos = contact(data,params,fields)(q[None])[0][0]
                        _,(o,z,x),radius = other
                        n = (pos-o)@np.stack([x,np.cross(z,x),z]).T
                        if abs(np.linalg.norm(n)-radius)>1.e-6 or np.linalg.norm(n[:2])<1.e-12:
                            raise ValueError('ambiguous spherical partner')
                        angle = np.arctan2(n[1],n[0])
                        angle += 2*np.pi*round((float(info['u'+side])-angle)/(2*np.pi))
                        partners[base+k] = np.array([angle,np.arctan2(n[2],np.linalg.norm(n[:2])),q[2]])
            elif info['kind']=='Crossing':
                side = str(2-int(row['side']))
                label,index = info['source'+side][:-1].split('(')
                raw = np.array([[float(s[c+side]) for c in 'uvt'] for s in samples[k:k+2]])
                adjacent = sources[label.lower(),int(index)]
                other = crossing(data,params,fields,adjacent,raw)
                partner = []
                q = boundary_root(evaluate,a,b,other=other,partner=partner)
                if partners is not None:
                    x = partner[0]
                    partners[base+k] = x if len(x)==3 else np.array([x[0],0.,x[1]])
            else:
                raise ValueError('unsupported fold boundary')
            found[base+k] = q
        base = end
    if base!=len(params) or len(found)!=np.count_nonzero(f[1:]*f[:-1]<0) or np.any(f==0):
        raise ValueError('turn at trim junction')
    return found


def follow(evaluate,points,start,sense,step):
    """Predict in the tangent and retract in its orthogonal plane."""
    path = [points[start]]
    knots = getattr(evaluate,"breaks",None)
    for _ in range(4000):
        q = path[-1]
        _,jet = evaluate(q[None])
        r = np.cross(*jet[0])
        mass = np.linalg.norm(r)
        if not mass>1.e-12*np.prod(np.linalg.norm(jet[0],axis=1)):
            return None
        r /= mass
        r *= sense
        for end,p in points.items():
            if end==start:
                continue
            d = p-q
            if np.linalg.norm(d)<=1.1*step and d@r>.95*np.linalg.norm(d):
                return end,np.array([*path,p])
        length = step
        for _ in range(14):
            z = q+length*r
            if knots is not None and abs(np.searchsorted(knots,z[0])-np.searchsorted(knots,q[0]))>1:
                length *= .5
                continue
            for _ in range(8):
                value,jet = evaluate(z[None])
                delta = correction(jet[0],r,value[0])
                if delta is None or np.linalg.norm(delta)>length:
                    break
                z -= delta
                if np.linalg.norm(delta)<1.e-12:
                    break
            if (delta is not None and np.linalg.norm(delta)<1.e-12 and
                    np.linalg.norm(z-q)<=1.02*length):
                tangent = sense*np.cross(*evaluate(z[None])[1][0])
                near = knots is None or abs(np.searchsorted(knots,z[0])-np.searchsorted(knots,q[0]))<=1
                if near and tangent@r>.95*np.linalg.norm(tangent):
                    break
            length *= .5
        else:
            return None
        if not np.all((z>=-1.e-8)&(z<=1+1.e-8)):
            return None
        path.append(z)
    return None


def events(evaluate,path):
    """Refine changes of contact pivot and simple curvature reversals."""
    _,jets = evaluate(path)
    found = []
    for a,b,name in [(0,0,'u'),(0,1,'v'),(1,2,'tt')]:
        d = jets[:,a,b]
        for i in np.flatnonzero(d[:-1]*d[1:]<0):
            p,q = path[i:i+2]
            scale = np.r_[np.linalg.norm(jets[i],axis=1),max(abs(d[i]),abs(d[i+1]))]

            def residual(x):
                f,j = evaluate(x[None])
                return np.r_[f[0],j[0,a,b]]/scale

            start = p+(q-p)*(d[i]/(d[i]-d[i+1]))
            span = np.linalg.norm(q-p)
            sol = root(lambda dx:residual(start+dx*span),np.zeros(3),tol=1.e-10,options={'eps':1.e-9})
            position = start+sol.x*span
            if (not np.max(abs(sol.fun))<1.e-7 or
                    np.linalg.norm(position-start)>span):
                raise ValueError('unresolved fold event')
            found.append((int(i),name,position))
    return sorted(found,key=lambda e:e[0])


def decompose(evaluate,params,points,step=.002):
    """Split cyclic boundary intervals by matched turns, preserving incidence.

    Parameter coordinates are normalized to a unit box. Each original
    interval starts just after a turn and ends at the next turn. Every
    fold is traversed in opposite directions by two adjacent regions.
    """
    if not points or len(points)%2 or not 0<step<=.01:
        raise ValueError('invalid time turn set')
    partner,branches = {},[]
    for start in sorted(points):
        if start in partner:
            continue
        matches = [result for sign in (-1,1)
                   if (result:=follow(evaluate,points,start,sign,step)) is not None]
        if len(matches)!=1:
            raise ValueError('ambiguous fold continuation')
        end,path = matches[0]
        if end in partner:
            raise ValueError('reused time turn')
        partner[start],partner[end] = end,start
        branches.append(Branch(start,end,path,events(evaluate,path)))

    turns = sorted(points)
    nxt = dict(zip(turns,turns[1:]+turns[:1]))
    sign = np.sign(evaluate(params)[0][:,1])
    remaining = set(turns)
    regions = []
    while remaining:
        first = min(remaining)
        k,uses = first,[]
        orientation = sign[first+1]
        while k in remaining:
            remaining.remove(k)
            end = nxt[k]
            interval = sign[k+1:end+1] if k<end else np.r_[sign[k+1:],sign[:end+1]]
            if not orientation or not np.all(interval==orientation):
                raise ValueError('conflicting time orientation')
            uses.append((k,end,partner[end]))
            k = partner[end]
        if k!=first:
            raise ValueError('open region')
        regions.append((int(orientation),uses))
    if len(regions)!=1+len(branches):
        raise ValueError('crossing fold chords')
    return branches,regions


def transverse_chart(evaluate,branch,station,offset):
    """Invert (station, g_t) locally around a directed fold.

    Station is in path-index units. At integer stations the signed
    derivative zero is the original corrected point. The interpolated
    chord only selects the predictor section. Positive and negative
    offsets lie on the two adjacent time graphs. Reject a rank loss or
    a jump outside the local neighborhood.
    """
    path = branch.path
    if not 0<=station<=len(path)-1 or not np.isfinite(offset):
        raise ValueError('invalid fold coordinates')
    i = min(int(station),len(path)-2)
    f = station-i
    start = (1-f)*path[i]+f*path[i+1]
    _,jets = evaluate(path[i:i+2])
    tangent = np.cross(jets[:,0],jets[:,1])
    norm = np.linalg.norm(tangent,axis=1)
    if not np.all(norm>0):
        raise ValueError('singular fold')
    tangent /= norm[:,None]
    axis = (1-f)*tangent[0]+f*tangent[1]
    extent = np.linalg.norm(path[i+1]-path[i])
    q = start.copy()
    target = np.array([0.,offset])
    for _ in range(12):
        values,h = evaluate(q[None])
        delta = correction(h[0],axis,values[0]-target)
        if delta is None:
            break
        if np.linalg.norm(delta)>2.e-11:
            # A predictor can straddle a rapid pivot change. Accept only
            # descent in the two residuals with this jet's fixed scaling.
            scale = np.linalg.norm(h[0],axis=1)
            before = np.linalg.norm((values[0]-target)/scale)
            for power in range(12):
                z = q-delta*2.**-power
                if np.linalg.norm(z-start)>extent:
                    continue
                trial = evaluate(z[None])[0][0]
                if np.linalg.norm((trial-target)/scale)<before:
                    q = z
                    break
            else:
                break
        else:
            q -= delta
            values,h = evaluate(q[None])
            if (np.all(abs(values[0]-target)<=1.e-11*np.linalg.norm(h[0],axis=1))
                    and np.cross(*h[0])@axis>0 and (offset==0 or values[0,1]*offset>0)):
                return q
    raise ValueError('unresolved transverse fold section')


def circuits(params,branches,regions):
    """Materialize closed material loops with shared, oppositely used folds.

    A boundary triplet (a,b,c) follows the original trim from a to b,
    then the corrected fold from b to c. Each anchor is indexed by
    the incoming station of its original sign-changing interval.
    """
    paths = {}
    for branch in branches:
        a,b = branch.start,branch.end
        if (a,b) in paths or a==b:
            raise ValueError('duplicate fold')
        paths[a,b] = branch.path
        paths[b,a] = branch.path[::-1]
    visited = np.zeros(len(params),dtype=int)
    incidence = {}
    result = []
    for sign,uses in regions:
        chunks = []
        for a,b,c in uses:
            if (b,c) not in paths or (b,c) in incidence:
                raise ValueError('invalid fold use')
            incidence[b,c] = sign
            indices = np.arange(a+1,b+1 if b>a else b+len(params)+1)%len(params)
            visited[indices] += 1
            chunks.extend([params[indices],paths[b,c]])
        if not chunks or any(use[2]!=uses[(i+1)%len(uses)][0] for i,use in enumerate(uses)):
            raise ValueError('broken fold circuit')
        result.append((sign,np.vstack([chunks[-1][-1:],*chunks])))
    if (not np.all(visited==1) or paths.keys()!=incidence.keys() or
            any(incidence[a,b]*incidence[b,a]!=-1 for a,b in paths)):
        raise ValueError('incomplete fold incidence')
    return result
