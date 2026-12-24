"""Split a crossing AB that returns through two folds of B to a smooth BC join.

A supplies the repeated image. On B the two visits travel to a meeting
with BC. From there follow the regular sheet to the outgoing rank loss.
Every cut is provisional until all children, neighbors and paired lifts
pass the builder's existing tests.
"""
import ctypes
from dataclasses import dataclass, field

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.optimize import brentq, root

from trim_sampling import KERNEL


def require(ok):
    if not ok:
        raise ValueError("unresolved return")


def seeds(uv, orientation):
    """One transverse chord crossing per bracketed reversed run."""
    data = np.require(np.c_[uv,orientation],dtype=np.float64,requirements=['C','A'])
    require(data.shape==(len(data),3) and len(data)>=5)
    native = getattr(KERNEL,'trim_fold_seeds',None)
    if native is not None:
        native.argtypes = [ctypes.c_size_t,ctypes.c_void_p,ctypes.c_void_p]
        native.restype = ctypes.c_size_t
        out = np.empty((len(data),4))
        size = native(len(data),data.ctypes.data,out.ctypes.data)
        return out[:size]
    sign = data[:,2]
    require(np.all(np.isfinite(data)) and np.all(sign!=0) and sign[0]>0 and sign[-1]>0)
    turns = np.flatnonzero(np.diff(sign>0))
    out = []
    last = lo = 0
    for k in range(0,len(turns),2):
        hit = []
        hi = turns[k+2] if k+2<len(turns) else len(data)-1
        for i in range(lo,turns[k]):
            for j in range(turns[k+1]+1,hi):
                m = np.array([uv[i+1]-uv[i],uv[j]-uv[j+1]]).T
                if np.linalg.det(m)==0:
                    continue
                r,s = np.linalg.solve(m,uv[j]-uv[i])
                if 0<r<1 and 0<s<1:
                    hit.append((i,r,j,s))
        require(len(hit)==1 and sum(hit[0][:2])>last)
        out.extend(hit)
        last = sum(hit[0][2:])
        lo = turns[k+1]+1
    return out


def point(surface,uv):
    return np.array(surface.Value(*uv).Coord())


def solve(f,x,tol):
    z = root(f,x,tol=1.e-12)
    require(np.max(abs(z.fun))<=tol and np.all(np.isfinite(z.x)))
    return z.x


def parameter(f,axis,u):
    return brentq(lambda t:f(t)[axis]-u,f.x[0],f.x[-1])


@dataclass
class Event:
    left: float
    right: float
    start: float
    finish: float
    triple: np.ndarray
    returning: np.ndarray
    continuation: np.ndarray


