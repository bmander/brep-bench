"""Project a regular contact region along a time-dependent material direction.

At fixed (x,y) the inverse is (x+A(t), y+B(t), t) on g=0. The two
components of the velocity of the displacement can change independently.
See MovingProjection.lean for the lift, pivot and incidence identities.
"""
import ctypes
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from scipy.interpolate import BSpline, NdBSpline, make_interp_spline
from scipy.optimize import linprog
from scipy.spatial import cKDTree

from contact_chart import chart_nodes
from trim_sampling import KERNEL

_steps = getattr(KERNEL,'trim_projected_steps',None)
if _steps is not None:
    _steps.argtypes = [ctypes.c_size_t,ctypes.c_void_p,ctypes.c_void_p]
    _steps.restype = None


def steps(g,j,d):
    if _steps is None:
        pivot = j[:,2]+(j[:,:2]*d).sum(axis=1)
        ok = np.isfinite(pivot)&(pivot!=0)
        return np.divide(g,pivot,out=np.full_like(pivot,np.nan),where=ok),pivot
    rows = np.require(np.c_[g,j,d],dtype=np.float64,requirements=['C','A'])
    if rows.shape!=(len(g),6):
        raise ValueError('expected scalar contact jets and two velocities')
    out = np.empty((len(g),2))
    _steps(len(g),rows.ctypes.data,out.ctypes.data)
    return out.T


def direction(q,gradient,sign,spans=12):
    """Maximize the minimum oriented normalized pivot on the boundary."""
    norms = np.linalg.norm(gradient,axis=1)
    if not np.all(norms>0):
        raise ValueError('singular boundary contact')
    n = sign*gradient/norms[:,None]
    knots = np.r_[[0]*3,np.linspace(0,1,spans+1),[1]*3]
    size = spans+3
    if min(n[:,1]+n[:,2])>.01:
        return BSpline(knots,np.tile([0.,1.],(size,1)),3)
    basis = BSpline(knots,np.eye(size),3)(np.clip(q[:,2],0,1))
    a = np.c_[basis*n[:,0,None],basis*n[:,1,None]]
    lp = linprog(np.r_[np.zeros(2*size),-1],np.c_[-a,np.ones(len(n))],
                 n[:,2],bounds=(-1,1))
    if not lp.success or lp.x[-1]<=.01:
        raise ValueError('no transverse moving projection')
    return BSpline(knots,lp.x[:-1].reshape(2,-1).T,3)


def _span_inverse(nodes, knots, k):
    """Invert the C0 collocation for a trial chart one span at a time.

    Endpoint samples are shared controls. The k-1 interior samples depend
    only on these endpoints and the interior controls of the same span.
    Use actual basis values at the rounded nodes, even on short spans.
    """
    from scipy.sparse import csr_matrix
    n = len(nodes)
    basis = BSpline.design_matrix(nodes, knots, k)
    spans = np.arange(0, n-1, k)
    rows = spans[:, None] + np.arange(1, k)
    cols = spans[:, None] + np.arange(k+1)
    # design_matrix emits the k+1 consecutive basis values per sample.
    # Fall back if the sparse representation or the span layout changes.
    if (not np.all(np.diff(basis.indptr) == k+1) or
            not np.all(basis.indices.reshape(n, k+1)[rows] == cols[:, None, :])):
        return None
    block = basis.data.reshape(n, k+1)[rows]
    inverse = np.linalg.inv(block[:, :, 1:k])
    weights = np.zeros((n, k+1))
    weights[rows, 1:k] = inverse
    ends = -(inverse @ block[:, :, [0, k]])
    weights[rows, 0] = ends[:, :, 0]
    weights[rows, k] = ends[:, :, 1]
    weights[::k, 0] = 1.
    indices = np.empty(weights.shape, dtype=np.int32)
    indices[:-1].reshape(-1, k, k+1)[:] = cols[:, None, :]
    indices[-1] = n-1
    transform = csr_matrix((weights.ravel(), indices.ravel(),
                            np.arange(n+1)*(k+1)), shape=(n, n))
    transform.eliminate_zeros()
    return transform


def _trial_net(x, y, kx, ky, k, world):
    ny, nx, dim = world.shape
    u = _span_inverse(x, kx, k)
    v = _span_inverse(y, ky, k)
    if u is None or v is None:
        return None
    a = v @ world.reshape(ny, -1)
    rhs = a.reshape(ny, nx, dim).transpose(1, 0, 2).reshape(nx, -1)
    b = u @ rhs
    return NdBSpline((kx, ky), b.reshape(nx, ny, dim), (k, k))


