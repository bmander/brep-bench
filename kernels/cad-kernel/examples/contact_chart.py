"""Regular projections of spline contacts for STEP exchange."""
import numpy as np
from chart_sampling import Motion
from scipy.interpolate import BSpline, make_interp_spline


def profile(data, params):
    du, dv, ku, kv, poles, weights = data
    if dv==3 and not len(weights):
        return BSpline(ku,np.asarray(poles),du)
    if dv != 2 or len(kv) != 6:
        return None
    p = np.asarray(poles)
    w = np.asarray(weights) if len(weights) else np.ones(p.shape[:-1])
    c = BSpline(ku, np.concatenate([p*w[..., None], w[..., None]], axis=-1), du)
    # A station at a multiple knot can be a few ulps into the other
    # span. Use the derivative on the side where the panel lies. A small
    # extrapolation for exchange must use that same polynomial.
    for right,u in enumerate((params[:,0].min(), params[:,0].max())):
        near = np.unique([x for x in ku if abs(x-u)<1.e-7 and ku.count(x)==du])
        if len(near) != 1:
            continue
        knot = near[0]
        c = c.insert_knot(knot)
        i = np.searchsorted(c.t, knot)
        if right:
            c = BSpline(c.t[:i+du+1], c.c[:i], du)
        else:
            c = BSpline(c.t[i:], c.c[i:], du)
    return c


def polynomial_profile(c,u,kv,fields,size):
    # At fixed longitudinal coordinates the spline basis in v
    # is shared by position and its longitudinal derivative. The
    # contact normal differentiates by the product rule.
    motion = Motion(fields)
    h,hu = c(u),c(u,1)
    basis = BSpline(kv,np.eye(h.shape[1]),len(kv)-h.shape[1]-1)

    def dot(x,y):
        return (x*y).sum(-1)

    def evaluate(v,t):
        def mix(row, poles):
            return np.einsum('ijk,ikl->ijl', row, poles)
        value, first = basis(v), basis(v, 1)
        p,b = mix(value,h),mix(first,h)
        a,ab = mix(value,hu),mix(first,hu)
        n = np.cross(a,b)
        dn = np.cross(ab,b)+np.cross(a,mix(basis(v,2),h))
        twist, rate = motion.sample(t)
        w,wr = twist[..., :3], twist[..., 3:]
        speed = w+np.cross(wr,p)
        gt = dot(n,rate[..., :3]+np.cross(rate[..., 3:],p))
        gv = dot(dn,speed)+dot(n,np.cross(wr,b))
        return p,dot(n,speed),gv*size[1],gt*size[2]
    return evaluate


def equations(c, u, kv, fields, size):
    if c.c.shape[-1]==3:
        return polynomial_profile(c,u,kv,fields,size)
    # Precompute the coefficients in the profile parameter. For
    # homogeneous position (H,W), a scaled normal is
    # W Hu x Hv + Wu Hv x H + Wv H x Hu. The moving part of the
    # contact equation is a dot product with the body twist.
    def power(h):
        a,b,d = h.transpose(1,0,2)
        return np.array([a, 2*(b-a), a-2*b+d])

    def derivative(p):
        return p[1:]*np.arange(1,len(p))[:,None,None]

    def cross(x,y):
        out = np.zeros((len(x)+len(y)-1, len(u), 3))
        for i,a in enumerate(x):
            for j,b in enumerate(y):
                out[i+j] += np.cross(a[:,:3],b[:,:3])
        return out

    def weight(x,y):
        out = np.zeros((len(x)+len(y)-1, len(u), 3))
        for i,a in enumerate(x):
            for j,b in enumerate(y):
                out[i+j] += a*b[:,3:]
        return out

    h = power(c(u))
    a,b = power(c(u,1)),derivative(h)
    n = weight(cross(a,b),h) + weight(cross(h,a),b) + weight(cross(b,h),a)
    line = np.concatenate([weight(n,h), cross(h,n)],axis=-1)
    span = kv[-1]-kv[0]
    dl = derivative(line)/span
    motion = Motion(fields)

    def evaluate(v,t):
        def value(p):
            return np.polynomial.polynomial.polyval(
                ((v-kv[0])/span)[...,None], p[:,:,None], tensor=False)
        def dot(x,y):
            return np.sum(x*y,axis=-1)
        pos, r = value(h),value(line)
        w, rate = motion.sample(t)
        return (pos[...,:3]/pos[...,3:], dot(r,w), dot(value(dl),w)*size[1],
                dot(r,rate)*size[2])
    return evaluate