def events(a,b,c,ab,bc,jet):
    def normal(x):
        return np.cross(*jet(b,x)[1].T)
    ref = normal(ab(0.)[2:])
    require(np.linalg.norm(ref)>0)
    ref /= np.linalg.norm(ref)
    def sign(x):
        return normal(x)@ref

    x = ab(ab.x)
    hits = seeds(x[:,:2],[sign(q) for q in x[:,2:]])
    require(len(hits)>0)
    # Use a common, strictly ordered material coordinate. The other
    # coordinate is free for transverse continuation toward the seam.
    def monotone(t):
        return np.all(np.diff(t)>0) or np.all(np.diff(t)<0)
    axis = next((i for i in (0,1) if monotone(x[:,2+i]) and
                 monotone(bc(bc.x)[:,i])),None)
    require(axis is not None)
    along = 1-axis

    def coincidence(z):
        p = point(a,z[:2])
        return np.r_[p-point(b,z[2:4]),p-point(b,z[4:])]

    def section(z):
        first,last = z[2:4],z[4:]
        l,r = [parameter(ab,2+axis,p[axis]) for p in (first,last)]
        require(0<l<r<ab.x[-1] and sign(first)>0 and sign(last)>0)
        start = parameter(bc,axis,first[axis])
        direction = last[axis]-first[axis]
        require(direction!=0)
        # Continue B=B from the distinct visits, never accepting the
        # diagonal. Fix the transverse coordinate on the first visit.
        q = z[2:].copy()
        delta = np.zeros(4)
        path = [q]
        row = np.eye(4)[along]
        for v in np.linspace(first[along],bc(start)[along],61)[1:]:
            u = q+delta
            for _ in range(16):
                p,dp = jet(b,u[:2])
                h,dh = jet(b,u[2:])
                error = np.r_[p-h,u[along]-v]
                if np.max(abs(error))<1.e-11:
                    break
                u -= np.linalg.solve(np.vstack([np.c_[dp,-dh],row]),error)
            else:
                raise ValueError("singular return")
            require((u[2+axis]-u[axis])*direction>0 and sign(u[:2])>0 and sign(u[2:])>0)
            delta,q = u-q,u
            path.append(q)

        def seam(y):
            u = bc(y[0])[:2]
            return (point(b,u)-point(b,y[1:]))/(y[1+axis]-u[axis])
        start = parameter(bc,axis,q[axis])
        match = solve(seam,np.r_[start,q[2:]],1.e-8)
        start,other = match[0],match[1:]
        base = bc(start)
        require(0<start<bc.x[-1] and (other[axis]-base[axis])*direction>0)
        path[-1] = np.r_[base[:2],other]
        stop = parameter(bc,axis,other[axis])
        require(stop>start)

        def det(t):
            return sign(bc(t)[:2])
        # Both changes of orientation must be on the discarded join.
        grid = np.linspace(start,stop,129)
        values = np.array([det(t) for t in grid])
        turns = np.flatnonzero(np.diff(values>0))
        require(len(turns)==2 and values[0]>0 and values[-1]>0)
        j = turns[-1]
        end = brentq(det,grid[j],grid[j+1])
        tail = bc(end)
        # At a nearly tangent smooth join the fitted sheets need not
        # intersect exactly. Use the regular transverse section on B
        # and project its lift to C. Reject an out-of-tolerance fit.
        branch = []
        for f in np.linspace(0.,1.,24):
            u = (1-f)*other+f*tail[:2]
            require(f==1 or sign(u)>0)
            target = point(b,u)
            v = (1-f)*base[2:]+f*tail[2:]
            if 0<f<1:
                for _ in range(10):
                    p,d = jet(c,v)
                    step = np.linalg.lstsq(d,target-p,rcond=1.e-10)[0]
                    v += step
                    if np.linalg.norm(step)<1.e-14:
                        break
            require(np.linalg.norm(point(c,v)-target)<=(1.e-6 if f in (0.,1.) else 1.e-7))
            branch.append(np.r_[u,v])
        require(any(monotone(np.asarray(branch)[:,k]) for k in (2,3)))
        return Event(l,r,start,end,z,np.asarray(path),np.asarray(branch))

    result = []
    for i,s,j,t in hits:
        i,j = int(i),int(j)
        left,right = x[i]+s*(x[i+1]-x[i]),x[j]+t*(x[j+1]-x[j])
        z = solve(coincidence,np.r_[left,right[2:]],1.e-9)
        e = section(z)
        require(ab.x[i]<=e.left<=ab.x[i+1] and ab.x[j]<=e.right<=ab.x[j+1])
        if result:
            require(result[-1].right<e.left and result[-1].finish<e.start)
        result.append(e)
    return result


def complement(f,removed):
    """Keep the original interior stations, replacing only the event endpoints."""
    t,first = 0.,f(0.)
    for l,r,x,y in [*removed,(f.x[-1],0,f(f.x[-1]),None)]:
        require(l>t)
        u = np.r_[t,f.x[(f.x>t+1.e-9)&(f.x<l-1.e-9)],l]
        q = f(u)
        q[0],q[-1] = first,x
        yield q,u-t
        t,first = r,y


def key(row):
    return int(row['arc']),int(row['side'])


def rev(row):
    return row['reversed']=='true'


def replace(wire,arc,ids,side,reverse):
    result = []
    for row in wire:
        if key(row)[0]!=arc:
            result.append(row)
            continue
        backwards = rev(row)!=reverse
        for i in reversed(ids) if backwards else ids:
            result.append(dict(row,arc=str(i),side=str(side),reversed=str(backwards).lower()))
    return result


