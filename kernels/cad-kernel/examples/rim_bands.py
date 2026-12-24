"""Complement of a rectangular inlay in a clamped polynomial surface."""
import ctypes as ct
import numpy as np
from scipy.interpolate import BSpline
import exchange_spline as ex
from tensor_reduction import audit, propose


def segment(t,k,p,lo,hi):
    """Restrict an open spline, retaining its original parameters."""
    if not t[k]<=lo<hi<=t[-k-1]:
        raise ValueError("invalid spline interval")
    c=BSpline(t,p,k)
    for a in (lo,hi):
        h=k+1-int(np.sum(t==a))
        if h:
            c=c.insert_knot(a,h)
    i,j=np.searchsorted(c.t,[lo,hi])
    return c.t[i:j+k+1],c.c[i:j]


def restrict(z,rect):
    (a,b),(c,d)=rect
    u,p=segment(z['u'],z['k'],z['p'],a,b)
    v,q=segment(z['v'],z['l'],p.transpose(1,0,2),c,d)
    return dict(u=u,v=v,k=z['k'],l=z['l'],p=q.transpose(1,0,2))


def layout(z,rect,axis,order):
    """Return four charts and their outgoing, return and preceding spokes.

    Supply the cyclic order of the four transversal crossings in oriented
    outer-loop order. The caller checks that no other crossing exists.
    """
    if axis not in (0,1) or sorted(order)!=[0,1,2,3] or np.shape(rect)!=(2,2):
        raise ValueError("expected four distinct corners")
    grids=[]
    ends=[]
    for name,d,pair in zip('uv',(z['k'],z['l']),rect,strict=True):
        t=z[name]
        g,n=np.unique(t,return_counts=True)
        if (not 1<=d<=12 or not np.isfinite(t).all() or np.any(np.diff(t)<0)
                or n[0]!=d+1 or n[-1]!=d+1 or np.any(n[1:-1]>d)
                or not np.isin(pair,g).all()):
            raise ValueError('expected continuous clamped chart with knot-aligned cuts')
        grids.append(g)
        ends.extend(np.searchsorted(g,pair))
    if z['p'].shape!=(len(z['u'])-z['k']-1,len(z['v'])-z['l']-1,3):
        raise ValueError("inconsistent pole grid")
    x,y=grids
    dims=np.array([len(x)-1,len(y)-1,*ends],dtype=np.uintp)
    cuts=np.array(order,dtype=np.uintp)
    out=np.empty((4,7),dtype=np.uintp)
    fn=ex.KERNEL.trim_rim
    fn.argtypes=[ct.c_void_p,ct.c_size_t,ct.c_void_p,ct.c_void_p]
    fn.restype=ct.c_bool
    if not fn(dims.ctypes.data,axis,cuts.ctypes.data,out.ctypes.data):
        raise ValueError('interleaved crossings or empty chart')
    return [(np.array([x[row[:2]],y[row[2:4]]]),*map(int,row[4:])) for row in out]


def fit(z,limit=.00012):
    """Try multiplicity reduction and check all cells including boundaries."""
    if not 0<limit<=.001:
        raise ValueError('invalid displacement limit')
    u,v,k,l,p=(z[t] for t in ('u','v','k','l','p'))
    x,y=ex.split(u),ex.split(v)
    full=np.ones((len(x)-1,len(y)-1),bool)
    tol=limit*.28
    s,r=propose(p,u,k,v,l,x,y,full,full,tol,tol)
    t,q=propose(r.transpose(1,0,2),v,l,s,k,y,x,full.T,full.T,tol,tol)
    c=dict(u=s,v=t,k=k,l=l,p=np.round(q.transpose(1,0,2),6))
    err=audit(z,c,None,limit,limit)[0]
    return (c,err) if err<=limit and c['p'].size<.95*p.size else (z,0.)


def subdivide_line(lo,hi,bound,budget=.001,depth=10):
    """Bound a line by a union of boxes. Every child must fit the budget."""
    if not lo<hi or not 0<budget<=.001 or not 0<=depth<=12:
        raise ValueError('invalid line enclosure arguments')
    stack=[(lo,hi,depth)]
    worst=0.
    while stack:
        a,b,n=stack.pop()
        err=bound(a,b)
        if not np.isfinite(err) or err<0:
            return np.inf
        if err<=budget:
            worst=max(worst,err)
            continue
        m=a+(b-a)*.5
        if n==0 or not a<m<b:
            return np.inf
        stack.extend([(a,m,n-1),(m,b,n-1)])
    return worst


def collapsed_diagonal(face,edge):
    """Cover an OCCT degenerate linear pcurve by smaller Bernstein hulls."""
    from OCP.BRep import BRep_Tool
    from OCP.TopoDS import TopoDS
    from seam_reduction import collapsed_line_bound
    a,b=BRep_Tool.Range_s(edge,TopoDS.Face_s(face))
    def bound(lo,hi):
        return collapsed_line_bound(face,edge,interval=(lo,hi))
    return subdivide_line(a,b,bound)
