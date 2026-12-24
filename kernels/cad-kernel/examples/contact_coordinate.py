"""Trim-weighted contact coordinates for polynomial STEP surfaces."""
import ctypes as ct
import numpy as np
from pole_transfer import read_poles
from scipy.sparse import csr_matrix
from scipy.linalg import solveh_banded

import exchange_spline as fit


def coordinate(t,k,p,hits):
    """One-sided contact jets, weighted by active transverse support."""
    x=np.ascontiguousarray(np.unique(t),dtype=np.float64)
    if len(x)<3:
        return x
    op=fit.basis(t,k,x,k)
    left=(op[k::k+1]-op[k-1::k+1])[:-1]
    right=(op[1::k+1]-op[::k+1])[1:]
    a=left@p.reshape(len(p),-1)/np.diff(x)[:-1,None]
    b=right@p.reshape(len(p),-1)/np.diff(x)[1:,None]
    shared=(hits[1:-1:2]&hits[2::2]).repeat(3,axis=1)
    a*=shared
    b*=shared
    def dot(u,v):
        return np.einsum('ij,ij->i',u,v)
    moments=np.stack([dot(a,a),dot(a,b),dot(b,b)],axis=1)
    fn=fit.KERNEL.trim_contact_coordinate
    fn.argtypes=[ct.c_size_t]+[ct.c_void_p]*3
    fn.restype=ct.c_bool
    y=np.empty_like(x)
    if not fn(len(x),x.ctypes.data,moments.ctypes.data,y.ctypes.data):
        raise ValueError('invalid contact metric')
    if abs(y-x).max()<1.e-12*(x[-1]-x[0]):
        return x
    return y


def directional(t,k,p,mask,rim,transverse,eps,seam,warp=True,degree=None):
    """Fit the pulled-back basis in the original half-span coordinates."""
    x=np.unique(t)
    d=k if degree is None else degree
    def touched(m):
        return (csr_matrix(m.astype(bool))@csr_matrix(transverse)).toarray()
    hits=touched(mask)
    fixed=touched(rim)
    y=coordinate(t,k,p,hits) if warp else x
    old=fit.basis(t,k,fit.split(t),k)
    full=(old@p.reshape(len(p),-1)).reshape(old.shape[0],p.shape[1],3)
    # A single fit for each distinct set of active half-spans.
    groups,idx=np.unique(hits.T,axis=0,return_inverse=True)
    data=[]
    for i,valid in enumerate(groups):
        if not valid.any():
            continue
        j=np.flatnonzero(idx==i)
        rows=np.flatnonzero(valid.repeat(k+1))
        v=full[rows[:,None],j].reshape(len(rows),-1)
        data.append((valid,j,rows,v,fixed[valid][:,j]))
    c=np.ones(len(x),int)
    c[[0,-1]]=d+1
    for step in range(d+2):
        nt=np.repeat(y,c)
        if len(nt)-d>=len(t)-k:
            return t,p,x,k
        a=fit.basis(nt,d,fit.split(y),k)
        sol=np.zeros((a.shape[1],p.shape[1],3))
        bad=np.zeros(len(hits),bool)
        for valid,j,rows,v,protected in data:
            m=a[rows]
            mat=m.T@m
            mat.setdiag(mat.diagonal()+1.e-14)
            bands=np.zeros((d+1,mat.shape[0]))
            for r in range(d+1):
                bands[r,:mat.shape[0]-r]=mat.diagonal(r)
            q=solveh_banded(bands,m.T@v,lower=True)
            sol[:,j]=q.reshape(len(q),len(j),3)
            diff=abs(m@q-v).reshape(-1,k+1,len(j),3).max((1,3))
            bad[valid]|=((diff>eps)|((diff>seam)&protected)).any(1)
        bad=bad.reshape(-1,2).any(1)
        if not bad.any():
            return nt,sol,y,d
        inc=bad[:-1]|bad[1:]
        if np.all(c[1:-1][inc]>=d):
            break
        c[1:-1]=np.minimum(d,c[1:-1]+inc.astype(int)*(2 if step<2 else 1))
    return t,p,x,k