@dataclass
class Surgery:
    points: list = field(default_factory=list)
    ends: dict = field(default_factory=dict)
    children: set = field(default_factory=set)

    def vertex(self,p):
        self.points.append(p)
        return len(self.points)-1

    def splice(self,aw,bw,cw,curves,next_id,sampler,ops):
        # BW starts with the smooth join and ends with the returning
        # crossing. Walk both original arcs outwards from the same corner.
        ax,ks = key(bw[-1])
        bx,kt = key(bw[0])
        ra,rb = not rev(bw[-1]),rev(bw[0])
        def chart(i,k,back):
            s,t,x = curves[i,k]
            h,u,y = curves[i,1-k]
            require(np.array_equal(t,u))
            z = np.c_[x,y]
            if back:
                t,z = t[-1]-t[::-1],z[::-1]
            return s,h,CubicSpline(t,z)
        a,b,ab = chart(ax,1-ks,ra)
        b2,c,bc = chart(bx,kt,rb)
        require(b==b2 and len({a,b,c})==3 and np.linalg.norm(ab(0.)[2:]-bc(0.)[:2])<1.e-8)
        folds = events(a,b,c,ab,bc,ops.surface_derivative)
        # New junctions are shared by identity, including the two
        # distinct B visits. Original solver vertices are symbolic
        # (arc, last) references and are resolved before overwriting.
        triples = [self.vertex(point(a,e.triple[:2])) for e in folds]
        starts = [self.vertex(point(b,bc(e.start)[:2])) for e in folds]
        stops = [self.vertex(point(b,bc(e.finish)[:2])) for e in folds]

        def edge(s,h,p,q,z,t=None,index=None):
            nonlocal next_id
            if t is None:
                t = np.r_[0.,np.cumsum(np.linalg.norm(np.diff(z,axis=0),axis=1))]
            require(np.all(np.diff(t)>0))
            if index is None:
                index = next_id
                next_id += 1
            self.ends[index] = p,q
            pair = ops.refine((s,t,z[:,:2]),(h,t,z[:,2:]),sampler=sampler)
            curves[index,0],curves[index,1] = pair
            return index

        ab_cuts = [(e.left,e.right,e.triple[:4],e.triple[[0,1,4,5]]) for e in folds]
        bc_cuts = [(e.start,e.finish,bc(e.start),bc(e.finish)) for e in folds]
        aa,bb,cc,dd = [],[],[],[]
        for j,(z,t) in enumerate(complement(ab,ab_cuts)):
            p = triples[j-1] if j else (ax,ra)
            q = triples[j] if j<len(folds) else (ax,not ra)
            aa.append(edge(a,b,p,q,z,t,ax if j==0 else None))
        for j,(z,t) in enumerate(complement(bc,bc_cuts)):
            p = stops[j-1] if j else (bx,rb)
            q = starts[j] if j<len(folds) else (bx,not rb)
            bb.append(edge(b,c,p,q,z,t,bx if j==0 else None))
        for j,e in enumerate(folds):
            cc.append(edge(b,b,triples[j],starts[j],e.returning))
            dd.append(edge(b,c,starts[j],stops[j],e.continuation))

        # Each step produces one disk on B. The existing remainder,
        # including any unrelated pinches, belongs to the final disk.
        def use(i,k,r=False):
            return dict(bw[0],arc=str(i),side=str(k),reversed=str(r).lower())
        disks = []
        for j in range(len(bb)):
            ring = [use(dd[j-1],0)] if j else []
            ring.append(use(bb[j],0))
            ring.extend([use(cc[j],0,True)] if j<len(folds) else bw[1:-1])
            ring.append(use(aa[j],1,True))
            if j:
                ring.append(use(cc[j-1],1))
            # A nonperiodic surface cannot store both pcurves on the
            # same OCCT handle. Restrict copies at existing knots.
            sheet = ops.cut_support(b.Copy(),ring,curves)
            for row in ring:
                k = key(row)
                _,t,x = curves[k]
                curves[k] = sheet,t,x
            disks.append(ring)
        across = [i for pair in zip(bb,dd) for i in pair]+bb[-1:]
        return [replace(aw,ax,aa,0,ra),replace(cw,bx,across,1,rb),*disks],next_id



def knot_path(sheet,z,knot,jet):
    """Trace two distinct visits using their signed v separation as section."""
    def normal(x):
        return np.cross(*jet(sheet,x)[1].T)
    ref = normal(z[:2])
    ref /= np.linalg.norm(ref)
    side = np.sign(z[0]-knot)
    q = z.copy()
    path = [q]
    step = np.zeros(4)
    for gap in np.linspace(q[1]-q[3],0.,101)[1:-1]:
        x = q+step
        for _ in range(16):
            a,da = jet(sheet,x[:2])
            b,db = jet(sheet,x[2:])
            err = np.r_[a-b,x[1]-x[3]-gap]
            if np.max(abs(err))<1.e-11:
                break
            x -= np.linalg.solve(np.vstack([np.c_[da,-db],[0.,1.,0.,-1.]]),err)
        else:
            raise ValueError("unresolved knot return")
        require((x[0]-knot)*side>0 and (x[2]-knot)*side<0)
        require(normal(x[:2])@ref>0 and normal(x[2:])@ref>0)
        step,q = x-q,x
        path.append(q)
    # The two visits must approach the same knot. Evaluate the
    # one-sided Jacobian outside OCCT's knot comparison tolerance.
    require(max(abs(q[[0,2]]-knot))<.05*abs(z[0]-z[2]))
    def rank(v):
        u = knot-side*64*np.finfo(float).eps*max(1.,abs(knot))
        return normal([u,v])@ref
    v = brentq(rank,q[3],q[3]-4*(q[1]-q[3]))
    tip = np.array([knot,v])
    # At small separation Newton can collapse onto the diagonal.
    # Retain the outgoing sheet and project the other visit. Only
    # the limiting point itself may be on the diagonal.
    for f in np.linspace(0.,1.,13)[1:-1]:
        u = (1-f)*q[2:]+f*tip
        w = (1-f)*q[:2]+f*tip
        target = point(sheet,u)
        for _ in range(10):
            p,d = jet(sheet,w)
            step = np.linalg.lstsq(d,target-p,rcond=1.e-10)[0]
            w += step
            if np.linalg.norm(step)<1.e-14:
                break
        require(side*(w[0]-knot)>0 and normal(u)@ref>0 and normal(w)@ref>0)
        require(np.linalg.norm(point(sheet,w)-target)<1.e-8)
        path.append(np.r_[w,u])
    path.append(np.tile(tip,2))
    return np.array(path)