def strip(u,s,spans=4,monotone=True):
    # An enclosing rectangle with straight sides can include a fold
    # outside the panel. Bound the projected trim by two cubic splines.
    # Maximizing the sum of the lower control values (and minimizing
    # the upper ones) keeps the padding small. Only their role as a
    # coordinate change matters. No 3D geometry is fitted here.
    from scipy.optimize import linprog

    knots = np.r_[np.zeros(3),np.linspace(0,1,spans+1),np.ones(3)]
    basis = BSpline(knots,np.eye(spans+3),3)
    mat = basis(u)
    def bound(sign):
        y = sign*s
        result = linprog(-np.ones(spans+3),mat,y-.0005,
                         bounds=(y.min()-.001,y.max()-.0005))
        return sign*result.x if result.success else None
    lower,upper = bound(1),bound(-1)
    if lower is None or upper is None:
        return None
    if spans>4 and monotone:
        # Sparse constraints on a narrow branch can make the two
        # bounding splines oscillate between trim stations. Use a
        # monotone minorant on the widening side, preserving all
        # inequalities and keeping the other side straight.
        lower = np.minimum.accumulate(np.minimum(lower,s.max()-.125))
        upper[:] = s.max()+.005
    # Check positivity on the complete interval, including the
    # extrema of each cubic, before dividing by the strip width.
    from scipy.interpolate import PPoly
    width = BSpline(knots,upper-lower,3)
    roots = PPoly.from_spline(width).derivative().roots(extrapolate=False)
    if width(np.r_[knots,roots[np.isfinite(roots)]]).min()<=0:
        return None
    return BSpline(knots,lower,3),width


def longitudinal_grid(c, kv, us, z0, zs, k, origin, size, slope, fit, solve, fields, params, s):
    """Solve regular straight oblique charts directly on a lower-order basis."""
    from scipy.interpolate import NdBSpline
    from moving_projection import distance
    breaks = np.unique(us)
    if len(breaks)<96:
        return None
    knots,counts = np.unique(c.t,return_counts=True)
    creases = knots[counts>=c.k]

    def world(u,y):
        uu = (u[:,None]-origin[0])/size[0]
        sol = solve(u,y+slope*uu,fit[0]+fit[1]*uu+fit[2]*y)
        if sol is None:
            raise ValueError('contact fold')
        p,t = sol
        return np.einsum('uvj,uvjk->uvk',p,fields[1](t))+fields[0](t)

    # Check every source knot and midspan on transverse lines between
    # interpolation nodes. Include the two transverse boundaries.
    x = np.sort(np.r_[breaks,.5*(breaks[1:]+breaks[:-1])])
    b = np.unique(zs)
    y = np.r_[b,(b[:-1,None]+np.diff(b)[:,None]*np.array([.17,.45,.71,.97])).ravel()]
    probe = world(x,y)
    uv = np.c_[params[:,0],s]
    h = c(params[:,0])
    t = params[:,2]
    v = (params[:,1:2]-kv[0])/(kv[-1]-kv[0])
    g = (1-v)**2*h[:,0]+2*v*(1-v)*h[:,1]+v**2*h[:,2]
    target = np.einsum('ij,ijk->ik',g[:,:3]/g[:,3:],fields[1](t))+fields[0](t)

    # A simple knot of a cubic source admits matching first contact
    # derivatives on a regular branch (ContactJet.lean). The quintic
    # Greville interpolant proposes higher continuity. Preserve C0
    # breaks and check positions independently before accepting it.
    order = 5
    repeat = np.where(np.isin(breaks,creases),order,1)
    repeat[[0,-1]] = order+1
    ku = np.repeat(breaks,repeat)
    u = np.lib.stride_tricks.sliding_window_view(ku[1:-1],order).mean(axis=1)
    u[[0,-1]] = breaks[[0,-1]]
    p = world(u,z0)
    cu = make_interp_spline(u,p,k=order,t=ku)
    cz = make_interp_spline(z0,cu.c.transpose(1,0,2),k=k,t=zs)
    approx = BSpline(ku,cz(y).transpose(1,0,2),order)(x)
    err = np.max(np.linalg.norm(approx-probe,axis=-1))
    if not err < .00075:
        return None
    poles = cz.c.transpose(1,0,2)
    net = NdBSpline((ku,zs),poles,(order,k))
    gap,raw = distance(net,uv,target)
    if np.max(gap)<2.e-7 and np.max(raw)<.00019:
        return order,k,ku,zs,poles,[]
    return None