def fit_net(src,boxes,seam=3.e-6,eps=.00014,warp=True,degree=5):
    u,v,k,l,p=[src[key] for key in ('u','v','k','l','p')]
    x,y=fit.split(u),fit.split(v)
    mask=fit.winding(x,y,boxes)
    rim=fit.winding(x,y,boxes,boundary=True)
    def axis(t,d,a,m,b,h):
        for order in sorted(set([min(degree,d),d])):
            result=directional(t,d,a,m,b,h,eps,seam,warp,order)
            if len(result[1])<len(a):
                return result
        return result
    nu,q,g,du=axis(u,k,p,mask,rim,fit.incidence(v,l))
    nv,r,h,dv=axis(v,l,q.transpose(1,0,2),mask.T,rim.T,fit.incidence(nu,du))
    return dict(p=r.transpose(1,0,2).copy(),u=nu,v=nv,k=du,l=dv,g=g,h=h)


def bounds(src,z,boxes,grid=None):
    """Compare in normalized cells before and after the chart change."""
    k,l=src['k'],src['l']
    x,y=grid if grid is not None else (fit.split(src["u"]),fit.split(src["v"]))
    a,b=fit.split(z['g']),fit.split(z['h'])
    if (len(x),len(y))!=(len(a),len(b)):
        raise ValueError('collapsed coordinate interval')
    old=(fit.basis(src['u'],k,x,k),fit.basis(src['v'],l,y,l))
    new=(fit.basis(z['u'],z['k'],a,k),fit.basis(z['v'],z['l'],b,l))
    ex=fit.extension(x,k,boxes[:,:,0])
    ey=fit.extension(y,l,boxes[:,:,1])
    mask=fit.winding(x,y,boxes)
    rim=fit.winding(x,y,boxes,boundary=True)
    if not rim.any():
        raise ValueError('empty trim')
    worst=boundary=0.
    for start in range(0,len(x)-1,12):
        w=mask[start:start+12]
        rows=slice(start*(k+1),(start+len(w))*(k+1))
        delta=fit.errors(fit.tensor(old[0][rows],old[1],src['p']),
                         fit.tensor(new[0][rows],new[1],z['p']),w)
        delta*=ex[start:start+len(w),None]*ey
        if not np.isfinite(delta).all():
            raise ValueError('nonfinite contact displacement')
        worst=max(worst,delta.max())
        boundary=max(boundary,(delta*rim[start:start+len(w)]).max())
    return np.sqrt(3)*worst,np.sqrt(3)*boundary


def hinges(old,new):
    """Coalesce identical affine pieces before processing trim curves."""
    speed=np.diff(new)/np.diff(old)
    keep=np.r_[True,abs(np.diff(speed))>1.e-9,True]
    x,y=old[keep],new[keep]
    if np.max(abs(np.interp(old,x,y)-new))>1.e-12*max(1.,np.ptp(old)):
        raise ValueError('unstable coordinate break')
    return x,y


def affine(x,y,value):
    j=np.clip(np.searchsorted(x,value)-1,0,len(x)-2)
    a=np.diff(y)[j]/np.diff(x)[j]
    return a,y[j]-a*x[j]


