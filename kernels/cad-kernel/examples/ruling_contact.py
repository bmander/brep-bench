"""Contact graphs on rational extrusions, see RulingContact.lean."""
import ctypes

import numpy as np
from scipy.interpolate import BSpline, NdBSpline, make_interp_spline
from scipy.ndimage import distance_transform_edt
from scipy.optimize import least_squares

from contact_chart import chart_nodes
from rotating_chart import contact
from trim_sampling import KERNEL

_grid = getattr(KERNEL,'trim_ruling_grid',None)
if _grid is not None:
    _grid.argtypes = [ctypes.c_size_t]*2+[ctypes.c_void_p]*6
    _grid.restype = None


def homogeneous(points,axis,offset,rotation,g,d):
    """Place the undivided contact, including when a sample has D=0."""
    nu,nt = len(points),len(offset)
    if (points.shape!=(nu,4) or np.shape(axis)!=(3,) or offset.shape!=(nt,3) or
            rotation.shape!=(nt,3,3) or g.shape!=(nu,nt) or d.shape!=(nu,nt)):
        raise ValueError('invalid ruling grid')
    if _grid is None:
        h = d*points[:,3:]
        m = points[:,None,:3]*d[...,None]-g[...,None]*axis
        p = np.einsum('utj,tjk->utk',m,rotation)+h[...,None]*offset
        return np.concatenate([p,h[...,None]],axis=2)
    args = [np.require(a,dtype=np.float64,requirements=['C','A'])
            for a in (points,axis,np.c_[offset,rotation.reshape(nt,9)],g,d)]
    result = np.empty((nu,nt,4))
    _grid(nu,nt,*(a.ctypes.data for a in args),result.ctypes.data)
    return result


def spine(data):
    axis,k,knots,p,w = data
    w = np.asarray(w) if len(w) else np.ones(len(p))
    return BSpline(knots,np.c_[p*w[:,None],w],k)


def cells(axes,ring):
    """Cover the polygon, including horizontal sides and trim vertices."""
    u,t = axes
    if any(min(v)<axis[0] or max(v)>axis[-1] for v,axis in zip(ring.T,axes)):
        raise ValueError('trim outside ruling domain')
    mask = np.zeros((len(u)-1,len(t)-1),bool)
    x,y = ring.T
    for j,(lo,hi) in enumerate(zip(t,t[1:])):
        mid = .5*(lo+hi)
        cuts = np.flatnonzero((y[:-1]>mid)!=(y[1:]>mid))
        v = x[cuts]+(x[cuts+1]-x[cuts])*(mid-y[cuts])/(y[cuts+1]-y[cuts])
        for a,b in np.sort(v).reshape(-1,2):
            mask[max(0,np.searchsorted(u,a)-1):np.searchsorted(u,b,side='right'),j] = True
    i,j = [np.clip(np.searchsorted(b,a)-1,0,len(b)-2) for a,b in zip(ring.T,axes)]
    for l,r,a,b in zip(i,i[1:],j,j[1:]):
        mask[min(l,r):max(l,r)+1,min(a,b):max(a,b)+1] = True
    return mask