def knot_splice(plan,aw,bw,i,k,trial,original,traces,get,n,sampler,ops):
    """A missing self edge can also terminate at an internal source knot."""
    name = aw[0]['source']
    knots = get.crease_knots.get(name,())
    require(len(knots)>0)
    a,_,x = original[i,k]
    b,_,y = original[i,1-k]
    data = np.array([[float(r[c+str(k+1)]) for c in 'uvt'] for r in traces[i]])
    require(len(x)>3 and np.allclose(x,data[:,:2],rtol=0,atol=1.e-7))
    require(np.all(np.diff(x[:,0])>0) or np.all(np.diff(x[:,0])<0))
    j = np.argmax(abs(np.diff(x[:,1])))
    require(0<j<len(x)-2)
    l,r = x[j:j+2]
    inside = [v for v in knots if (v-l[0])*(v-r[0])<0]
    require(len(inside)==1)
    knot = inside[0]

    def triple(q):
        p = point(b,q[4:])
        return np.r_[point(a,q[:2])-p,point(a,q[2:4])-p]
    z = solve(triple,np.r_[l,.5*(l+r),y[j]],1.e-9)
    require(np.all(np.diff([l[0],z[0],knot,z[2],r[0]])*(r[0]-l[0])>0))
    # Rebuild the source time graph when the triple extends its v range.
    # The extrapolated solve above supplies only a seed.
    visits = np.array([[float(q[c+str(key(w)[1]+1)]) for c in 'uvt']
                       for w in aw for q in traces[key(w)[0]]])
    rebuilt = get(name,np.vstack([visits,[z[0],z[1],data[j,2]]]))
    require(isinstance(rebuilt,tuple) and np.array_equal(rebuilt[1][:-1],visits[:,:2]))
    old,a = a,rebuilt[0]
    z = solve(triple,z,1.e-9)
    require(np.all(np.diff([l[0],z[0],knot,z[2],r[0]])*(r[0]-l[0])>0))
    bounds = np.array(a.Bounds()).reshape(2,2)
    require(np.all((z[:4].reshape(2,2)>=bounds[:,0]-1.e-10)&
                   (z[:4].reshape(2,2)<=bounds[:,1]+1.e-10)))
    # All old inverse curves on the new chart must retain their lifts.
    for row in aw:
        s,t,uv = trial[key(row)]
        require(s==old)
        if key(row)[0]==i:
            continue
        probe = (t[:-1,None]+np.diff(t)[:,None]*np.arange(8)/8).ravel()
        from scipy.interpolate import make_interp_spline
        pts = make_interp_spline(t,uv,k=min(len(t)-1,3))(np.r_[probe,t[-1]])
        require(np.all(np.linalg.norm(sampler.evaluate(old,pts)-sampler.evaluate(a,pts),
                                     axis=1)<1.e-8))
        trial[key(row)] = a,t,uv
    path = knot_path(a,z[:4],knot,ops.surface_derivative)
    triple_id = plan.vertex(point(b,z[4:]))
    tip_id = plan.vertex(point(a,path[-1,:2]))
    for arc,xx,yy in [(i,np.vstack([x[:j+1],z[:2]]),np.vstack([y[:j+1],z[4:]])),
                      (n,np.vstack([z[2:4],x[j+1:]]),np.vstack([z[4:],y[j+1:]]))]:
        t = np.r_[0,np.cumsum(np.linalg.norm(np.diff(sampler.evaluate(a,xx),axis=0),axis=1))]
        require(np.all(np.diff(t)>0))
        trial[arc,k],trial[arc,1-k] = ops.refine((a,t,xx),(b,t,yy),sampler=sampler,extended=True)
    t = np.r_[0,np.cumsum(np.linalg.norm(np.diff(path,axis=0),axis=1))]
    trial[n+1,0],trial[n+1,1] = (a,t,path[:,:2]),(a,t,path[:,2:])
    plan.ends.update({i:((i,False),triple_id),n:(triple_id,(i,True)),n+1:(triple_id,tip_id)})
    first = []
    for row in aw:
        if key(row)[0]!=i:
            first.append(row)
            continue
        p,q = (n,i) if rev(row) else (i,n)
        side = int(rev(row))
        first.extend([dict(row,arc=str(p)),dict(row,arc=str(n+1),side=str(side),reversed='false'),
                      dict(row,arc=str(n+1),side=str(1-side),reversed='true'),dict(row,arc=str(q))])
    return [first,replace(bw,i,[i,n],1-k,False)],n+2


