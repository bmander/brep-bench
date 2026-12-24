"""Single charts through regular time folds. See PrimitiveContact.lean."""
import numpy as np
from scipy.interpolate import BSpline
from scipy.spatial import cKDTree

from moving_projection import Projection,has_return
from rotating_chart import RotatingMap,contact
from fold_network import anchors
from ruling_contact import project,targets


def shear_slopes(q, gradient, reference=.05):
    """Reduce the worst sampled variation of u over the chart rectangle.

    Orient g by the reference pivot. For x=t-a*u-b*v, at fixed budget D,
    width*|gt| + height*|gv+b*gt| <= D*(gu+a*gt) is linear in a, b and
    the two x limits after splitting the absolute value. See Shear.lean.
    This selects a trial. Neither interpolation nor trim checks are skipped.
    """
    from scipy.optimize import linprog
    u,v,t = q.T
    norm = np.linalg.norm(gradient,axis=1)
    if not np.all(np.isfinite(norm) & (norm>0)) or np.ptp(v)==0:
        return None
    sign = np.sign(gradient[0,0]+reference*gradient[0,2])
    gu,gv,gt = (gradient*sign/norm[:,None]).T
    height = np.ptp(v)
    zero,one = np.zeros_like(t),np.ones_like(t)
    # Variables are a, b, min(x), max(x). Keep the pivot strictly
    # inside the regularity threshold of the scalar root solver.
    fixed = np.vstack([np.c_[u,v,one,zero],np.c_[-u,-v,zero,-one],
                       np.c_[-gt,zero,zero,zero]])
    rhs = np.r_[t,-t,gu-.011]
    mag = abs(gt)

    def fit(cost):
        rows = np.vstack([fixed,np.c_[-cost*gt,height*gt,-mag,mag],
                          np.c_[-cost*gt,-height*gt,-mag,mag]])
        upper = np.r_[rhs,cost*gu-height*gv,cost*gu+height*gv]
        return linprog([0.,0.,-1.,1.],rows,upper,
                       bounds=[(-1,1),(-1,1),(None,None),(None,None)],method='highs')

    def score(a,b):
        pivot = gu+a*gt
        if not np.all(pivot>.01):
            return np.inf
        return np.max((mag*np.ptp(t-a*u-b*v)+height*abs(gv+b*gt))/pivot)

    # Bound the search work. Larger costs still have the reference plan.
    lo,hi = 0.,8.
    best = fit(hi)
    if not best.success:
        return None
    for _ in range(19):
        mid = (lo+hi)/2
        trial = fit(mid)
        if trial.success:
            hi,best = mid,trial
        else:
            lo = mid
    a,b = best.x[:2]
    return (a,b) if score(a,b)<score(reference,0.) else None


class Longitudinal(Projection):
    """Solve in u at fixed (time - slope*u - cross_slope*v, v). Internally swap u and time."""
    def __init__(self,q,evaluate,fields,slope,cross_slope=0.):
        self.fields = fields
        self.source = evaluate
        self.slope = slope
        self.cross_slope = cross_slope
        self.rim = q[:,[2,1,0]]
        self.lo,self.hi = min(q[:,0])-.0001,max(q[:,0])+.0001
        self.uv = self.material(q)
        self.tree = cKDTree(self.uv)
        j = evaluate(q)[2]
        pivot = j[:,0]+slope*j[:,2]
        self.sign = np.sign(pivot[0])
        if not np.all(self.sign*pivot>.01*np.linalg.norm(j,axis=1)):
            raise ValueError('longitudinal projection changes orientation')

    def transform(self,q):
        return self.material(q[:,[2,1,0]])

    def lift(self,xy,u):
        return np.c_[xy[:,0]+self.slope*u+self.cross_slope*xy[:,1],xy[:,1],u]

    def velocity(self,u):
        return np.tile([self.slope,0.],(len(u),1))

    def material(self,q):
        return np.c_[q[:,2]-self.slope*q[:,0]-self.cross_slope*q[:,1],q[:,1]]

    def evaluate(self,x):
        # The tensor needs a collar outside the trim. Continuing a
        # short clamped end span there can introduce a spurious fold.
        # Continue its first jet instead. Check actual interior roots
        # against the unclipped source separately.
        y = x[:,[2,1,0]].copy()
        y[:,0] = np.clip(y[:,0],self.lo,self.hi)
        p,g,j = self.source(y)
        ix = np.flatnonzero(x[:,2]!=y[:,0])
        if len(ix):
            delta = x[ix,2]-y[ix,0]
            g[ix] += delta*j[ix,0]
            z = y[ix].copy()
            h = -np.sign(delta)*1.e-6
            z[:,0] += h
            p[ix] += (self.source(z)[0]-p[ix])*(delta/h)[:,None]
        return p,g,j[:,[2,1,0]]

    def world(self,q):
        p = self.evaluate(q)[0]
        t = q[:,0]
        return np.einsum('ij,ijk->ik',p,self.fields[1](t))+self.fields[0](t)

    def probes(self,n):
        x,y = [np.linspace(min(t),max(t),n)[1:-1] for t in self.uv.T]
        inside,seed = self.scan(x,y)
        a,b = np.where(inside)
        xy = np.c_[x[b],y[a]]
        q,ok = self.roots(xy,seed[a,b])
        if not np.all(ok & (q[:,2]>=self.lo) & (q[:,2]<=self.hi)):
            raise ValueError('interior root outside longitudinal chart')
        return xy,self.world(q)