def graph(data,params,fields,scale):
    """Build a homogeneous tensor by polynomial interpolation per knot cell."""
    axis,k,knots,_,_ = data
    u,_,t = params.T
    if np.ptp(u)<=0 or np.ptp(t)<=0 or not all(
            f.k==fields[0].k and np.array_equal(f.t,fields[0].t) for f in fields):
        raise ValueError('incompatible ruling parameters')
    # N = (W P' - W' P) × axis. Both G and P D have degree at
    # most 3k-1 longitudinally. Placement doubles the time degree.
    du,dt = 3*k-1,2*fields[0].k
    if min(du,dt)<1 or max(du,dt)>25:
        raise ValueError('unsupported ruling degree')
    def breaks(x,ks,pad):
        lo,hi = min(x)-pad,max(x)+pad
        return np.unique([lo,*[a for a in ks if lo<a<hi],hi])
    # One endpoint coefficient is shared by the two adjacent
    # Bernstein pieces. The normal must be continuous there.
    values,counts = np.unique(knots,return_counts=True)
    if np.any((counts>=k) & (values>min(u)-.003) & (values<max(u)+.003)
              & (values>knots[0]) & (values<knots[-1])):
        raise ValueError('discontinuous source tangent')
    bx = breaks(u,knots,.003)
    bt = breaks(t,fields[0].t,.0001)
    if (du*(len(bx)-1)+1)*(dt*(len(bt)-1)+1)>2000000:
        raise ValueError('ruling grid limit')
    x,kx = chart_nodes(bx,du)
    time,kt = chart_nodes(bt,dt)
    c = spine(data)
    a,b = c(x),c(x,1)
    p,w = a[:,:3],a[:,3:]
    n = np.cross(w*b[:,:3]-b[:,3:]*p,axis)
    offset,rotation,velocity,spin = [f(time) for f in fields]
    d = n@np.cross(spin,axis).T
    g = (n*w)@velocity.T+np.cross(p,n)@spin.T
    values = homogeneous(a,axis,offset,rotation,g,d)
    cu = make_interp_spline(x,values,k=du,t=kx)
    ct = make_interp_spline(time,cu.c.transpose(1,0,2),k=dt,t=kt)
    poles = ct.c.transpose(1,0,2).copy()
    if not np.isfinite(poles).all():
        raise ValueError('nonfinite homogeneous ruling')
    # A pole of the graph in the unused rectangle need not be a
    # pole on the trimmed face. Require a strict Bernstein margin
    # on every occupied cell. OCCT needs positive weights elsewhere.
    axes = bx,bt*scale
    uv = np.c_[u,t*scale]
    active = cells(axes,np.vstack([uv,uv[0]]))
    poles *= np.sign(np.median(poles[::du,::dt,3][:-1,:-1][active]))
    bad = poles[...,3]<=1.e-10*np.max(abs(poles[...,3]))
    unsafe = np.array([[bad[i:i+du+1,j:j+dt+1].any() for j in range(0,len(time)-1,dt)]
                       for i in range(0,len(x)-1,du)])
    if np.any(active & unsafe):
        raise ValueError('ruling pole in trim')
    if bad.any():
        nearest = distance_transform_edt(bad,return_indices=True,return_distances=False)
        poles[bad] = poles[tuple(nearest[:,bad])]
    return NdBSpline((kx,kt*scale),poles,(du,dt)),uv,(axes,unsafe)


def project(net,uv,points,*,limit=1.e-3):
    """Recover near-stationary visits with a local trust-region step."""
    def value(x,nu=None):
        h = net(x)
        if h.shape[1]==3:
            return h if nu is None else net(x,nu=nu)
        p = h[:,:3]/h[:,3:]
        if nu is None:
            return p
        d = net(x,nu=nu)
        return (d[:,:3]-p*d[:,3:])/h[:,3:]
    def jac(y):
        return np.stack([value(y[None],a)[0] for a in [(1,0),(0,1)]],axis=1)
    x = uv.copy()
    errors = np.linalg.norm(value(x)-points,axis=1)
    if not np.all(errors<limit):
        raise ValueError('distant contact station')
    for i in np.flatnonzero(errors>1.e-8):
        sol = least_squares(lambda y:value(y[None])[0]-points[i],x[i],jac,
                            gtol=1.e-14,xtol=1.e-13,ftol=1.e-13,max_nfev=60)
        if (np.linalg.norm(sol.x-uv[i])>.003 or
                any(not k[0]<=v<=k[-1] for k,v in zip(net.t,sol.x))):
            raise ValueError('contact projection left chart')
        x[i] = sol.x
    return x


def targets(wire,traces):
    return np.array([[float(p[k]) for k in 'xyz'] for r in wire
                     for p in traces[int(r['arc'])][::-1 if r['reversed']=='true' else 1]])