def project(c, params, fields, dense, kv, origin, size, angle, shear, curved, spans=4, *, recover=False):
    a,b = np.sin(angle),np.cos(angle)
    x = (params-origin)/size
    s = b*x[:,1]-a*x[:,2]
    if curved:
        band = strip(x[:,0],s,spans,monotone=c.c.shape[-1]!=3)
        if band is None:
            return None
        lower,width = band
        s = (s-lower(x[:,0]))/width(x[:,0])
    else:
        slope = shear*np.linalg.lstsq(np.c_[np.ones(len(s)),x[:,0]],s,rcond=None)[0][1]
        s -= slope*x[:,0]
    d = a*x[:,1]+b*x[:,2]
    k,ns = (10,8) if dense else (8,5)

    if curved:
        k,ns = (10,14) if dense else (9,10)

    if spans>4:
        k,ns = (10,15) if dense else (9,12)

    # Internal knots of a cubic profile cross oblique chart lines.
    # Refine both coordinates to resolve changes in the derivative
    # of the normal. Preserve every longitudinal break exactly.
    cubic = c.c.shape[-1]==3
    if cubic:
        k,ns = 10,60

    def nodes(lo,hi,interior):
        br = np.unique([lo,*[v for v in interior if lo+1.e-9<v<hi-1.e-9],hi])
        knots = np.r_[lo,np.repeat(br,k),hi]
        g = .5-.5*np.cos(np.arange(1,k+1)*np.pi/k)
        z = br[:-1,None]+np.outer(np.diff(br),g)
        z[:,-1] = br[1:]
        return np.r_[lo,z.ravel()],knots

    # Pad the exchange chart to permit local projection of inherited
    # station discrepancies. The trim remains on the original circuit.
    pad = 1.e-5
    ui = c.t[c.k+1:-c.k-1]
    if len(ui)<6 or cubic:
        # Subdivide the actual knot spans. A uniform partition over the
        # complete range can introduce near-duplicate interior knots,
        # which become identical when STEP rounds their coordinates.
        lo,hi = min(params[:,0]),max(params[:,0])
        breaks = np.unique([lo,*[v for v in ui if lo+1.e-8<v<hi-1.e-8],hi])
        subdivisions = 38 if cubic else 8
        ui = np.concatenate([np.linspace(l,r,int(np.ceil(subdivisions*(r-l)/(hi-lo)))+1)
                             for l,r in zip(breaks,breaks[1:])])
    if curved:
        extra = origin[0]+size[0]*lower.t[4:-4]
        if spans>4 and not cubic:
            # A constant portion of the coordinate map adds no knots.
            # Resolve large changes in strip width along the profile.
            ends = np.unique(lower.t)
            delta = abs(np.diff(width(ends)))
            extra = np.unique(np.concatenate([
                np.linspace(l,r,2+int(np.ceil(change*50)))
                for l,r,change in zip(ends,ends[1:],delta) if change>1.e-12
            ] or [np.empty(0)]))
            extra = origin[0]+size[0]*extra[(extra>0)&(extra<1)]
        ui = np.r_[ui,[q for q in extra if np.all(abs(ui-q)>1.e-8)]]
    u,us = nodes(min(params[:,0])-pad,max(params[:,0])+pad,ui)
    lo,hi = min(s)-pad,max(s)+pad
    interior = np.linspace(lo,hi,ns+1)
    if curved and not cubic:
        interior = lo+(hi-lo)*(.5-.5*np.cos(np.linspace(0,np.pi,ns+1)))
    if spans>4:
        # The determinant can turn quickly at a narrow strip end.
        extra = (hi-lo)*np.array([.003,.008,.035])
        interior = np.r_[interior,lo+extra,hi-extra]
    z0,zs = nodes(lo,hi,interior)
    uu = (u[:,None]-origin[0])/size[0]
    if curved:
        from scipy.spatial import cKDTree
        if width(uu).min()<=0:
            return None
        z = lower(uu)+width(uu)*z0
        # Use the closest known visit solely as a Newton start.
        stations = np.stack(np.broadcast_arrays(uu,z0),axis=-1)
        r = d[cKDTree(np.c_[x[:,0],s]).query(stations)[1]]
    else:
        z = z0+slope*uu
        fit = np.linalg.lstsq(np.c_[np.ones(len(s)),x[:,0],s],d,rcond=None)[0]
        r = fit[0]+fit[1]*uu+fit[2]*z0
    def solve(u,z,r):
        evaluate = equations(c,u,kv,fields,size)
        for _ in range(18):
            v = origin[1]+(b*z+a*r)*size[1]
            t = origin[2]+(-a*z+b*r)*size[2]
            p,g,gv,gt = evaluate(v,t)
            pivot = a*gv+b*gt
            if np.any(pivot==0):
                return None
            step = g/pivot
            if abs(step).max()<1.e-10:
                if np.all(pivot>0) and np.isfinite(p).all():
                    return p,t
                return None
            r = r-np.clip(step,-.3,.3)
        return None

    # Every break point must pass the same root and sign checks.
    # Reject a failed projection before solving all interior nodes.
    if solve(u[::k],z[::k,::k],r[::k,::k]) is None:
        return None
    direct = None
    if not curved and c.k==3 and c.c.shape[1:]==(3,4):
        try:
            direct = longitudinal_grid(c,kv,us,z0,zs,k,origin,size,slope,fit,solve,fields,params,s)
        except (ValueError,ArithmeticError,np.linalg.LinAlgError):
            pass
    if direct is not None:
        result = direct,np.c_[params[:,0],s]
    else:
        solution = solve(u,z,r)
        if solution is None:
            return None
        p,t = solution
        world = np.einsum('uvj,uvjk->uvk',p,fields[1](t))+fields[0](t)
        cu = make_interp_spline(u,world,k=k,t=us)
        cz = make_interp_spline(z0,cu.c.transpose(1,0,2),k=k,t=zs)
        result = (k,k,us,zs,cz.c.transpose(1,0,2),[]),np.c_[params[:,0],s]
    if spans<=4 and not recover:
        return result

    def transform(q):
        x = (q-origin)/size
        r = b*x[:,1]-a*x[:,2]
        if curved:
            r = (r-lower(x[:,0]))/width(x[:,0])
        else:
            r -= slope*x[:,0]
        return np.c_[q[:,0],r]

    def cap(q):
        # At fixed u and endpoint time, recover the contact on the
        # actual material profile before changing its coordinates.
        evaluate = equations(c,q[:,0],kv,fields,size)
        v = q[:,1:2].copy()
        for _ in range(12):
            _,g,gv,_ = evaluate(v,q[:,2:])
            if np.any(gv==0):
                return None
            delta = size[1]*g/gv
            v -= delta
            if abs(delta).max()<1.e-11:
                return np.c_[q[:,0],v,q[:,2]]
        return None

    subdivisions = max(spans,32) if recover else spans
    mapping = transform,cap,size[0]/(subdivisions*k)
    return (*result,mapping,'cap') if spans<=4 else (*result,mapping)


