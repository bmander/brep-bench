"""A translating transverse coordinate with a piecewise affine centerline."""
import ctypes as ct
from math import sqrt
import numpy as np
from scipy.interpolate import NdBSpline
from scipy.ndimage import gaussian_filter1d
import exchange_spline as ex


def defects(p):
    """Lower bounds on max pointwise error at equally spaced arguments."""
    p=np.ascontiguousarray(p,dtype=np.float64)
    if p.ndim!=3 or p.shape[2]!=3 or not 3<=p.shape[1]<=14:
        raise ValueError("expected m by (degree+2) by 3 controls")
    if not len(p):
        return np.empty(0)
    fn=ex.KERNEL.trim_section_defect
    fn.argtypes=[ct.c_size_t,ct.c_size_t,ct.c_void_p,ct.c_void_p]
    fn.restype=ct.c_bool
    out=np.empty(len(p))
    if not fn(p.shape[1]-2,len(p),p.ctypes.data,out.ctypes.data):
        raise ValueError("invalid section test")
    return out


def shear(t,g,params,inverse=False):
    """Shift (t,s) to (t,s-g(t)), or lift the shifted coordinates."""
    result=np.array(params,float,copy=True)
    x=result[...,0]
    j=(np.searchsorted(t,x)-1).clip(0,len(t)-2)
    d=g[j]+(g[j+1]-g[j])*((x-t[j])/(t[j+1]-t[j]))
    result[...,1]+=d if inverse else -d
    return result


def knots(grid,d):
    return np.r_[grid[0],np.repeat(grid,d),grid[-1]]


def refine(grid,n):
    return np.interp(np.linspace(0,len(grid)-1,n+1),np.arange(len(grid)),grid)