def evaluator(data,fields):
    """Source point, normal speed and gradient on a rational extrusion."""
    c,axis = spine(data),data[0]
    def dot(a,b):
        return (a*b).sum(1)
    def evaluate(q):
        u,v,t = q.T
        a,b = c(u),c(u,1)
        r = c(u,2) if c.k>=2 else np.zeros_like(a)
        x = a[:,:3]/a[:,3:]
        p = x+v[:,None]*axis
        y = (b[:,:3]-x*b[:,3:])/a[:,3:]
        h = (r[:,:3]-x*r[:,3:]-2*y*b[:,3:])/a[:,3:]
        n = np.cross(y,axis)
        spin = fields[3](t)
        velocity = fields[2](t)+np.cross(spin,p)
        gu = dot(n,np.cross(spin,y))+dot(np.cross(h,axis),velocity)
        gv = dot(n,np.cross(spin,axis))
        gt = dot(n,fields[2](t,1)+np.cross(fields[3](t,1),p))
        return p,dot(n,velocity),np.c_[gu,gv,gt]
    return evaluate


def junction(first,second,fields,start,axis):
    """Intersect both contact graphs at the fixed neighboring trim coordinate."""
    def point(evaluate,q):
        p,g,j = evaluate(q[None])
        return p[0]@fields[1](q[2])+fields[0](q[2]),g[0]/np.linalg.norm(j)
    def equations(x):
        p,g = point(first,x[:3])
        y,h = point(second,x[3:])
        return np.r_[p-y,g,h,x[3+axis]-start[3+axis]]
    sol = least_squares(equations,start,xtol=1.e-14,ftol=1.e-14,gtol=1.e-14,
                        max_nfev=500,x_scale='jac')
    if not np.all(abs(sol.fun)<1.e-9) or not np.all(abs(sol.x-start)<.001):
        raise ValueError('unresolved ruling junction')
    return sol.x,point(first,sol.x[:3])[0]


def repair(wire,traces,errors,data,get,curves,charts,sampler,ops,plan):
    from fold_panels import station
    sources,fields = get.material
    first = evaluator(data,fields)
    index = 0
    adjusted,revised = {},{}
    for j,row in enumerate(wire):
        a = int(row['arc'])
        index += len(traces[a])
        if errors[index-1]<=1.e-6:
            continue
        nxt = wire[(j+1)%len(wire)]
        b = int(nxt['arc'])
        ends = [(a,row['reversed']=='false',int(row['side'])),
                (b,nxt['reversed']=='true',int(nxt['side']))]
        if traces[a][0]['kind']=='Smooth':
            ends.reverse()
        (i,last,k),(h,end,m) = ends
        if (traces[i][0]['kind']!='Crossing' or traces[h][0]['kind']!='Smooth'
                or frozenset([(i,last),(h,end)]) not in get.two_way):
            raise ValueError('junction needs a two-edge vertex')
        old = traces[i][-1 if last else 0]
        name = old['source'+str(2-k)]
        if name not in get.spline_contacts or traces[h][0]['source'+str(2-m)]!=name:
            raise ValueError('junction needs a common neighboring spline')
        sample = np.array([float(old[c+side]) for side in ('21' if k else '12') for c in 'uvt'])
        _,q = ops.wire_parameters([dict(nxt if h==b else row,side=str(1-m))],traces)
        axes = np.flatnonzero(np.ptp(q[:,:2],axis=0)<1.e-9)
        if len(axes)!=1:
            raise ValueError('junction needs an isoparametric boundary')
        second = contact(sources['face',int(name[5:-1])][1:],q,fields)
        root,xyz = junction(first,second,fields,sample,axes[0])
        if np.linalg.norm(xyz-[float(old[c]) for c in 'xyz'])>.001:
            raise ValueError('large shift of ruling junction')
        vertex = plan.vertex(xyz)
        for arc,at_end,side in ends:
            key = arc,1-side
            if key not in curves or curves[key][0] not in charts or arc in revised:
                raise ValueError('unsupported adjacent chart')
            seq = traces[arc].copy()
            pos = -1 if at_end else 0
            seq[pos] = station(seq[pos],root[:3],root[3:],xyz,side)
            revised[arc] = seq
            sheet,t,uv = curves[key]
            seed = charts[sheet].transform(root[None,3:])[0]
            sol = least_squares(lambda y:sampler.evaluate(sheet,y[None])[0]-xyz,seed,
                                jac=lambda y:ops.surface_derivative(sheet,y)[1],
                                gtol=1.e-14,xtol=1.e-13,ftol=1.e-13)
            if np.linalg.norm(sol.fun)>1.e-7 or np.linalg.norm(sol.x-seed)>.001:
                raise ValueError('junction left neighboring chart')
            uv = uv.copy()
            uv[pos] = sol.x
            adjusted[key] = sheet,t,uv
            plan.ends[arc] = ((arc,False),vertex) if at_end else (vertex,(arc,True))
    return revised,adjusted