def oblique(data, params, fields, dense, *, recover=False):
    c = profile(data, params)
    if c is None:
        return None
    kv = data[3]
    origin = params.min(0)
    size = np.ptp(params, axis=0)
    if size.min()<=0:
        return None
    # Center the profile/time gradients in an open half circle.
    # obliqueContact in ContactDegree.lean identifies the projection
    # pivot. Check the sign again at every interpolation node.
    gradient = equations(c, params[:,0], kv, fields, size)
    _,_,gv,gt = gradient(params[:,1:2],params[:,2:])
    phi = np.sort(np.arctan2(gv,gt).ravel())
    gap = np.diff(np.r_[phi,phi[0]+2*np.pi])
    if gap.max()<=np.pi:
        return None
    angle = phi[gap.argmax()]+gap.max()/2+np.pi
    # A shear in the longitudinal coordinate can remove corners of
    # the enclosing rectangle that cross a fold outside the trim.
    # If necessary rotate within the admissible angular interval.
    directions = [(0,1.,False),(-.2,0.,False),(.2,0.,False),(0,0.,False),
                  (.2,0.,True),(0.,0.,True),(-.2,0.,True)]
    if c.c.shape[-1]==3:
        directions = [(.1,0.,True),(0.,0.,True),(-.1,0.,True)]
    for addition,shear,curved in directions:
        direction = angle+addition*(gap.max()-np.pi)
        chart = project(c,params,fields,dense,kv,origin,size,direction,shear,curved,recover=recover)
        if chart is not None:
            return chart
    if c.c.shape[-1]==3:
        # A multispan cubic can turn on both sides of the strip.
        # Give each bound independent degrees of freedom before
        # giving up on the central transverse direction.
        return project(c,params,fields,dense,kv,origin,size,angle,0.,True,8,recover=recover)
    # For a profile with a short transition between narrow and
    # wide portions, allow a strip break per source knot.
    spans = len(np.unique(data[2]))
    if spans>4:
        return project(c,params,fields,dense,kv,origin,size,
                       angle+.2*(gap.max()-np.pi),0.,True,spans)
    return None