class Sections:
    """Use the supplied section parameter. No implicit time inversion."""
    def __init__(self,src,boxes,axis=0):
        self.axis=axis
        if axis==1:
            src=dict(u=src['v'],v=src['u'],k=src['l'],l=src['k'],
                     p=src['p'].transpose(1,0,2))
            boxes=boxes[:,:,::-1]
        if axis not in (0,1) or len(boxes)==0:
            raise ValueError('invalid section axis or empty trim')
        self.src=src
        self.boxes=boxes
        self.evaluate=NdBSpline((src['u'],src['v']),src['p'],(src['k'],src['l']))
        self.x,self.y=[np.unique(src[k]) for k in ('u','v')]
        # Only use witnesses strictly inside the retained region. No
        # points in the exterior spline extension may reject a proposal.
        x,y=self.x,self.y
        a,b=[refine(v,4*(len(v)-1)) for v in (x,y)]
        full=ex.winding(a,b,boxes)
        boundary=ex.winding(a,b,boxes,boundary=True)
        self.safe=(a,b,(full>0)&(boundary==0))

    def ridge(self,t):
        """Follow a path of high transverse turning angle per unit UV.

        Penalty is four full-strength observations per chart width.
        Gaps in the observations supply zero evidence for every path.
        """
        s=refine(self.y,max(32,min(512,3*(len(self.y)-1))))
        unit=(s-s[0])/np.ptp(s)
        q=np.stack(np.meshgrid(t,s,indexing='ij'),axis=-1)
        v=np.diff(self.evaluate(q),axis=1)
        length=np.linalg.norm(v,axis=-1)
        v/=np.maximum(length,1.e-14)[...,None]
        turn=np.linalg.norm(np.diff(v,axis=1),axis=-1)/(unit[2:]-unit[:-2])
        ok=self.inside(q)
        take=(ok[:,:-2]&ok[:,1:-1]&ok[:,2:]&
              (length[:,1:]>1.e-14)&(length[:,:-1]>1.e-14))
        peak=np.where(take,turn,0.)
        top=peak.max(axis=1,keepdims=True)
        score=np.ascontiguousarray(peak/np.maximum(top,1.e-7),dtype=np.float64)
        path=np.empty(len(t),np.uintp)
        fn=ex.KERNEL.trim_ridge
        fn.argtypes=[ct.c_size_t,ct.c_size_t,ct.c_void_p,ct.c_void_p,ct.c_double,ct.c_void_p]
        fn.restype=ct.c_bool
        if not fn(*score.shape,unit[1:-1].ctypes.data,score.ctypes.data,4.,path.ctypes.data):
            raise ValueError('invalid ridge data')
        return gaussian_filter1d(s[1:-1][path],1.25,mode='nearest')

    def layout(self,budget,degree,moving=True,aspect=1.):
        """Match longitudinal density to the original break distribution."""
        trim=self.boxes
        x,y=self.x,self.y
        nt=max(1,int(sqrt(budget*(len(x)-1)/(len(y)-1))*aspect/degree))
        nr=(budget//(nt*degree+1)-1)//degree
        if nr<1:
            raise ValueError('insufficient budget')
        t=refine(x,nt)
        t[0]=min(t[0],trim[:,0,0].min())
        t[-1]=max(t[-1],trim[:,1,0].max())
        g=np.zeros_like(t)
        if moving==2:
            g=self.ridge(t)
        elif moving:
            # Each UV span is enclosed by its control hull. Bin these
            # enclosures in the section direction, including repeated visits.
            lo=np.full(nt,np.inf)
            hi=-lo
            start=np.searchsorted(t[1:],trim[:,0,0]).clip(0,nt-1)
            end=np.searchsorted(t[:-1],trim[:,1,0],side='right').clip(1,nt)
            for a,b,l,h in zip(start,end,trim[:,0,1],trim[:,1,1]):
                lo[a:b]=np.minimum(lo[a:b],l)
                hi[a:b]=np.maximum(hi[a:b],h)
            valid=np.flatnonzero(lo<=hi)
            mid=(lo[valid]+hi[valid])/2
            g=np.interp(t,(t[valid]+t[valid+1])/2,mid)
            g=gaussian_filter1d(g,1.25,mode='nearest')
        rmin,rmax=self.extent(t,g)
        return t,g,np.linspace(rmin,rmax,nr+1)

    def extent(self,t,g):
        trim=self.boxes
        nt=len(t)-1
        if t[0]>trim[:,0,0].min() or t[-1]<trim[:,1,0].max():
            raise ValueError('section grid misses a trim span')
        # Bound the transformed trim over whole UV span boxes. Include
        # extrema at every interior hinge, even when both ends coincide.
        low=np.interp(trim[:,0,0],t,g)
        high=np.interp(trim[:,1,0],t,g)
        rmin=(trim[:,0,1]-np.maximum(low,high)).min()
        rmax=(trim[:,1,1]-np.minimum(low,high)).max()
        if np.ptp(g)>0:
            for i in range(1,nt):
                if (g[i]-g[i-1])*(g[i+1]-g[i])>0 or g[i-1]==g[i]==g[i+1]:
                    continue
                use=(trim[:,0,0]<=t[i])&(t[i]<=trim[:,1,0])
                if use.any():
                    rmin=min(rmin,trim[use,0,1].min()-g[i])
                    rmax=max(rmax,trim[use,1,1].max()-g[i])
        return rmin,rmax

    def inside(self,uv):
        a,b,mask=self.safe
        i=np.searchsorted(a,uv[...,0])-1
        j=np.searchsorted(b,uv[...,1])-1
        return ((i>=0)&(j>=0)&(i<len(a)-1)&(j<len(b)-1)
                &mask[i.clip(0,len(a)-2),j.clip(0,len(b)-2)])

    def probes(self,layout,degree,direction):
        """Each row lives in a single candidate polynomial span."""
        t,g,r=layout
        a,b=(t,r) if direction==0 else (r,t)
        x=a[:-1,None]+np.diff(a)[:,None]*np.linspace(.01,.99,degree+2)
        y=(b[:-1,None]+np.diff(b)[:,None]*[.17,.5,.83]).ravel()
        for i in range(0,len(y),max(1,4096//len(a))):
            ys=y[i:i+max(1,4096//len(a))]
            z=np.stack(np.broadcast_arrays(x[None,:,:],ys[:,None,None]),axis=-1)
            if direction==1:
                z=z[...,::-1]
            uv=shear(t,g,z,True)
            keep=self.inside(uv).all(axis=-1)
            if keep.any():
                yield z[keep],uv[keep]

    def screen(self,layout,degree):
        result=[]
        for axis in (0,1):
            worst=0.
            count=0
            for _,uv in self.probes(layout,degree,axis):
                error=defects(self.evaluate(uv))
                worst=max(worst,error.max())
                count+=len(uv)
            result.append((count,float(worst)))
        return result

    def interpolate(self,layout,degree):
        """Interpolate the inverse chart at piecewise Lobatto nodes."""
        from scipy.interpolate import make_interp_spline
        t,g,r=layout
        def nodes(x):
            c=.5-.5*np.cos(np.pi*np.arange(degree)/degree)
            return np.r_[(x[:-1,None]+np.diff(x)[:,None]*c).ravel(),x[-1]]
        a,b=nodes(t),nodes(r)
        p=np.empty((len(a),len(b),3))
        for i in range(0,len(a),100):
            z=np.stack(np.meshgrid(a[i:i+100],b,indexing='ij'),axis=-1)
            p[i:i+100]=self.evaluate(shear(t,g,z,True))
        x,y=knots(t,degree),knots(r,degree)
        q=make_interp_spline(a,p,k=degree,t=x).c
        net=make_interp_spline(b,q.transpose(1,0,2),k=degree,t=y).c.transpose(1,0,2)
        if not np.isfinite(net).all():
            raise ValueError('nonfinite chart')
        return dict(p=net.copy(),u=x,v=y,k=degree,l=degree)

    def sample_error(self,layout,net):
        """Rejection probes only. Neither set can accept a fit."""
        t,g,r=layout
        candidate=NdBSpline((net['u'],net['v']),net['p'],(net['k'],net['l']))
        def residual(z,uv):
            if not len(z):
                return 0.
            worst=np.max(np.linalg.norm(candidate(z)-self.evaluate(uv),axis=-1))
            return worst if np.isfinite(worst) else np.inf
        edge=self.boxes[:,2]
        rim=residual(shear(t,g,edge),edge)
        def interior(x):
            return (x[:-1,None]+np.diff(x)[:,None]*[.13,.42,.73]).ravel()
        q=interior(t)
        worst=0.
        count=0
        for i in range(0,len(q),100):
            z=np.stack(np.meshgrid(q[i:i+100],interior(r),indexing='ij'),axis=-1)
            uv=shear(t,g,z,True)
            take=self.inside(uv)
            count+=take.sum()
            worst=max(worst,residual(z[take],uv[take]))
        return count,float(worst),float(rim)

    def tiles(self,layout):
        """Trapezoids of the common refinement, including trim boundary cells.

        Return (a,b,lo(a),lo(b),hi(a),hi(b)) in native parameters. Split
        wherever the ordering of a moving and a fixed break can change.
        """
        t,g,r=layout
        # Extrapolation uses the same polynomial as the terminal span.
        old=self.x.copy()
        old[0],old[-1]=t[0],t[-1]
        x=np.union1d(t,old)
        y=self.y.copy()
        y[0]=min(y[0],self.boxes[:,0,1].min())
        y[-1]=max(y[-1],self.boxes[:,1,1].max())
        mask=ex.winding(old,y,self.boxes)
        for a,b in zip(x,x[1:]):
            if a<t[0] or b>t[-1]:
                continue
            i=np.searchsorted(old,a,side='right')-1
            if i<0 or i>=len(mask):
                raise ValueError('trim extends beyond source chart')
            ga,gb=np.interp([a,b],t,g)
            for j in np.flatnonzero(mask[i]):
                c,d=y[j:j+2]
                first=max(0,np.searchsorted(r,c-max(ga,gb))-1)
                last=min(len(r)-1,np.searchsorted(r,d-min(ga,gb),side='right'))
                for l,h in zip(r[first:last],r[first+1:last+1]):
                    cuts=[0.,1.]
                    if ga!=gb:
                        for s in [c-l,c-h,d-l,d-h]:
                            if min(ga,gb)<s<max(ga,gb):
                                cuts.append((s-ga)/(gb-ga))
                    cuts.sort()
                    for u,v in zip(cuts,cuts[1:]):
                        offset=ga+(gb-ga)*(u+v)*.5
                        if v<=u or l+offset>=d or h+offset<=c:
                            continue
                        p,q=ga+(gb-ga)*u,ga+(gb-ga)*v
                        yield (a+(b-a)*u,a+(b-a)*v,max(c,l+p),max(c,l+q),
                               min(d,h+p),min(d,h+q))

    def bound(self,layout,net):
        """Sum absolute tensor Chebyshev coefficients on each trapezoid.

        Both compositions have longitudinal degree at most k+l and
        transverse degree at most l (the transverse argument is bilinear).
        Numerical bound in floating point, not interval arithmetic.
        """
        from scipy.fft import dctn
        t,g,r=layout
        if (len(t)!=len(g) or not np.isfinite(g).all()
                or not np.all(np.diff(t)>0) or not np.all(np.diff(r)>0)):
            raise ValueError('invalid shear grid')
        # Readback can move individual knots during decimal serialization.
        # Partition at both positions, retaining the original shear function.
        def refine_at(grid,seq):
            if not np.isfinite(seq).all() or not np.all(np.diff(seq)>=0):
                raise ValueError('invalid knots')
            return np.union1d(grid,seq[(seq>grid[0])&(seq<grid[-1])])
        a=refine_at(t,net['u'])
        audit=(a,np.interp(a,t,g),refine_at(r,net['v']))
        low,high=self.extent(t,g)
        if r[0]>low or r[-1]<high or t[0]>self.x[0] or t[-1]<self.x[-1]:
            raise ValueError('missing part of the retained domain')
        src=self.src
        candidate=NdBSpline((net['u'],net['v']),net['p'],(net['k'],net['l']))
        n=max(src['k']+src['l'],net['k']+net['l'])+1
        m=max(src['l'],net['l'])+1
        def nodes(k):
            return .5-.5*np.cos(np.pi*(np.arange(k)+.5)/k)
        u,v=nodes(n)[None,:,None],nodes(m)[None,None,:]
        tiles=np.asarray(list(self.tiles(audit)))
        if not len(tiles):
            raise ValueError('empty audit')
        worst=0.
        for block in range(0,len(tiles),256):
            a,b,c,d,e,f=tiles[block:block+256].T[:,:,None,None]
            x=a+(b-a)*u
            y=(c+(d-c)*u)*(1-v)+(e+(f-e)*u)*v
            uv=np.stack(np.broadcast_arrays(x,y),axis=-1)
            error=candidate(shear(t,g,uv))-self.evaluate(uv)
            coeff=dctn(error,axes=(1,2),type=2)/(n*m)
            coeff[:,0]*=.5
            coeff[:,:,0]*=.5
            w=np.linalg.norm(coeff,axis=-1).sum((1,2)).max()
            if not np.isfinite(w):
                raise ValueError('nonfinite bound')
            worst=max(worst,w)
        return len(tiles),float(worst)

    def install(self,face,layout,net,tolerance):
        """Change the surface and every associated pcurve on a private face."""
        from compact_step import replace,TopoDS,surface
        from contact_coordinate import remap
        from OCP.BRepBuilderAPI import BRepBuilderAPI_Copy
        from OCP.BRepCheck import BRepCheck_Analyzer
        t,g,_=layout
        maps=[(t,g),(self.y[[0,-1]],self.y[[0,-1]])]
        p,u,v,k,l=[net[j] for j in ('p','u','v','k','l')]
        if self.axis:
            maps.reverse()
            p,u,v,k,l=p.transpose(1,0,2),v,u,l,k
        fitted=surface(k,l,u,v,p,[])
        private=TopoDS.Face_s(BRepBuilderAPI_Copy(face,False,False).Shape())
        cache={}
        def transform(c,interval):
            key=(c,interval)
            if key not in cache:
                cache[key]=remap(c,maps,interval,shear_axis=self.axis)
            return cache[key]
        replace(private,fitted,tolerance,transform)
        if not BRepCheck_Analyzer(private).IsValid():
            raise ValueError('invalid sheared face')
        replace(face,fitted,tolerance,transform)
        return len(cache)