def panel(wire,traces,data,get,curves,charts,sampler,ops):
    from branch_surgery import Surgery
    plan = Surgery()
    _,q = ops.wire_parameters(wire,traces)
    net,uv,guard = graph(data,q,get.material[1],get.time_scale)
    points = targets(wire,traces)
    xy = project(net,uv,points)
    p = net(xy)
    error = np.linalg.norm(p[:,:3]/p[:,3:]-points,axis=1)
    changes,local = repair(wire,traces,error,data,get,curves,charts,sampler,ops,plan)
    trial = {**traces,**changes}
    if changes:
        _,q = ops.wire_parameters(wire,trial)
        uv = np.c_[q[:,0],q[:,2]*get.time_scale]
        xy = project(net,uv,targets(wire,trial))
    w = net.c[...,3]
    args = (*net.k,*net.t,net.c[...,:3]/w[...,None],w)
    sheet = ops.surface(*args)
    sampler.register(sheet,*args)
    sub,err = ops.prepare(lambda *_:(sheet,xy,'generator'),wire,trial,True,'atlas')
    local.update(sub)
    return sheet,guard,local,err,changes,plan


def install(wires,traces,get,sampler,ops,edits,prepared,curves,charts):
    """Use the same ruling equation for both visits of a self crossing."""
    sources,_ = get.material
    families = {}
    for i,wire in wires.items():
        label = wire[0]['source']
        if label not in get.extrusions:
            continue
        families.setdefault(label,[]).append((i,wire))
    for name,group in families.items():
        if not any((int(r['arc']),1-int(r['side'])) in curves for _,w in group for r in w):
            continue
        failed = set()
        for i,w in group:
            try:
                ops.prepare(get,w,traces)
            except ValueError:
                failed.update(int(r['arc']) for r in w)
        for i,w in group:
            if not any(int(r['arc']) in failed for r in w):
                continue
            try:
                data = sources['face',int(name[5:-1])][1:]
                sheet,guard,local,err,changes,plan = panel(
                    w,traces,data,get,curves,charts,sampler,ops)
            except (ValueError,ArithmeticError,np.linalg.LinAlgError) as exc:
                print('ruling rejected',name,exc,flush=True)
                continue
            traces.update(changes)
            curves.update(local)
            get.rulings[sheet] = guard
            edits[i] = plan
            prepared.append((w,err))


