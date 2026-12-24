"""Local projections through time folds of spline contact, see ContactFolds.lean."""
import ctypes

import numpy as np
from scipy.interpolate import BSpline, make_interp_spline
from scipy.spatial import cKDTree

from contact_chart import chart_nodes
from rotating_chart import contact, RotatingMap
from trim_sampling import KERNEL

_steps = getattr(KERNEL,'trim_fold_steps',None)
_correct = getattr(KERNEL,'trim_fold_correct',None)
if _steps is not None:
    _steps.argtypes = [ctypes.c_size_t,ctypes.c_void_p,ctypes.c_void_p]
    _steps.restype = None
if _correct is not None:
    _correct.argtypes = [ctypes.c_void_p,ctypes.c_void_p]
    _correct.restype = ctypes.c_bool


def steps(g,gradient,shear):
    if _steps is None:
        pivot = gradient[:,2]+shear*gradient[:,1]
        return np.divide(g,pivot,out=np.full_like(pivot,np.nan),where=pivot!=0),pivot
    rows = np.require(np.c_[g,gradient[:,1:],shear],dtype=np.float64,requirements=['C','A'])
    out = np.empty((len(g),2))
    if rows.shape!=(len(g),4):
        raise ValueError('expected scalar contact jets')
    _steps(len(g),rows.ctypes.data,out.ctypes.data)
    return out.T


def direction(params,gradient):
    """Cover steep and reversed time graphs with smooth local shears."""
    u = params[:,0]
    span = np.ptp(u)
    if span<=0 or not np.min(gradient[:,2])<0<np.max(gradient[:,2]):
        return None
    sign = np.sign(np.median(gradient[:,2]))
    if not sign:
        return None
    phi = np.arctan2(sign*gradient[:,1],sign*gradient[:,2])
    windows = []
    for side in (1,-1):
        ids = np.flatnonzero(side*phi>np.pi/6)
        # Keep a run crossing the wire origin together.
        runs = np.split(ids,np.flatnonzero(np.diff(ids)>1)+1)
        if len(runs)>1 and ids[0]==0 and ids[-1]==len(u)-1:
            runs = [np.r_[runs[-1],runs[0]],*runs[1:-1]]
        for run in runs:
            if not len(run):
                continue
            lo,hi = min(u[run]),max(u[run])
            theta = max(side*phi[run])
            if theta>=np.pi-1.e-6:
                return None
            # g_t + a*g_v must retain the chosen sign. The window
            # width and safety factor are predictors, checked below.
            height = side*max(2.,-2.7/np.tan(theta))
            windows.append(((hi+lo)*.5,(hi-lo)*.5+.016*span,height))
    if not windows:
        return None

    def slope(q):
        return sum(h*np.exp(-((q-c)/w)**4) for c,w,h in windows)

    if not np.all(sign*(gradient[:,2]+slope(u)*gradient[:,1])>0):
        return None
    return sign,slope


def envelope(x,u,s,pad):
    """Enclose a projected circuit with two C2 splines sharing the source breaks."""
    lower = np.full(len(x),np.inf)
    upper = -lower
    for i in range(len(u)-1):
        a,b = (i,i+1) if u[i]<=u[i+1] else (i+1,i)
        left = max(0,np.searchsorted(x,u[a],side='right')-1)
        right = min(len(x),np.searchsorted(x,u[b])+1)
        part = slice(left,right)
        if u[b]==u[a]:
            low,high = sorted((s[a],s[b]))
        else:
            low = high = np.interp(x[part],u[[a,b]],s[[a,b]])
        lower[part] = np.minimum(lower[part],low)
        upper[part] = np.maximum(upper[part],high)
    if not np.all(np.isfinite(lower)):
        return None
    # Each active control value bounds the full support of its basis
    # function. Nonnegative weights summing to one preserve those bounds.
    knots = np.r_[np.repeat(x[0],3),x,np.repeat(x[-1],3)]
    idx = np.searchsorted(x,knots)
    return BSpline(knots,[[min(lower[i:j+1])-pad,max(upper[i:j+1])+pad]
                          for i,j in zip(idx,idx[4:])],3)


def solve_section(evaluate,u,s,a,origin,orientation,seed,extent):
    """Solve only along (0,a,1). Discard roots with the wrong oriented pivot."""
    result = np.full(len(u),np.nan)
    for start in (seed,*np.linspace(*extent,6)):
        ids = np.flatnonzero(np.isnan(result))
        if not len(ids):
            break
        t = start[ids] if np.ndim(start) else np.full(len(ids),start)
        for _ in range(24):
            q = np.c_[u[ids],s[ids]+a[ids]*(t-origin),t]
            _,g,j = evaluate(q)
            delta,pivot = steps(g,j,a[ids])
            done = abs(delta)<2.e-11
            ok = done&(orientation*pivot>0)&(t>=extent[0]-.05)&(t<=extent[1]+.05)
            result[ids[ok]] = t[ok]
            retry = (~done)&np.isfinite(delta)
            if not np.any(retry):
                break
            ids = ids[retry]
            t = t[retry]-np.clip(delta[retry],-.04,.04)
    if not np.all(np.isfinite(result)):
        return None
    return np.c_[u,s+a*(result-origin),result]