class Aligned(Projection):
    """Stop the u shift over a source crease, then resume before g_t vanishes."""
    def __init__(self,q,evaluate,fields,knots,turns):
        self.fields,self.evaluate,self.rim = fields,evaluate,q
        self.knots = knots
        hits = [q[abs(q[:,0]-k)<1.e-8,2] for k in knots if min(q[:,0])<k<max(q[:,0])]
        if not hits or any(len(h)<2 for h in hits):
            raise ValueError('unlocated source crease')
        t = np.concatenate(hits)
        end = min(p[2] for p in turns.values())
        gap = (end-max(t))/8
        # Quantize to the material continuation step. Flat portions
        # permit inserting the crease as one complete tensor knot.
        a,b,c = np.round([.75*min(t),max(t)+gap,end-gap],3)
        if not 0<a<min(t)<=max(t)<b<c<end<1:
            raise ValueError('no room for the crease transition')
        j = evaluate(q)[2]
        self.sign = np.sign(j[np.argmin(abs(q[:,2]-min(t))),2])
        scale = self.sign*np.sign(j[0,0])
        self.velocity = BSpline([0]*4+[a/2]*3+[a]*3+[b]*3+[c]*3+[1]*4,
                                np.array([[scale,0.]]*5+[[0.,0.]]*6+[[scale,0.]]*5),3)
        primitive = self.velocity.antiderivative()
        self.shift = lambda t:primitive(t)-primitive((a+b)/2)
        pivot = j[:,2]+j[:,0]*self.velocity(q[:,2])[:,0]
        if not np.all(self.sign*pivot>.01*np.linalg.norm(j,axis=1)):
            raise ValueError('aligned projection changes orientation')
        self.uv = self.transform(q)
        self.tree = cKDTree(self.uv)

    def fit(self,axes,**kw):
        x = axes[0]
        axes[0] = np.unique(np.r_[x,self.knots[(x[0]<self.knots)&(self.knots<x[-1])]])
        return super().fit(axes,**kw)


def construct(wire,traces,data,fields,sources,ops,sampler):
    _,q = ops.wire_parameters(wire,traces)
    ev = contact(data,q,fields)
    turns = anchors(data,q,fields,wire,traces,sources)
    u,m = np.unique(data[2],return_counts=True)
    knots = u[m==data[0]]
    if np.any((min(q[:,0])+1.e-7<knots)&(knots<max(q[:,0])-1.e-7)):
        chart = Aligned(q,ev,fields,knots,turns)
        return exchange(chart,RotatingMap(chart.transform,chart.cap),.002,
                        wire,traces,ops,sampler)

    def longitudinal(a,b):
        chart = Longitudinal(q,ev,fields,a,b)
        mapping = RotatingMap(chart.material,lambda _:None)
        return exchange(chart,mapping,.00015,wire,traces,ops,sampler)

    try:
        slopes = shear_slopes(q,ev(q)[2])
        if slopes is not None:
            return longitudinal(*slopes)
    except (ValueError,ArithmeticError,np.linalg.LinAlgError):
        # The boundary gradient alone cannot exclude an interior turn.
        # Rebuild the reference chart with its own grid and inverse visits.
        pass
    return longitudinal(.05,0.)