def transport(t,p,k,maps,*,shear_axis=None):
    """Split at all trim/hinge crossings. Check containment by convex hull.

    Roots only propose cuts. Re-extracting the final polynomial on each
    interval also checks shared poles at tangencies and repeated roots.
    """
    from scipy.interpolate import BSpline, BPoly, PPoly
    if not 1<=k<=5 or t[k]!=t[0] or t[-1-k]!=t[-1]:
        raise ValueError('unsupported trim degree or knots')
    b=np.unique(t)
    net=(fit.basis(t,k,b,k)@p).reshape(-1,k+1,2)
    extra=set()
    for axis,(x,y) in enumerate(maps):
        if len(x)<=2:
            continue
        comp=net[:,:,axis]
        lo=np.searchsorted(x,comp.min(1),side='right').clip(1,len(x)-1)
        hi=np.searchsorted(x,comp.max(1)).clip(1,len(x)-1)
        for i in np.flatnonzero(hi>lo):
            for value in x[lo[i]:hi[i]]:
                q=PPoly.from_bernstein_basis(BPoly((comp[i]-value)[:,None],[0.,1.]))
                for r in q.roots(extrapolate=False):
                    if 0<r<1:
                        extra.add(b[i]+r*(b[i+1]-b[i]))
    c=BSpline(t,p,k)
    tol=1.e-12*max(1.,np.max(abs(t)))
    last=-np.inf
    for s in sorted(extra):
        j=np.searchsorted(b,s)
        if min(s-b[j-1],b[j]-s,s-last)>tol:
            c=c.insert_knot(s,k)
            last=s
    # At original knots that land exactly on a hinge we also need C0.
    at=c(b[1:-1])
    for j,(x,y) in enumerate(maps):
        if len(x)<=2:
            continue
        idx=np.searchsorted(x,at[:,j])
        near=np.minimum(abs(at[:,j]-x[idx.clip(1,len(x)-2)]),
                        abs(at[:,j]-x[(idx-1).clip(1,len(x)-2)]))
        for value in b[1:-1][near<1.e-12]:
            mult=k-np.count_nonzero(c.t==value)
            if mult>0:
                c=c.insert_knot(value,mult)
    grid=np.unique(c.t)
    mat=fit.basis(c.t,k,grid,k)
    src=(mat@c.c).reshape(-1,k+1,2)
    dst=c.c.copy()
    expected=src.copy()
    greville=c(np.convolve(c.t[1:-1],np.ones(k)/k,'valid'))
    for axis,(x,y) in enumerate(maps):
        if len(x)<=2 and axis!=shear_axis:
            continue
        a,d=affine(x,y,greville[:,axis])
        dst[:,axis]=a*c.c[:,axis]+d
        vals=src[:,:,axis]
        mid=vals.mean(1)
        j=np.searchsorted(x,mid).clip(1,len(x)-1)
        if (np.any((j>1)&(vals.min(1)<x[j-1]-1.e-12)) or
                np.any((j<len(x)-1)&(vals.max(1)>x[j]+1.e-12))):
            raise ValueError('uncertain trim crossing')
        a,d=affine(x,y,mid)
        expected[:,:,axis]=a[:,None]*vals+d[:,None]
    if shear_axis is not None:
        # Subtract the evaluated piecewise affine displacement from the
        # other component. Keep the section parameter exactly as supplied.
        i=shear_axis
        dst[:,1-i]=c.c[:,1-i]-dst[:,i]
        dst[:,i]=c.c[:,i]
        expected[:,:,1-i]=src[:,:,1-i]-expected[:,:,i]
        expected[:,:,i]=src[:,:,i]
    residual=np.max(abs(mat@dst-expected.reshape(-1,2)))
    if not residual<=2.e-12:
        raise ValueError('inconsistent trim transformation')
    return c.t,dst


def remap(curve,maps,interval,*,shear_axis=None):
    from OCP.Geom2d import Geom2d_BSplineCurve,Geom2d_Line
    from OCP.TColgp import TColgp_Array1OfPnt2d
    from OCP.gp import gp_Pnt2d
    from compact_step import knots
    from trim_panels import array,knots as compress
    if isinstance(curve,Geom2d_Line):
        t=np.repeat(interval,2)
        k=1
        p=np.array([curve.Value(x).Coord() for x in interval])
    elif isinstance(curve,Geom2d_BSplineCurve) and not curve.IsRational() and not curve.IsPeriodic():
        k=curve.Degree()
        t=knots(curve.KnotSequence())
        p=np.array([curve.Pole(i+1).Coord() for i in range(curve.NbPoles())])
    else:
        raise ValueError('unsupported parameter curve')
    t,q=transport(t,p,k,maps,shear_axis=shear_axis)
    return Geom2d_BSplineCurve(array(TColgp_Array1OfPnt2d,q,lambda v:gp_Pnt2d(*v)),
                               *compress(t),k)


def finish(src,z,boxes):
    """Round only interior poles. Audit the result in original coordinates."""
    from scipy.ndimage import distance_transform_edt
    x,y=fit.split(src['u']),fit.split(src['v'])
    a=csr_matrix(fit.incidence(z['u'],z['k']).T)
    b=csr_matrix(fit.incidence(z['v'],z['l']))
    def support(boundary):
        active=fit.winding(x,y,boxes,boundary=boundary)
        return (a@csr_matrix(active.astype(bool))@b).toarray()
    active=support(False)
    fixed=support(True)
    if not active.any() or np.any(fixed&~active):
        raise ValueError('invalid trim mask')
    p=z['p']
    if not active.all():
        ids=distance_transform_edt(~active,return_distances=False,return_indices=True)
        p[~active]=p[tuple(ids[:,~active])]
    inside=active&~fixed
    orig=p[inside]
    p[inside]=np.round(orig,4)
    bound,err=bounds(src,z,boxes)
    if bound>.0009:
        p[inside]=orig
        bound,err=bounds(src,z,boxes)
    if bound>.0009:
        raise ValueError('displacement budget')
    return dict(z,bound=bound,err=err,active=int(active.sum()))