def smooth(pair,arc,side,get,sampler,ops,*,spacing=.00008):
    """Recover stations on a smooth join from its isoparametric spline edge."""
    sources,fields = get.material
    label = arc[0]['source'+str(2-side)]
    other = pair[1-side][0]
    if label not in get.spline_contacts or other not in get.cap_maps:
        raise ValueError('no spline neighbor')
    q = np.array([[float(p[k+j]) for j in ('21' if side else '12') for k in 'uvt'] for p in arc])
    if np.ptp(q[:,4])>1.e-8:
        raise ValueError('not a constant v boundary')
    ev = contact(sources['face',int(label[5:-1])][1:],q[:,3:],fields)
    name = arc[0]['source'+str(1+side)]
    data = sources['face',int(name[5:-1])][1:]
    axis,curve = data[0],spine(data)
    n = np.maximum(1,np.ceil(abs(np.diff(q[:,3]))/spacing).astype(int))
    if n.sum()>5000 or n.max()==1:
        raise ValueError('unsupported smooth subdivision')
    ids = np.repeat(np.arange(len(n)),n-1)
    weights = (np.arange(len(ids))-np.repeat(np.cumsum(n-1)-n,n-1))/n[ids]
    m = q[ids]+weights[:,None]*(q[ids+1]-q[ids])
    for _ in range(14):
        p,g,j = ev(m[:,3:])
        delta = g/j[:,2]
        m[:,5] -= np.clip(delta,-.01,.01)
        if max(abs(delta))<1.e-12:
            break
    if not np.all(abs(delta)<1.e-9) or not np.all((0<=m[:,5]) & (m[:,5]<=1)):
        raise ValueError('unresolved smooth root')
    p = ev(m[:,3:])[0]
    for _ in range(8):
        a,b = curve(m[:,0]),curve(m[:,0],1)
        x = a[:,:3]/a[:,3:]
        d = (b[:,:3]-x*b[:,3:])/a[:,3:]
        m[:,1] = (p-x)@axis
        e = x+m[:,1,None]*axis-p
        m[:,0] -= (d*e).sum(1)/(d*d).sum(1)
    if not np.all(np.linalg.norm(e,axis=1)<1.e-6):
        raise ValueError('unresolved smooth partner')
    m[:,2] = m[:,5]
    xyz = np.einsum('ij,ijk->ik',p,fields[1](m[:,5]))+fields[0](m[:,5])
    combined = np.insert(q,ids+1,m,axis=0)
    target = np.insert(np.array([[float(p[k]) for k in 'xyz'] for p in arc]),ids+1,xyz,axis=0)
    t = np.r_[0.,np.cumsum(np.linalg.norm(np.diff(target,axis=0),axis=1))]
    out = []
    orig = np.r_[0,np.cumsum(n)]
    for j,(sheet,_,uv) in enumerate(pair):
        if side==j:
            x = combined[:,[0,2]].copy()
            x[:,1] *= get.time_scale
        else:
            x = get.cap_maps[sheet][0](combined[:,3:])
        x[orig] = uv
        err = np.linalg.norm(sampler.evaluate(sheet,x)-target,axis=1)
        for l in np.flatnonzero(err>1.e-8):
            x[l] = least_squares(lambda y:sampler.evaluate(sheet,y[None])[0]-target[l],x[l],
                                  jac=lambda y:ops.surface_derivative(sheet,y)[1],
                                  gtol=1.e-14,xtol=1.e-13,ftol=1.e-13,max_nfev=50).x
        x[orig] = uv
        if not np.all(np.linalg.norm(sampler.evaluate(sheet,x)-target,axis=1)<=1.e-6):
            raise ValueError('smooth station off support')
        out.append((sheet,t,x))
    return out,combined


def section_witness(result, initial, material, arc, side, get, sampler):
    """Check both lifts against the same moving material boundary.

    On a smooth join the two pcurves can drift together. Retain each
    analytical anchor and re-solve contact time at constant material v.
    A failed projection provides no evidence for accepting a section.
    """
    (a,t,x),(b,_,y) = result
    # paired_section only inserts points. Locate its original anchors
    # in order, including repeated visits to a self-intersection.
    raw = np.c_[initial[0][2],initial[1][2]]
    current = np.c_[x,y]
    ids = []
    for i,pt in enumerate(current):
        if np.array_equal(pt,raw[len(ids)]):
            ids.append(i)
            if len(ids)==len(raw):
                break
    if len(ids)!=len(raw) or ids[0]!=0 or ids[-1]!=len(t)-1:
        return False
    u = np.r_[t[0],(t[:-1,None]+np.diff(t)[:,None]*np.arange(1,9)/8).ravel()]
    v = make_interp_spline(t,current,k=min(3,len(t)-1))(u)
    left,right = sampler.evaluate(a,v[:,:2]),sampler.evaluate(b,v[:,2:])
    center = (left+right)/2
    knots = t[ids]
    m = material[:,3:]
    q = np.column_stack([np.interp(u,knots,coord) for coord in m.T])
    label = arc[0]['source'+str(2-side)]
    sources,fields = get.material
    ev = contact(sources['face',int(label[5:-1])][1:],m,fields)

    def root(q):
        for _ in range(6):
            p,g,j = ev(q)
            step = g/j[:,2]
            if np.all(abs(step)<1.e-11):
                return np.einsum('ij,ijk->ik',p,fields[1](q[:,2]))+fields[0](q[:,2])
            q[:,2] -= step
        raise ValueError('no material witness')

    # Project the midpoint of the two lifts. The scalar step along
    # the edge minimizes the sum of both linearized squared residuals.
    # Acceptance checks the two actual residuals separately.
    with np.errstate(divide='raise',invalid='raise',over='raise'):
        for _ in range(7):
            p = root(q)
            e = np.maximum(np.linalg.norm(p-left,axis=1),np.linalg.norm(p-right,axis=1))
            if np.all(e<=.0008):
                return bool(np.all((q>=-1.e-9)&(q<=1.+1.e-9)))
            active = e>.0008
            probe = q[active].copy()
            probe[:,0] += 1.e-9
            d = (root(probe)-p[active])/1.e-9
            q[active,0] += ((center[active]-p[active])*d).sum(1)/(d*d).sum(1)
        return False