class Projection:
    def __init__(self,rim,sign,evaluate,fields):
        self.evaluate = evaluate
        self.fields = fields
        self.sign = sign
        self.rim = rim
        self.velocity = direction(rim,evaluate(rim)[2],sign)
        self.shift = self.velocity.antiderivative()
        self.uv = self.transform(rim)
        self.tree = cKDTree(self.uv)

    def transform(self,q):
        return q[:,:2]-self.shift(q[:,2])

    def seed(self,xy):
        return self.rim[self.tree.query(xy)[1],2]

    def lift(self,xy,t):
        return np.c_[xy+self.shift(t),t]

    def world(self,q):
        p = self.evaluate(q)[0]
        t = q[:,2]
        return np.einsum('ij,ijk->ik',p,self.fields[1](t))+self.fields[0](t)

    def cap(self,q):
        q = q.copy()
        for _ in range(18):
            _,g,j = self.evaluate(q)
            d = j[:,:2]
            den = (d*d).sum(1)
            if not np.all(den>0):
                return None
            delta = g[:,None]*d/den[:,None]
            q[:,:2] -= delta
            if abs(delta).max()<1.e-11:
                return q
        return None

    def solve(self,xy,seed):
        t = seed.copy()
        ok = np.zeros(len(t),bool)
        ids = np.arange(len(t))
        for _ in range(24):
            if not len(ids):
                break
            q = self.lift(xy[ids],t[ids])
            _,g,j = self.evaluate(q)
            delta,pivot = steps(g,j,self.velocity(t[ids]))
            done = abs(delta)<2.e-12
            ok[ids[done & (self.sign*pivot>0)]] = True
            move = ~done & np.isfinite(delta)
            ids = ids[move]
            t[ids] -= np.clip(delta[move],-.03,.03)
        return t,ok

    def roots(self,xy,seed):
        """Retry stalled Newton steps in an oriented local bracket."""
        t,ok = self.solve(xy,seed)
        for nearest in (True,False):
            ids = np.flatnonzero(~ok)
            if not len(ids):
                break
            p = xy[ids]
            b = self.seed(p) if nearest else seed[ids]
            def f(s):
                return self.sign*self.evaluate(self.lift(p,s))[1]
            lo,hi = b-.001,b+.001
            for step in (.002,.005,.01,.02,.04,.08,.16,.32):
                lo = np.where(f(lo)>0,b-step,lo)
                hi = np.where(f(hi)<0,b+step,hi)
            bracket = (f(lo)<=0)&(f(hi)>=0)
            for _ in range(34):
                mid = (lo+hi)/2
                plus = f(mid)>0
                hi,lo = np.where(plus,mid,hi),np.where(plus,lo,mid)
            t[ids],good = self.solve(p,hi)
            ok[ids] = good & bracket
        return self.lift(xy,t),ok

    def scan(self,bx,by):
        """Interpolate time across each inside interval of a scan line."""
        x,y = self.uv.T
        xt = np.c_[x,self.rim[:,2]]
        inside = np.zeros((len(by),len(bx)),bool)
        seed = np.zeros(inside.shape)
        for i,v in enumerate(by):
            j = np.flatnonzero((y[:-1]>v)!=(y[1:]>v))
            w = (v-y[j])/(y[j+1]-y[j])
            hits = xt[j]+(xt[j+1]-xt[j])*w[:,None]
            for (l,a),(r,b) in hits[np.argsort(hits[:,0])].reshape(-1,2,2):
                left,right = np.searchsorted(bx,[l,r])
                inside[i,left:right] = True
                seed[i,left:right] = np.interp(bx[left:right],[l,r],[a,b])
        return inside,seed

    def fit(self,axes,k=7,*,extend=True,history=None):
        # Internal multiplicity k makes interpolation local to each cell.
        # Activate the entire cell around every boundary segment as well
        # as cells wholly inside. No outside extension is used in a trim.
        bx,by = axes
        mask,_ = self.scan(*[(b[:-1]+b[1:])/2 for b in axes])
        u,v = [np.searchsorted(b,x)-1 for b,x in zip(axes,self.uv.T)]
        for l,r,a,b in zip(u,u[1:],v,v[1:]):
            mask[min(a,b):max(a,b)+1,min(l,r):max(l,r)+1] = True
        from scipy.ndimage import binary_dilation
        if extend:
            mask = binary_dilation(mask)
        x,kx = chart_nodes(bx,k)
        y,ky = chart_nodes(by,k)
        active = np.zeros((len(y),len(x)),bool)
        cells = np.repeat(np.repeat(mask,k,axis=0),k,axis=1)
        for i in (0,1):
            for j in (0,1):
                active[i:i+len(y)-1,j:j+len(x)-1] |= cells
        inside,seed = self.scan(x,y)
        world = np.zeros((*active.shape,3))
        # Only the mask changes when extending the chart. Refinement can
        # move Lobatto nodes, so match their actual values on both axes.
        # The scan interpolates from the same rim on every pass. Outside,
        # the seed is always the nearest rim visit at these coordinates.
        pending = active.copy()
        if history:
            ox,oy,valid,values,old_inside,old_seed = history
            _,a,c = np.intersect1d(y,oy,return_indices=True)
            _,b,d = np.intersect1d(x,ox,return_indices=True)
            old = np.ix_(c,d)
            new = np.ix_(a,b)
            reuse = (active[new] & valid[old] & (old_inside[old]==inside[new])
                     & (old_seed[old]==seed[new]))
            i,j = np.where(reuse)
            world[a[i],b[j]] = values[c[i],d[j]]
            pending[a[i],b[j]] = False
        iy,ix = np.where(pending)
        failed = []
        def batch(start):
            a,b = iy[start:start+60000],ix[start:start+60000]
            xy = np.c_[x[b],y[a]]
            t = seed[a,b]
            outer = ~inside[a,b]
            t[outer] = self.seed(xy[outer])
            q,ok = self.roots(xy,t)
            ok &= np.max(abs(q-.5),axis=1)<.56
            return a,b,xy,ok,self.world(q[ok])

        def collect(batches):
            for a,b,xy,ok,values in batches:
                world[a[ok],b[ok]] = values
                if not ok.all():
                    failed.append(xy[~ok])
                    active[a[~ok],b[~ok]] = False

        # Each block is a collection of independent scalar problems.
        # Keep writes and failed-station ordering on the calling thread.
        chunks = range(0,len(ix),60000)
        if len(chunks)>1 and _steps is not None:
            with ThreadPoolExecutor(max_workers=4) as pool:
                collect(pool.map(batch,chunks))
        else:
            collect(map(batch,chunks))
        if history is not None:
            history[:] = x,y,active,world,inside,seed
        if failed:
            return None,np.vstack(failed)
        # Only select subdivisions with the block solve. Always rebuild
        # and retest the extended chart with the original interpolator.
        if not extend and k == 7 and hasattr(BSpline, 'design_matrix'):
            try:
                trial = _trial_net(x,y,kx,ky,k,world)
            except np.linalg.LinAlgError:
                trial = None
            if trial is not None and np.isfinite(trial.c).all():
                return trial,None
        sy = make_interp_spline(y,world,k=k,t=ky)
        sx = make_interp_spline(x,sy.c.transpose(1,0,2),k=k,t=kx)
        return NdBSpline((kx,ky),sx.c,(k,k)),None

    def probes(self,n):
        x,y = [np.linspace(min(t),max(t),n)[1:-1] for t in self.uv.T]
        inside,seed = self.scan(x,y)
        a,b = np.where(inside)
        p = np.c_[x[b],y[a]]
        q,ok = self.roots(p,seed[a,b])
        if not np.all(ok):
            raise ValueError('interior contact root')
        return p,self.world(q)

    def boundary_probes(self):
        """Follow source isoparametric edges between the supplied stations.

        A straight chord in moving coordinates can miss a bend in the
        source trim. Keep the material edge fixed and solve only for
        contact time inside the neighboring visits.
        """
        a,b = self.rim[:-1],self.rim[1:]
        same = np.maximum(abs(a[:,:2]),abs(b[:,:2])) < 1.e-8
        same |= np.maximum(abs(a[:,:2]-1),abs(b[:,:2]-1)) < 1.e-8
        length = np.max(abs(a[:,:2]-b[:,:2]),axis=1)
        ids = np.flatnonzero(same.any(1) & (length>1.e-5))
        if not len(ids):
            return self.rim[:0]
        # Interior samples only. Include the midpoint of the last
        # short interval even when a larger interval dominates the arc.
        count = np.clip(np.ceil(length[ids]*40000).astype(int),2,256)
        j = np.repeat(ids,count-1)
        f = (np.arange(len(j))-np.repeat(np.cumsum(count-1)-count,count-1))/np.repeat(count,count-1)
        q = a[j]+f[:,None]*(b[j]-a[j])
        lo,hi = np.minimum(a[j,2],b[j,2]),np.maximum(a[j,2],b[j,2])
        for _ in range(12):
            _,g,d = self.evaluate(q)
            with np.errstate(divide='ignore',invalid='ignore'):
                step = g/d[:,2]
            good = np.isfinite(step)
            converged = good & (abs(step)<1.e-12)
            move = good & ~converged
            if not move.any():
                break
            q[move,2] = np.clip(q[move,2]-step[move],lo[move],hi[move])
        q = q[converged]
        uv = self.transform(q)
        return q[np.all((uv>=self.uv.min(0))&(uv<=self.uv.max(0)),axis=1)]

    def exchange(self,*,raw_limit=.00015,probe_boundary=False,prepare=None,pinch=False):
        uv = self.uv
        # Probe between rim stations as well as at the solver samples.
        n = np.ceil(abs(np.diff(uv,axis=0)).max(1)*800).astype(int)
        j = np.repeat(np.arange(len(n)),n)
        w = (np.arange(len(j))-np.repeat(np.cumsum(n)-n,n))/n[j]
        xy = uv[j]+w[:,None]*(uv[j+1]-uv[j])
        t = self.rim[:,2]
        q,ok = self.roots(xy,t[j]+w*(t[j+1]-t[j]))
        boundary = self.boundary_probes() if probe_boundary else self.rim[:0]
        rim = np.vstack([uv,xy[ok],self.transform(boundary) if len(boundary) else uv[:0]])
        target = self.world(np.vstack([self.rim,q[ok],boundary]))
        p,interior = self.probes(180)
        sites = np.vstack([rim,p])
        points = np.vstack([target,interior])
        # A change of grid only proposes a surface. Both plans solve
        # the same contact equation and pass the same geometric probes.
        # At a returning seam the two copies need consistent inverse
        # curves. Only try the shorter quintic spans when the smooth
        # join has independent material boundary probes.
        plans = [(7,60,False)]
        if not pinch:
            plans.insert(0,(7,12,True))
        elif len(boundary):
            plans.insert(0,(5,14,True))
        for degree,spans,directional in plans:
            axes = [np.linspace(min(t)-1.e-5, max(t)+1.e-5,
                                spans+1) for t in uv.T]
            result = self._refine(axes, sites, points, len(rim), raw_limit, directional, degree)
            if result is not None:
                if prepare is None:
                    return result
                # The shared station can differ from the material rim
                # on a smooth join. Accept only after its inverse trim
                # also passes. Retry the failed chart independently.
                try:
                    return prepare(result)
                except ValueError:
                    if not directional:
                        raise
        raise ValueError('moving chart refinement limit')

    def _refine(self, axes, sites, points, boundary_count, raw_limit, directional, degree):
        history = []
        check = None
        extend = False
        previous = None
        growing = 0
        for _ in range(32 if directional else 22):
            if (directional and max(map(len,axes)) > 600) or np.prod(list(map(len,axes)))>120000:
                break
            net,bad = self.fit(axes,k=degree,extend=extend,history=history)
            if degree==5 and net is None:
                # A missing inverse on the outer collar can persist under
                # bisection. Avoid multiplying its stations indefinitely.
                growing = growing+1 if previous and len(bad)>previous else 0
                if growing >= 3:
                    break
                previous = len(bad)
            else:
                previous,growing = None,0
            if net is not None:
                e,raw = distance(net,sites,points)
                if not np.all(np.isfinite(e)):
                    raise ValueError('nonfinite projection')
                refine = e>(4.e-5 if degree==5 else 8.e-5)
                refine[:boundary_count] = (e[:boundary_count]>2.e-7)|(raw[:boundary_count]>raw_limit)
                bad = sites[refine]
                if not len(bad) and not extend:
                    extend = True
                    continue
                if not len(bad):
                    # Staggered finer pass catches narrow source spans
                    # missed by the coarse grid. Retest all old stations.
                    if check is None:
                        check = self.probes(409)
                    extra,_ = distance(net,*check)
                    if not np.isfinite(extra).all():
                        raise ValueError('nonfinite interior probe')
                    bad = check[0][extra>4.e-5]
                    if not len(bad):
                        print('projection',net.c.shape,'rim',max(e[:boundary_count]),
                              'interior',max(e[boundary_count:],default=0.),
                              'fine',max(extra,default=0.),flush=True)
                        return net
            if directional and net is not None:
                axes = directional_split(axes, bad, net)
            else:
                axes = [subdivide(axis,z) for axis,z in zip(axes,bad.T)]
        return None