def apply(face,s,z):
    """Install a screened candidate on one private copy before committing."""
    from compact_step import knots,replace,TopoDS,surface
    from OCP.BRepBuilderAPI import BRepBuilderAPI_Copy
    from OCP.BRepCheck import BRepCheck_Analyzer
    maps=[] if s.IsUPeriodic() else [hinges(np.unique(knots(seq)),z[key]) for seq,key in
          [(s.UKnotSequence(),'g'),(s.VKnotSequence(),'h')]]
    fitted=surface(int(z['k']),int(z['l']),z['u'],z['v'],z['p'],[])
    if s.IsUPeriodic():
        fitted.SetUPeriodic()
    private=TopoDS.Face_s(BRepBuilderAPI_Copy(face,False,False).Shape())
    cache={}
    def transform(c,interval):
        key=(c,interval)
        if key not in cache:
            cache[key]=remap(c,maps,interval)
        return cache[key]
    fn=transform if any(len(x)>2 for x,_ in maps) else None
    tol=float(z['err'])+1.e-6
    replace(private,fitted,tol,fn)
    if not BRepCheck_Analyzer(private).IsValid():
        raise ValueError('invalid natural chart')
    replace(face,fitted,tol,fn)
    return len(cache)


def optimize(face,s,pair):
    """Compare contact alignment against the same fit in the native chart.

    Return the bound after installing a smaller validated candidate,
    or None without modifying the input if no proposal passed.
    """
    from OCP.BRepTools import BRepTools
    from compact_step import boxes,knots
    from patch_partition import control_cost

    n=s.NbUPoles()*s.NbVPoles()
    if (s.IsVPeriodic() or s.IsURational() or s.IsVRational()
            or max(s.UDegree(),s.VDegree())>12 or n<6000):
        return
    if pair and pair[0]['p'].size//3<6000:
        return
    price=control_cost(pair[0]['p']) if pair else n
    periodic=s.IsUPeriodic()
    support=s
    if periodic:
        support=s.Copy()
        support.Segment(*s.Bounds())
    u,v=knots(support.UKnotSequence()),knots(support.VKnotSequence())
    k,l=support.UDegree(),support.VDegree()
    for grid,degree in [(u,k),(v,l)]:
        if (grid[0]!=grid[degree] or grid[-1]!=grid[-degree-1]
                or np.any(np.unique(grid,return_counts=True)[1][1:-1]>degree)):
            return
    if periodic:
        _,_,lo,hi=BRepTools.UVBounds_s(face)
        trim=np.array([[[u[0],lo],[u[-1],hi]]])
    else:
        trim=boxes(face,True)
        if trim is None:
            return
    p=read_poles(support)
    src=dict(p=p,u=u,v=v,k=k,l=l)
    choices=[]
    if not periodic:
        for warp in (True,False):
            z=fit_net(src,trim,warp=warp)
            changed=any(len(hinges(np.unique(grid),z[key])[0])>2
                        for grid,key in [(u,'g'),(v,'h')])
            try:
                result=finish(src,z,trim)
                cost=control_cost(result['p'])
                if cost<price and result['err']<=1.e-5:
                    choices.append((cost,changed,result))
            except ValueError:
                pass
            if not changed:
                break
    if periodic or max(k,l)>=9:
        z=fit.unmasked(**src,periodic=periodic,tol=6.e-6)
        if z is not None and z['p'].size//3<price:
            x,y=np.unique(u),np.unique(v)
            full=np.ones((len(x)-1,len(y)-1),np.uint8)
            err=fit.audit(src,z,x,y,full,trim)
            if err<=1.e-5:
                z.update(g=x,h=y,bound=err,err=err)
                choices.append((z['p'].size//3,False,z))
    for _,_,z in sorted(choices,key=lambda row:row[:2]):
        try:
            apply(face,s,z)
            return z['bound']
        except ValueError:
            continue
