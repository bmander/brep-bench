"""Alternative sections for toroidal and multi-root spline contact. See ContactSections.lean."""
import ctypes

import numpy as np
from scipy.interpolate import make_interp_spline

from contact_chart import chart_nodes
from trim_sampling import KERNEL

_native = getattr(KERNEL, 'trim_polar_section', None)
if _native is not None:
    _native.argtypes = [ctypes.c_size_t]+[ctypes.c_void_p]*3
    _native.restype = None


def section(phi,beta):
    phi,beta = np.broadcast_arrays(phi,beta)
    if _native is not None:
        a,b = (np.require(x,dtype=np.float64,requirements=['C','A']) for x in (phi,beta))
        out = np.empty((*a.shape,5))
        _native(a.size,a.ctypes.data,b.ctypes.data,out.ctypes.data)
        return np.moveaxis(out,-1,0)
    x,y = np.cos(phi),np.sin(phi)
    h = beta*np.sinc(beta*y/np.pi)
    f = -x*h
    k = np.cos(beta*y)
    return np.array([x*k,y*np.hypot(1.,f),f,h,k])


def spans(bounds,centers):
    step = bounds[1]-bounds[0]
    offsets = 2.**-np.arange(1,8)
    points = [c+d*step for c in centers for d in np.r_[0,offsets,-offsets]
              if bounds[0]<c+d*step<bounds[-1]]
    br = np.unique(np.r_[bounds,points])
    br = br[np.r_[np.diff(br)>1.e-9,True]]
    br[0] = bounds[0]
    return br


def polar_chart(data,params,fields):
    (o,z,x),major,minor = data
    basis = np.array([x,np.cross(z,x),z])
    u,v,t = params.T
    seed = np.argmax(abs(v))
    sign = np.sign(v[seed])
    if abs(v[seed])>np.pi/2+1.e-7 or np.min(sign*v)<-1.e-7 or not sign:
        raise ValueError('outside tube quadrant')

    def axial(time):
        omega = fields[3](time)
        a,b,c = np.moveaxis((fields[2](time)+np.cross(omega,o))@basis.T,-1,0)
        p,q,_ = np.moveaxis(omega@basis.T,-1,0)*major
        length = np.hypot(a,b)
        if np.min(length)<1.e-10:
            raise ValueError('undefined azimuth')
        return c/length,(p*b-q*a)/length**2,(p*a+q*b)/length**2,np.arctan2(b,a)

    # In the frame of the transverse velocity, the contact equation is
    # C cos(v) + D sin(sign*v) = 0. Locate D=0 on one regular time branch.
    def evaluate(time,c,s):
        a,b,d,phase = axial(time)
        return sign*(a+b*c+d*s),phase

    def slope(time,c,s):
        return (evaluate(time+1.e-6,c,s)[0]-evaluate(time-1.e-6,c,s)[0])/2.e-6

    theta = np.linspace(-np.pi-.1,np.pi+.1,200)
    c,s = np.cos(theta),np.sin(theta)
    root = np.full_like(c,t[seed])
    for _ in range(10):
        d,_ = evaluate(root,c,s)
        derivative = slope(root,c,s)
        if np.min(abs(derivative))<1.e-8:
            raise ValueError('singular axial time')
        if max(abs(d))<1.e-13:
            break
        root -= d/derivative
        if not np.all((root>-.5)&(root<1.5)):
            raise ValueError('axial root escaped')
    else:
        raise ValueError('unresolved axial root')
    speed = 2*np.sign(derivative[0])
    if not np.all(speed*derivative>0):
        raise ValueError('axial time fold')
    center = make_interp_spline(theta,root,k=9)

    def divided(time,c,s,f):
        d,phase = evaluate(time,c,s)
        small = abs(f)<1.e-6
        ratio = np.divide(d,f,out=np.zeros_like(f),where=~small)
        if np.any(small):
            mid = time[small]-.5*f[small]/speed
            ratio[small] = slope(mid,c[small],s[small])/speed
        return ratio,phase

    theta = u-axial(t)[3]
    c,s = np.cos(theta),np.sin(theta)
    f = speed*(t-center(np.arctan2(s,c)))
    ratio,_ = divided(t,c,s,f)
    if not np.all(ratio>0):
        raise ValueError('multiple axial roots on trim')
    angle = np.arctan2(np.sin(sign*v)*ratio,np.cos(v))
    phi = np.arctan2(s,c*np.sin(angle)-f*np.cos(angle))%(2*np.pi)
    x,y = np.cos(phi),np.sin(phi)
    beta = np.divide(np.arctan2(np.cos(angle)*y,np.sin(angle)),y,
                     out=np.zeros_like(y),where=y!=0)
    if np.any(y==0):
        beta[y==0] = 1/np.tan(angle[y==0])
    # Smoothly limit time extrapolation at the horizontal ends of the
    # ellipse. Keep the whole trim inside the radial interval.
    limit = 1.1*np.pi/2
    if min(beta)<-1.e-8 or max(abs(beta*y))>=limit:
        raise ValueError('ambiguous polar branch')
    need = abs(x*beta)/(limit**12-(beta*y)**12)**(1/12)
    widths = [max(.14,1.05*max(need[x*q>0],default=0.)) for q in (1,-1)]

    def width(a):
        x = np.cos(a)
        return limit/(np.sin(a)**12+(x/np.where(x>0,*widths))**12)**(1/12)

    radial = np.maximum(beta,0)/width(phi)
    uv = np.c_[phi,radial]
    # Place additional knots at either side of a near-zero divided
    # difference, where the tube direction can change very quickly.
    ids = [np.argmin(np.where(y*q>0,ratio,np.inf)) for q in (1,-1)]
    ids = [i for i in ids if ratio[i]<.2]

    def evaluate_grid(a,b):
        c,s,f,h,kappa = section(a,width(a)*b)
        theta = np.arctan2(s,c)
        time = center(theta)+f/speed
        if not np.all((time>-.5)&(time<1.5)):
            raise ValueError('excessive chart extension')
        ratio,phase = divided(time,c,s,f)
        ca,sa = h*ratio,sign*kappa
        norm = np.hypot(ca,sa)
        if not np.all(norm>1.e-9):
            raise ValueError('singular tube normal')
        radius = major+minor*ca/norm
        u = theta+phase
        p = o+np.stack([radius*np.cos(u),radius*np.sin(u),minor*sa/norm],-1)@basis
        world = np.einsum('...j,...jk->...k',p,fields[1](time))+fields[0](time)
        return world

    # Preserve the original grading around a small divided difference.
    # Elsewhere insert spans only where the analytical section needs them.
    base = [np.linspace(0,2*np.pi,129),np.linspace(0,1,25)]
    marks = [phi[ids],radial[ids]]
    full = [spans(x,z) for x,z in zip(base,marks)]
    axes = [np.union1d(x[::4],np.setdiff1d(y,x)) for x,y in zip(base,full)]
    return polar_net(evaluate_grid,uv,axes,full),uv