def material_solver(data,fields):
    """Solve the contact equation for one of the two source coordinates."""
    from scipy.interpolate import NdBSpline
    du,dv,ku,kv,poles,weights = data
    p = np.asarray(poles)
    w = np.asarray(weights) if len(weights) else np.ones(p.shape[:-1])
    net = NdBSpline((ku,kv),np.concatenate([p*w[...,None],w[...,None]],axis=-1),(du,dv))

    def solve(axis,x,t,guess,tol=2.e-12):
        x,t,guess = np.broadcast_arrays(x,t,guess)
        uv = np.empty(x.shape+(2,))
        uv[...,axis] = guess
        uv[...,1-axis] = x
        vel,omega = fields[2](t),fields[3](t)
        for _ in range(18):
            q = net(uv)
            if np.any(q[...,3]<=0):
                return None
            p = q[...,:3]/q[...,3:]
            def project(d):
                return d[...,:3]-p*d[...,3:]
            hu,hv = net(uv,nu=(1,0)),net(uv,nu=(0,1))
            a,b = project(hu),project(hv)
            n = np.cross(a,b)
            dx = (b if axis else a)/q[...,3:]
            da = project(net(uv,nu=(2-axis,axis)))-dx*hu[...,3:]
            db = project(net(uv,nu=(1-axis,1+axis)))-dx*hv[...,3:]
            speed = vel+np.cross(omega,p)
            dn = np.cross(da,b)+np.cross(a,db)
            def dot(a,b):
                return (a*b).sum(-1)
            dg = dot(dn,speed)+dot(n,np.cross(omega,dx))
            if np.any(dg==0):
                return None
            step = dot(n,speed)/dg
            if not np.isfinite(step).all():
                return None
            if np.max(abs(step))<tol:
                if dg.min()<0<dg.max():
                    return None
                return uv[...,axis],p
            uv[...,axis] -= np.clip(step,-.05,.05)
        return None
    return solve