def exchange(chart,mapping,limit,wire,traces,ops,sampler):
    def prepare(net):
        xy = project(net,chart.uv,targets(wire,traces),limit=limit)
        if np.max(np.linalg.norm(xy-chart.uv,axis=1))>.0001:
            raise ValueError('large inverse trim displacement')
        sheet = ops.surface(*net.k,*net.t,net.c,[])
        local,error = ops.prepare(lambda *_:(sheet,xy,'generator'),wire,traces,True,'atlas')
        sampler.register(sheet,*net.k,*net.t,net.c,[])
        return local,error,sheet,mapping,getattr(chart,"knots",None)

    pinch = has_return(wire)
    return chart.exchange(raw_limit=limit,prepare=prepare,pinch=pinch)


def crease_pair(first,second,knot,sampler,ops):
    """Separate the two one-sided cubics at an isolated source crease."""
    from scipy.optimize import root
    (a,t,x),(b,_,y) = first,second
    d = x[:,0]-knot
    hits = np.flatnonzero(d[:-1]*d[1:]<0)
    if len(hits)!=1 or len(y)!=len(x):
        raise ValueError('ambiguous crease crossing')
    i = int(hits[0])
    z = np.c_[x,y]
    section = z[i:i+2,1:]
    def residual(q):
        return (sampler.evaluate(a,np.array([[knot,q[0]]]))[0]-
                sampler.evaluate(b,q[None,1:])[0])
    # A C0 crease can produce very different inverse speeds on either
    # side. Seed from the nearer station, not the spatial midpoint.
    near = np.argmin(abs(d[i:i+2]))
    sol = root(residual,section[near],tol=1.e-12)
    v = np.r_[knot,sol.x]
    if (not np.linalg.norm(sol.fun)<1.e-9 or
            not np.linalg.norm(sol.x-section[near])<np.linalg.norm(section[0]-section[1])):
        raise ValueError('crease solve left bracket')
    xyz = sampler.evaluate(a,v[None,:2])[0]
    chord = sampler.evaluate(a,x[i:i+2])
    span = np.linalg.norm(chord[0]-chord[1])
    distances = np.linalg.norm(chord-xyz,axis=1)
    if not (min(distances)>1.e-9 and sum(distances)<1.1*span):
        raise ValueError('crease outside crossing')
    result = []
    for points in (np.vstack([z[:i+1],v]),np.vstack([v,z[i+1:]])):
        p = sampler.evaluate(a,points[:,:2])
        u = np.r_[0.,np.cumsum(np.linalg.norm(np.diff(p,axis=0),axis=1))]
        if not np.all(np.diff(u)>0):
            raise ValueError('coincident crease stations')
        result.append(ops.refine((a,u,points[:,:2]),(b,u,points[:,2:]),
                                 sampler=sampler,extended=True,wide=True))
    return xyz,result


def split_creases(prepared,curves,original,traces,aligned,sampler,ops,
                  surgery,ready,cache,next_id,accept):
    """Commit only if both reconstructed wires and both pairs validate."""
    from fold_panels import neighbor
    if not aligned:
        return next_id
    owners = {(int(r['arc']),int(r['side'])):w for w,_ in prepared for r in w}
    for (arc,k),first in original.items():
        other = arc,1-k
        if (first[0] not in aligned or arc in surgery.ends or
                (arc,k) not in owners or other not in owners or other not in original or
                traces[arc][0]['kind']!='Crossing' or
                accept(curves[arc,k],curves[other])):
            continue
        wires = owners[arc,k],owners[other]
        if wires[0] is wires[1]:
            continue
        for knot in aligned[first[0]]:
            try:
                xyz,pairs = crease_pair(first,original[other],knot,sampler,ops)
                trial = curves.copy()
                for index,pair in zip((arc,next_id),pairs):
                    if not accept(*pair):
                        raise ValueError('unresolved crease pair')
                    trial[index,k],trial[index,1-k] = pair
                updated = [neighbor(w,{arc:next_id}) for w in wires]
                pending = {}
                checks = [ops.panel(w,trial,sampler=sampler,cache=pending) for w in updated]
            except (ValueError,ArithmeticError,np.linalg.LinAlgError):
                continue
            vertex = surgery.vertex(xyz)
            surgery.ends[arc] = ((arc,False),vertex)
            surgery.ends[next_id] = (vertex,(arc,True))
            curves.update(trial)
            cache.update(pending)
            for w,new,check in zip(wires,updated,checks):
                w[:] = new
                ready[id(w)] = check
                surgery.children.add(id(w))
            print('shared crease',arc,next_id,flush=True)
            next_id += 1
            break
    return next_id