def attempt(prepared,failures,ready,curves,original,traces,get,sampler,cache,cuts,next_id,ops):
    """Commit complete three-panel substitutions. Leave other failures intact."""
    result = Surgery()
    owners = {key(row):wire for wire,_ in prepared for row in wire}
    reserved = {int(r['arc']) for ends in cuts.values() for r in ends}
    consumed = set()
    for aw,keys in failures:
        if id(aw) in ready or id(aw) in consumed or len(keys)!=1:
            continue
        i,k = keys[0]
        bw = owners.get((i,1-k))
        if (not bw or id(bw) in consumed or i in reserved or i not in traces or
                traces[i][0]['kind']!='Crossing' or aw is bw):
            continue
        at = next(j for j,r in enumerate(bw) if key(r)==(i,1-k))
        order = bw[at+1:]+bw[:at+1]
        j,m = key(order[0])
        cw = owners.get((j,1-m))
        through = (cw and id(cw) not in consumed and j not in reserved and j in traces
                   and traces[j][0]['kind']=='Smooth' and len({id(aw),id(bw),id(cw)})==3)
        incident = (aw,bw,cw) if through else (aw,bw)
        group = {id(w) for w in incident}
        if any(not w[0]['source'].startswith('Face(') for w in incident):
            continue
        trial = curves.copy()
        plan = Surgery(result.points.copy(),{})
        verified,extra,children = {},{},[]
        try:
            if through:
                rings,n = plan.splice(aw,order,cw,trial,next_id,sampler,ops)
                count = len(plan.ends)//4
            else:
                require((i,k) in original and (i,1-k) in original)
                rings,n = knot_splice(plan,aw,bw,i,k,trial,original,traces,get,next_id,sampler,ops)
                count = 1
            for ring in rings:
                if any(r['arc']==ring[t-1]['arc'] for t,r in enumerate(ring)):
                    split = ops.split_pinch(ring,trial,n)
                    require(split is not None)
                    parts,samples,added = split
                    extra.update(added)
                    n += len(added)
                else:
                    parts = [ring]
                    samples = ops.panel(ring,trial,sampler=sampler)
                for part in parts:
                    verified[id(part)] = {key(r):samples[key(r)] for r in part}
                    children.append(part)
            paired = {k:v for check in verified.values() for k,v in check.items()}
            # Each child must close in the actual exchange geometry.
            # Test the new vertex against both lifts independently.
            for arc,ends in plan.ends.items():
                for k in (0,1):
                    sheet,_,uv = trial[arc,k]
                    for at,vertex in enumerate(ends):
                        if isinstance(vertex,int):
                            require(np.linalg.norm(point(sheet,uv[-at])-plan.points[vertex])<=1.e-6)
            for arc in plan.ends.keys() | extra.keys():
                require((arc,0) in paired and (arc,1) in paired)
                d = paired[arc,0]-paired[arc,1]
                require(np.all(np.linalg.norm(d,axis=1)<=1.e-6))
        except (ValueError,ArithmeticError,np.linalg.LinAlgError):
            continue
        err = max(e for w,e in prepared if id(w) in group)
        prepared[:] = [(w,e) for w,e in prepared if id(w) not in group]
        prepared.extend((w,err) for w in children)
        for k in paired:
            cache.pop(k,None)
            curves[k] = trial[k]
        for old in group:
            ready.pop(old,None)
        ready.update(verified)
        result.children.update(id(w) for w in children)
        result.points = plan.points
        result.ends.update(plan.ends)
        next_id = n
        cuts.update(extra)
        consumed.update(group)
        print('branch surgery',i,j if through else 'knot','triple events',count,
              'paired arcs',len(plan.ends),'panels',len(children),flush=True)
    return result,next_id