def has_return(wire):
    """A repeated coedge across the circuit origin also needs a cut."""
    return len(wire)>1 and any(r['arc']==wire[j-1]['arc'] for j,r in enumerate(wire))


def directional_split(axes, bad, net):
    """Split a failed cell along its stronger fifth difference.

    On the C0 grid the local block of (k+1) by (k+1) controls is
    exactly the Bézier net on the cell. The two directional derivative
    hulls have the same factorial after normalizing each span to [0,1].
    Use both directions near ties. This ranks proposals only.
    """
    cells = np.unique(np.stack([
        np.clip(np.searchsorted(a, b)-1, 0, len(a)-2)
        for a, b in zip(axes, bad.T)], axis=1), axis=0)
    k, l = net.k
    if k != l or k < 5 or net.c.shape[:2] != tuple((len(a)-1)*k+1 for a in axes):
        raise ValueError('expected equal-degree C0 projection spans')
    u, v = cells.T

    def score(p, row, col):
        result = np.empty(len(row))
        offsets = np.arange(k+1)
        for start in range(0, len(row), 1024):
            block = slice(start, start+1024)
            cp = p[row[block, None, None]*k + offsets[None, :, None],
                   col[block, None, None]*k + offsets[None, None, :]]
            d = np.diff(cp, n=5, axis=1)
            result[block] = np.linalg.norm(d, axis=3).max((1, 2))
        return result

    a = score(net.c, u, v)
    b = score(net.c.transpose(1, 0, 2), v, u)
    cuts = (u[a >= .98*b], v[b >= .98*a])
    result = []
    for axis, ids in zip(axes, cuts):
        j = np.unique(ids)
        result.append(np.sort(np.r_[axis, (axis[j]+axis[j+1])/2]))
    return result