def chart_nodes(br,k):
    f = .5-.5*np.cos(np.arange(1,k+1)*np.pi/k)
    z = br[:-1,None]+np.outer(np.diff(br),f)
    z[:,-1] = br[1:]
    return np.r_[br[0],z.ravel()],np.r_[br[0],np.repeat(br,k),br[-1]]

def inverse_chart(data,params,fields,dense):
    """Keep a moving source knot on one isoparameter of an inverse graph."""
    du,dv,ku,kv = data[:4]
    if min(du,dv)<2 or np.ptp(params,axis=0).min()<=0:
        return None
    u,v,t = params.T
    def interior(knots,x):
        return [q for q in np.unique(knots) if min(x)<q<max(x)]
    # A moving landmark on the solved coordinate and a fixed one on
    # the free coordinate define an affine change of chart at each
    # time. Respect both source breaks during interpolation.
    uk,vk = interior(ku,u),interior(kv,v)
    if len(uk)!=1 or len(vk)!=1:
        return None
    pivot,fixed = uk[0],vk[0]
    solve = material_solver(data,fields)
    seed = v[abs(u-pivot).argmin()]
    k = 10 if dense else 8
    y,ys = chart_nodes(np.linspace(min(t)-1.e-8,max(t)+1.e-8,5),k)
    roots = solve(1,pivot,np.r_[t,y],seed)
    if roots is None:
        return None
    landmarks = roots[0]
    width = fixed-landmarks
    if width.min()<=0<=width.max():
        return None
    s = (v-landmarks[:len(t)])/width[:len(t)]
    if min(s)>=0 or max(s)<=1:
        return None
    z,zs = chart_nodes(np.r_[min(s)-1.e-6,np.linspace(0.,1.,8),max(s)+1.e-6],k)
    free = landmarks[len(t):]+z[:,None]*width[len(t):]
    fit = np.linalg.lstsq(np.c_[s,t,np.ones(len(t))],u,rcond=None)[0]
    result = solve(0,free,y,fit[0]*z[:,None]+fit[1]*y+fit[2])
    if result is None:
        return None
    r,p = result
    if (abs(r[k]-pivot).max()>1.e-9 or
            np.any((r-pivot)*z[:,None]*np.sign(r[-1,0]-pivot)<-1.e-10)):
        return None
    world = np.einsum('uvj,vjk->uvk',p,fields[1](y))+fields[0](y)
    cu = make_interp_spline(z,world,k=k,t=zs)
    cv = make_interp_spline(y,cu.c.transpose(1,0,2),k=k,t=ys)
    return (k,k,zs,ys,cv.c.transpose(1,0,2),[]),np.c_[s,t]