def folded_chart(data,params,fields):
    if data[1]!=2 or len(data[3])!=6 or np.min(np.ptp(params,axis=0))<=0:
        return None
    evaluate = contact(data,params,fields)
    u,v,t = params.T
    choice = direction(params,evaluate(params)[2])
    if choice is None:
        return None
    orientation,slope = choice
    origin = (min(t)+max(t))*.5
    s = v-slope(u)*(t-origin)
    x = np.unique(np.r_[min(u),data[2],max(u)])
    x = x[(x>=min(u))&(x<=max(u))]
    if min(np.diff(x))<1.e-10:
        return None
    band = envelope(x,u,s,.005*np.ptp(v))
    if band is None:
        return None

    def transform(q):
        u,v,t = q.T
        lo,hi = band(u).T
        return np.c_[u,(v-slope(u)*(t-origin)-lo)/(hi-lo)]

    def cap(q):
        q = q.copy()
        for _ in range(12):
            _,g,j = evaluate(q)
            n = j[:,:2]
            norm = np.sum(n*n,axis=1)
            if not np.all(norm>0):
                return None
            step = (g/norm)[:,None]*n
            q[:,:2] -= step
            if np.max(abs(step))<1.e-12:
                return q
        return None

    tree = cKDTree(np.c_[25*u,s])
    def solve(uu,vv):
        lo,hi = band(uu).T
        ss = lo+(hi-lo)*vv
        seed = t[tree.query(np.c_[25*uu,ss])[1]]
        stations = solve_section(evaluate,uu,ss,slope(uu),origin,orientation,seed,(min(t),max(t)))
        if stations is None:
            return None
        time = stations[:,2]
        p = evaluate(stations)[0]
        world = np.einsum('ij,ijk->ik',p,fields[1](time))+fields[0](time)
        return world if np.all(np.isfinite(world)) else None

    def tensor(a,b,k):
        us,ku = chart_nodes(a,k)
        vs,kv = chart_nodes(b,k)
        blocks = []
        for block in np.array_split(us,(len(us)+399)//400):
            world = solve(np.repeat(block,len(vs)),np.tile(vs,len(block)))
            if world is None:
                return None
            blocks.append(world.reshape(len(block),len(vs),3))
        cu = make_interp_spline(us,np.concatenate(blocks),k=k,t=ku)
        cv = make_interp_spline(vs,cu.c.transpose(1,0,2),k=k,t=kv)
        return k,k,ku,kv,cv.c.transpose(1,0,2),[]

    uv = transform(params)
    mid = .5*(x[1:]+x[:-1])
    full = np.sort(np.r_[x,mid[abs(slope(mid))>.5]])
    t0 = params[:,2]
    target = np.einsum('ij,ijk->ik',evaluate(params)[0],fields[1](t0))+fields[0](t0)
    net = adaptive_fold(tensor,solve,x,uv,target)
    if net is None:
        net = tensor(full,.5-.5*np.cos(np.linspace(0,np.pi,23)),10)
    if net is None:
        return None
    return net,uv,RotatingMap(transform,cap)


def adaptive_fold(tensor,solve,x,uv,target):
    """Refine each axis against solved contacts on the knots of the other axis.

    Check cell centers and material trim stations independently. A
    failure at either can implicate both axes. Preserve all rail knots.
    """
    from scipy.interpolate import NdBSpline
    from moving_projection import distance,subdivide

    def probes(axis):
        return (axis[:-1,None]+np.outer(np.diff(axis),[.2,.5,.8])).ravel()
    def pairs(p,q):
        return np.c_[np.repeat(p,len(q)),np.tile(q,len(p))]

    a,b = x,.5-.5*np.cos(np.linspace(0,np.pi,9))
    for _ in range(5):
        net = tensor(a,b,7)
        if net is None:
            return None
        spline = NdBSpline(net[2:4],net[4],net[:2])
        first = pairs(probes(a),b)
        second = pairs(a,probes(b))
        both = pairs(probes(a)[1::3],probes(b)[1::3])
        xy = np.vstack([first,second,both])
        exact = solve(*xy.T)
        if exact is None:
            return None
        e,raw = distance(spline,np.vstack([uv,xy]),np.vstack([target,exact]))
        bad = ~(np.isfinite(e)&(e<=4.e-5)&(raw<=.00015))
        bad[:len(uv)] |= e[:len(uv)]>2.e-7
        if not bad.any():
            return net
        i,j = len(uv),len(uv)+len(first)
        h = j+len(second)
        shared = np.vstack([uv[bad[:i]],both[bad[h:]]])
        a = subdivide(a,np.r_[shared[:,0],first[bad[i:j],0]])
        b = subdivide(b,np.r_[shared[:,1],second[bad[j:h],1]])
        if len(a)*len(b)>len(x)*28:
            break
    return None