def subdivide(axis,z):
    ids = np.clip(np.searchsorted(axis,z)-1,0,len(axis)-2)
    j = np.unique(ids)
    return np.sort(np.r_[axis,(axis[j]+axis[j+1])/2])


def reference_distance(net,xy,target):
    q = xy.copy()
    raw = np.linalg.norm(net(q)-target,axis=1)
    for _ in range(4):
        jac = np.stack([net(q,nu=a) for a in [(1,0),(0,1)]],axis=2)
        delta = (np.linalg.pinv(jac)@(net(q)-target)[...,None]).squeeze(2)
        q -= np.clip(delta,-.0005,.0005)
        for j in (0,1):
            q[:,j] = np.clip(q[:,j],net.t[j][0],net.t[j][-1])
    return np.linalg.norm(net(q)-target,axis=1),raw


_errors = getattr(KERNEL,'trim_chart_errors',None)
if _errors is not None:
    _size,_ptr = ctypes.c_size_t,ctypes.c_void_p
    _errors.argtypes = [_size]*4+[_ptr]*3+[_size]+[_ptr]*3
    _errors.restype = ctypes.c_bool


def distance(net,xy,target):
    """Fuse the two derivatives and the position for four bounded steps."""
    if (_errors is None or not isinstance(net,NdBSpline) or len(net.k)!=2
            or net.c.dtype!=np.float64 or net.c.ndim!=3 or net.c.shape[2]!=3
            or not net.extrapolate or any(k>7 or k<1 for k in net.k)):
        return reference_distance(net,xy,target)
    u,v,p,q,points = [np.require(x,dtype=np.float64,requirements=['C','A'])
                       for x in (*net.t,net.c,xy,target)]
    if (q.shape!=(len(q),2) or points.shape!=(len(q),3)
            or any(t.shape!=(n+k+1,) or t[k]!=t[0] or t[n]!=t[-1]
                   for t,n,k in zip((u,v),p.shape,net.k))):
        return reference_distance(net,xy,target)
    out = np.empty((len(q),2))
    if not _errors(*net.k,*p.shape[:2],u.ctypes.data,v.ctypes.data,p.ctypes.data,
                   len(q),q.ctypes.data,points.ctypes.data,out.ctypes.data):
        return reference_distance(net,xy,target)
    e,raw = out.T
    uncertain = ~np.isfinite(out).all(1)
    for limit in (2.e-7,4.e-5,8.e-5):
        uncertain |= abs(e-limit)<1.e-10
    for limit in (.00015,.002):
        uncertain |= abs(raw-limit)<1.e-10
    if uncertain.any():
        e[uncertain],raw[uncertain] = reference_distance(net,q[uncertain],points[uncertain])
    return e,raw