def pair(left,right,arc,get,sampler,ops,accept):
    """Use joint material distance where spatial distance stalls."""
    def attempt(l,r,metrics):
        (a,t,x),(b,_,y) = l,r
        for coords in metrics:
            u = t
            if coords is not None:
                u = np.r_[0.,np.cumsum(np.linalg.norm(np.diff(coords,axis=0),axis=1))]
                if u[-1]<=0:
                    continue
                u = u/u[-1]*t[-1]
            if np.all(np.diff(u)>0):
                result = ops.refine((a,u,x),(b,u,y),sampler=sampler,extended=True,wide=True)
                if accept(*result):
                    return result
    raw = np.array([[float(p[k+j]) for j in '12' for k in 'uvt'] for p in arc])
    result = attempt(left,right,[None,np.c_[left[2],right[2]],raw])
    if result is not None or arc[0]['kind']!='Smooth':
        return result
    from paired_section import paired_section
    # A spatial chord can stall at a smooth join. On failure, refine
    # in the common material coordinate, then correct both inverse
    # visits in a transverse section. The fine attempt is still
    # subject to the section solver's original station limit.
    side = int(left[0] not in get.rulings)
    for coarse,spacing in ((True,.00008),(False,.00002)):
        try:
            (l,r),m = smooth((left,right),arc,side,get,sampler,ops,spacing=spacing)
            if coarse:
                result = attempt(l,r,[m,np.c_[l[2],r[2]],None])
                if result is not None:
                    return result
            answer = paired_section(l,r,sampler,ops.surface_derivative)
            if (answer is not None and accept(*answer)
                    and section_witness(answer,(l,r),m,arc,side,get,sampler)):
                return answer
        except (ValueError,ArithmeticError,np.linalg.LinAlgError):
            continue
    return None


def verify(wire,curves,rulings):
    """Bound every final inverse curve by the convex hull of each span."""
    ring = []
    for r in wire:
        sheet,t,xy = curves[int(r['arc']),int(r['side'])]
        if sheet not in rulings:
            return
        axes,unsafe = rulings[sheet]
        c = make_interp_spline(t,xy,k=min(3,len(t)-1))
        spans = np.lib.stride_tricks.sliding_window_view(c.c,c.k+1,axis=0)
        lo,hi = spans.min(2),spans.max(2)
        for j,b in enumerate(axes):
            if np.any(lo[:,j]<b[0]) or np.any(hi[:,j]>b[-1]):
                raise ValueError('inverse curve outside ruling domain')
        for i,j in zip(*np.nonzero(unsafe)):
            if np.any((hi[:,0]>=axes[0][i]) & (lo[:,0]<=axes[0][i+1]) &
                      (hi[:,1]>=axes[1][j]) & (lo[:,1]<=axes[1][j+1])):
                raise ValueError('inverse curve near ruling pole')
        ring.extend(xy[::-1 if r['reversed']=='true' else 1])
    if np.any(cells(axes,np.array([*ring,ring[0]])) & unsafe):
        raise ValueError('ruling pole inside final trim')