def polar_net(evaluate_grid,uv,axes,full):
    """Test the analytic polar map between the interpolation sites.

    The angular and radial checks each hold the other parameter at
    interpolation nodes. Check the tensor product separately on a
    staggered grid and along the actual trim, including both seam ends.
    """
    from scipy.interpolate import BSpline, NdBSpline
    k = 10
    def fit(axes):
        (a,ka),(b,kb) = [chart_nodes(x,k) for x in axes]
        world = evaluate_grid(a[:,None],b)
        if not np.all(np.isfinite(world)) or np.max(abs(world[0]-world[-1]))>1.e-8:
            raise ValueError('nonperiodic polar sheet')
        world[-1] = world[0]
        ca = make_interp_spline(a,world,k=k,t=ka)
        cb = make_interp_spline(b,ca.c.transpose(1,0,2),k=k,t=kb)
        return a,b,ca,cb,(k,k,ka,kb,cb.c.transpose(1,0,2),[])

    def probes(axis):
        return (axis[:-1,None]+np.outer(np.diff(axis),[.17,.43,.71,.94])).ravel()

    def failures(delta):
        e = np.linalg.norm(delta,axis=-1).reshape(-1,4,delta.shape[1])
        return ~np.all(e <= 5.e-8,axis=(1,2))

    def split(x,bad):
        return np.sort(np.r_[x,(x[:-1][bad]+x[1:][bad])/2])

    for _ in range(6):
        if np.prod(list(map(len,axes))) >= np.prod(list(map(len,full))):
            break
        a,b,ca,cb,net = fit(axes)
        x,y = map(probes,axes)
        u = failures(ca(x)-evaluate_grid(x[:,None],b))
        # cb returns control rows in the angular basis. Evaluate
        # them at a before comparing positions on the radial lines.
        along = BSpline(ca.t,cb(y).transpose(1,0,2),k)(a)
        v = failures((along-evaluate_grid(a[:,None],y)).transpose(1,0,2))
        if u.any() or v.any():
            axes = [split(axes[0],u),split(axes[1],v)]
            continue
        spline = NdBSpline(net[2:4],net[4],net[:2])
        sites = np.vstack([uv,np.stack(np.meshgrid(x,y),axis=-1).reshape(-1,2)])
        error = spline(sites)-evaluate_grid(*sites.T)
        if np.all(np.linalg.norm(error,axis=1)<=1.e-7):
            return net
        break
    return fit(full)[-1]


def signed_times(body,normal,moment,times,orientation):
    """Retry unconverged nodes and roots on the wrong time branch only."""
    result = np.full(len(normal),np.nan)
    for seed in np.linspace(min(times),max(times),6):
        todo = np.flatnonzero(np.isnan(result))
        if not len(todo):
            break
        t = np.full(len(todo),seed,dtype=float)
        for _ in range(18):
            n,m = normal[todo],moment[todo]

            def contact(twist):
                return np.sum(n*twist[:,:3]+m*twist[:,3:],axis=1)

            twist,rate = body.sample(t)
            derivative = contact(rate)
            delta = np.divide(contact(twist),derivative,out=np.full(len(todo),np.inf),
                              where=derivative!=0)
            ok = (orientation*derivative>0)&(abs(delta)<1.e-13)&(t>=-.15)&(t<=1.15)
            result[todo[ok]] = t[ok]
            retry = np.isfinite(delta)&(abs(delta)>=1.e-13)
            if not np.any(retry):
                break
            todo = todo[retry]
            t = t[retry]-np.clip(delta[retry],-.03,.03)
    return result if np.all(np.isfinite(result)) else None