def cap_chart(data,params,fields,dense,*,adaptive=False):
    """Use distance in time from the endpoint on an inverse contact graph."""
    from scipy.optimize import linprog
    from scipy.spatial import cKDTree
    u,v,t = params.T
    size = np.ptp(params,axis=0)
    if min(data[:2])<2 or size.min()<=0:
        return None
    if abs(max(t)-fields[0].t[-1])<1.e-9:
        sign,offset = -1,max(t)
    elif abs(min(t)-fields[0].t[0])<1.e-9:
        sign,offset = 1,min(t)
    else:
        return None
    if dense:
        # Stay on the polynomial piece containing the trim. The
        # interpolation rectangle can extend across a C1 knot.
        du,dv,ku,kv,p,w=data
        if not len(w):
            c=BSpline(ku,np.array(p),du)
            a=ku[max(0,np.searchsorted(ku,min(u))-1)]
            b=ku[min(len(ku)-1,np.searchsorted(ku,max(u),side="right"))]
            for val in (a,b):
                m=int(du+1-np.count_nonzero(c.t==val))
                if m>0:
                    c=c.insert_knot(val,m)
            l,r=np.searchsorted(c.t,a),np.searchsorted(c.t,b,side="right")
            data=du,dv,c.t[l:r],kv,c.c[l:r-du-1],w
    solve = material_solver(data,fields)
    if solve(0,v,t,u,tol=5.e-11) is None:
        return None

    # Minimize the extension of the strip past the actual contact
    # circuit, then take a monotone majorant. This keeps the cap
    # straight and avoids artificial turns between sparse stations.
    n = 6
    knots = min(v)+size[1]*np.r_[np.zeros(3),np.linspace(0,1,n+1),np.ones(3)]
    basis = BSpline(knots,np.eye(n+3),3)
    depth = sign*(t-offset)
    floor = size[2]*.0007
    result = linprog(np.ones(n+3),-basis(v),-depth-floor,bounds=(floor,size[2]+2*floor))
    if not result.success:
        return None
    co = result.x
    width = BSpline(knots,min((np.maximum.accumulate(co),
                               np.maximum.accumulate(co[::-1])[::-1]),key=np.sum),3)
    s = depth/width(v)
    if adaptive:
        # Keep the cap straight while bisecting only those cells
        # that miss the independent interior or trim probes.
        from rotating_chart import _inverse_strip, _adaptive
        near = cKDTree(params[:,1:]/size[1:])

        def eval_contact(r,q):
            z = min(v)+size[1]*r
            time = offset+sign*q*width(z)
            guess = u[near.query(np.c_[z,time]/size[1:])[1]]
            root = solve(0,z,time,guess,tol=5.e-11)
            if root is None:
                return None
            return np.einsum('ij,ijk->ik',root[1],fields[1](time))+fields[0](time)

        uv = np.c_[(v-min(v))/size[1],_inverse_strip(s)]
        target = eval_contact(uv[:,0],s)
        if target is None:
            return None
        fit = _adaptive(eval_contact,np.linspace(-.000001,1.000001,19),
                        np.linspace(-.0001,1.,8),uv,target,8,True)
        if fit is None:
            return None
        return fit,uv
    k = 8
    nv,nt = (36,12) if dense else (18,7)
    y,ys = chart_nodes(np.linspace(-.0001,1.,nt+1),k)
    breaks = np.linspace(min(v),max(v),nv+1)
    breaks[0] -= 1.e-6
    breaks[-1] += 1.e-6
    z,zs = chart_nodes(breaks,k)
    if width(z).min()<=0:
        return None
    time = offset+sign*y*width(z[:,None])
    target = np.stack(np.broadcast_arrays(z[:,None],time),axis=-1)/size[1:]
    nearest = cKDTree(params[:,1:]/size[1:]).query(target)[1]
    solution = solve(0,z[:,None],time,u[nearest],tol=5.e-11)
    if solution is None:
        return None
    _,p = solution
    world = np.einsum('uvj,uvjk->uvk',p,fields[1](time))+fields[0](time)
    cu = make_interp_spline(z,world,k=k,t=zs)
    cv = make_interp_spline(y,cu.c.transpose(1,0,2),k=k,t=ys)
    return (k,k,zs,ys,cv.c.transpose(1,0,2),[]),np.c_[v,s]
