"""Trim-guided cuts for independent tensor degrees on neighboring panels."""
import ctypes as ct
import numpy as np
from pole_transfer import read_poles
from scipy.sparse import eye
import exchange_spline as ex
from patch_partition import reduced_basis


def reduction(t,k,d):
    if d==k:
        return eye(len(t)-k-1,format='csr'),t
    return reduced_basis(t,k,d)


def degrees(t,k,p,other,degree,active,rim):
    """Candidate directional degree on each cell, including prospective seams.

    Evaluate the residual in Bernstein form on both half-spans. The other
    axis is left untouched. Only the final joint audit accepts a panel.
    """
    m,n=active.shape
    x=ex.split(t)
    y=ex.split(other)
    src=ex.basis(t,k,x,k)
    across=ex.basis(other,degree,y,degree)
    # Both layers start at the exact native degree.
    need=np.full((m,n,2),k,dtype=np.uint8)
    need[~active]=0
    first=np.minimum.reduceat(across.indices,across.indptr[:-1]).reshape(n,degree+1).min(1)
    for d in range(k-1,1,-1):
        op,kn=reduction(t,k,d)
        diff=src-ex.basis(kn,d,x,k)@op
        # Each transverse B-spline restricts to a convex combination of
        # at most degree+1 consecutive controls. Use these on the screen.
        residual=np.abs(diff@p.reshape(len(p),-1)).reshape(m,k+1,-1,3).max((1,3))
        err=np.maximum.reduce([residual[:,first+j] for j in range(degree+1)])
        ok=active&(err<=2.e-6)
        need[:,:,0][ok|((~rim)&active&(err<=.00012))]=d
        need[:,:,1][ok]=d
    # Retain the worst occupied half-cell of each native knot rectangle.
    return need.reshape(m//2,2,n//2,2,2).max((1,3))


def profile(src,boxes):
    u,v,k,l,p=[src[key] for key in ('u','v','k','l','p')]
    x,y=ex.split(u),ex.split(v)
    active,rim=[ex.winding(x,y,boxes,boundary=b).astype(bool) for b in (False,True)]
    dx=degrees(u,k,p,v,l,active,rim)
    dy=degrees(v,l,p.transpose(1,0,2),u,k,active.T,rim.T).transpose(1,0,2)
    return np.concatenate([dx,dy],axis=2)


def layout(grid,breaks,boxes,axis,charge):
    """Price each candidate using its own trimmed rectangle and two degrees."""
    if axis:
        grid=grid.transpose(1,0,2)[:,:,[2,3,0,1]]
    n,m,_=grid.shape
    live=grid[:,:,0]>0
    cost=np.zeros((n,8),np.uintp)
    cost[:,0]=live.argmax(1)
    cost[:,1]=m-live[:,::-1].argmax(1)
    cost[:,2]=live.sum(1)
    cost[:,3:7]=grid.max(1)[:,[0,2,1,3]]
    lo,hi=boxes[:,0,axis],boxes[:,1,axis]
    # A control hull may report several contacts near a tangency. Avoid
    # those cuts, and charge a new edge for each crossing pair.
    a=np.searchsorted(np.sort(lo),breaks[:-1],side='right')
    b=np.searchsorted(np.sort(hi),breaks[:-1])
    hits=a-b
    cost[:,7]=np.where((hits>=2)&(hits<=4),charge*((hits+1)//2),0)
    pred=np.zeros((n,3),np.uintp)
    f=ex.KERNEL.trim_degree_plan
    f.argtypes=[ct.c_size_t,ct.c_void_p,ct.c_void_p]
    f.restype=ct.c_size_t
    price=f(n,cost.ctypes.data,pred.ctypes.data)
    if not price:
        return
    j=n
    bands=[]
    while j:
        i,p,q=map(int,pred[j-1])
        bands.append((i,j,q,p) if axis else (i,j,p,q))
        j=i
    return price,axis,list(reversed(bands))


def plans(src,boxes,grid,charge):
    opts=[]
    for axis,key in enumerate(('u','v')):
        option=layout(grid,np.unique(src[key]),boxes,axis,charge)
        if option is not None:
            opts.append(option)
    return sorted(opts)


def source(surface):
    from compact_step import knots
    return dict(k=surface.UDegree(),l=surface.VDegree(),
                u=knots(surface.UKnotSequence()),v=knots(surface.VKnotSequence()),
                p=read_poles(surface))


def reduced(src,k,l):
    a,u=reduction(src['u'],src['k'],k)
    b,v=reduction(src['v'],src['l'],l)
    return dict(u=u,v=v,k=k,l=l,p=ex.tensor(a,b,src['p']))


def cost(z):
    n=z['p'].size//3
    return round(.14*n+.86*z.get('active',n))


def panel(src,b,k,l):
    """Try the local degrees and restore the native net on audit failure."""
    from adaptive_spans import audit,propose
    best=src
    for du,dv in dict.fromkeys([(k,l),(src['k'],src['l'])]):
        if du*dv>k*l and best is not src:
            break
        try:
            candidate=reduced(src,du,dv)
            # The second stage may remove knots. Always compare directly
            # against the restricted original, never add fit allowances.
            z=propose(candidate,b,tol=.00014,seam=1.5e-6)
            for q in [z,candidate]:
                out=audit(src,dict(q,p=q['p'].copy()),b)
                if (out['err']<=1.e-5 and out['bound']<=.0009
                        and cost(out)<cost(best)):
                    best=out
                    break
        except (ValueError,np.linalg.LinAlgError,FloatingPointError):
            continue
    return best


def regions(face,layout,charge):
    """Fit an isolated copy. A strip can intersect several disjoint loops."""
    from compact_step import boxes,B,TopoDS,replace,surface,knots
    from patch_partition import divide_face,crop
    from sweep_solid import explore,TopAbs_FACE
    from exchange_checks import tolerances
    from OCP.BRepBuilderAPI import BRepBuilderAPI_Copy
    from OCP.BRepCheck import BRepCheck_Analyzer
    _,axis,bands=layout
    s=B.Surface_s(face)
    breaks=np.unique(knots(s.UKnotSequence() if axis==0 else s.VKnotSequence()))
    cuts=breaks[[j for _,j,_,_ in bands[:-1]]]
    private=TopoDS.Face_s(BRepBuilderAPI_Copy(face,False,False).Shape())
    shell,_=divide_face(private,axis,cuts)
    price=0
    fits=[]
    for item in explore(shell,TopAbs_FACE):
        child=TopoDS.Face_s(item)
        crop(child)
        b=boxes(child,True)
        if b is None:
            raise ValueError('missing trim enclosure')
        _,_,k,l=bands[np.searchsorted(cuts,b[:,2,axis].mean())]
        src=source(B.Surface_s(child))
        z=panel(src,b,k,l)
        price+=cost(z)
        fits.append(None if z is src else z)
        if z is not src:
            fitted=surface(z['k'],z['l'],z['u'],z['v'],z['p'],[])
            replace(child,fitted,z['err']+1.e-6)
    if tolerances(shell)>.001 or not BRepCheck_Analyzer(shell).IsValid():
        raise ValueError('invalid independent degree fit')
    return price+charge*(len(fits)-1),axis,cuts,fits


def against_parent(parent,face,z):
    """Re-extract on the actual child wire before using a private trial."""
    from compact_step import B,boxes,knots
    s=B.Surface_s(face)
    b=boxes(face,True)
    u,v=knots(s.UKnotSequence()),knots(s.VKnotSequence())
    if b is None or any(kn[0]!=t[0] or kn[-1]!=t[-1] or not np.isin(kn,t).all()
                        for kn,t in [(z['u'],u),(z['v'],v)]):
        raise ValueError('partition changed the trial domain')
    x,y=ex.split(u),ex.split(v)
    bound,edge=[ex.audit(parent,z,x,y,ex.winding(x,y,b,boundary=border),b)
                for border in (False,True)]
    if not (bound<=.0009 and edge<=.00001):
        raise ValueError('independent panel exceeds parent budget')
    return dict(z,err=edge,bound=bound),bound


def prepare(part,minimum=100000,charge=4000,*,exclude=frozenset(),parents=None):
    """Split profitable independent supports and keep an exact reference.

    The fitted nets are installed only in the export candidate, after the
    original partition has been snapshotted for readback and fallback.
    """
    from compact_step import B,TopoDS,boxes,select,Geom_BSplineSurface
    from adaptive_spans import alternative
    from patch_partition import install,control_cost
    from sweep_solid import explore,TopAbs_FACE,solid_structure
    from OCP.BRepCheck import BRepCheck_Analyzer
    from OCP.Standard import Standard_Failure,Standard_ConstructionError,Standard_DomainError
    if not hasattr(ex.KERNEL,'trim_degree_plan'):
        raise RuntimeError('rebuild trim_kernel for variable degree panels')
    if not isinstance(charge,int) or charge<1:
        raise ValueError('positive seam cost required')
    structure=solid_structure(part)
    candidates=[]
    for index,item in enumerate(explore(part,TopAbs_FACE)):
        if index in exclude:
            continue
        f=TopoDS.Face_s(item)
        s=B.Surface_s(f)
        if (not isinstance(s,Geom_BSplineSurface) or not f.Location().IsIdentity()
                or s.IsUPeriodic() or s.IsVPeriodic() or s.IsURational() or s.IsVRational()
                or max(s.UDegree(),s.VDegree())>12 or s.NbUPoles()*s.NbVPoles()<minimum):
            continue
        try:
            b=boxes(f,True)
            if b is None:
                continue
            src=source(s)
            opts=plans(src,b,profile(src,b),charge)
            if not any(len(bands)>1 for _,_,bands in opts):
                continue
            single=alternative(f,s,select(f,s,tiles=True))
            price=control_cost(single[0]['p']) if single else s.NbUPoles()*s.NbVPoles()
            best=None
            for option in opts:
                if len(option[2])<2 or charge*(len(option[2])-1)>=price:
                    continue
                try:
                    trial=regions(f,option,charge)
                except (Standard_Failure,Standard_ConstructionError,Standard_DomainError,
                        ValueError,np.linalg.LinAlgError,FloatingPointError):
                    continue
                if trial[0]<price and (best is None or trial[0]<best[0]):
                    best=trial
            if best:
                candidates.append((price-best[0],index,f,best))
        except (Standard_Failure,Standard_ConstructionError,Standard_DomainError,
                ValueError,np.linalg.LinAlgError,FloatingPointError):
            continue
    installed=[]
    for gain,index,f,(_,axis,cuts,fits) in sorted(candidates,key=lambda r:-r[0]):
        # Never reuse stale trim evidence after splitting an incident edge.
        if not any(f.IsSame(obj) for obj in explore(part,TopAbs_FACE)):
            continue
        parent=source(B.Surface_s(f))
        updated,children=install(part,f,axis,cuts)
        if len(children)!=len(fits):
            raise ValueError('partition changed number of trim components')
        pairs=[against_parent(parent,child,z) if z else None
               for child,z in zip(children,fits)]
        part=updated
        installed.extend((child,pair,index) for child,pair in zip(children,pairs))
    if installed and (solid_structure(part)!=structure or not BRepCheck_Analyzer(part).IsValid()):
        raise ValueError('invalid degree partition')
    jobs={}
    for i,obj in enumerate(explore(part,TopAbs_FACE)):
        for face,pair,index in installed:
            if obj.IsSame(face):
                if parents is not None:
                    parents[i]=index
                jobs[i]=pair
                break
    return part,jobs


def audit_readback(parent,child,boxes):
    """Compare the imported polynomial to the original over the trim hull.

    A common refinement can have terminal spans as short as a single
    floating-point step. Include the full trim extent and evaluate the
    terminal polynomials directly on the extra intervals.
    """
    def grid(key,axis):
        t,u=parent[key],child[key]
        lo=min(max(t[0],u[0]),boxes[:,0,axis].min())
        hi=max(min(t[-1],u[-1]),boxes[:,1,axis].max())
        if not lo<hi:
            raise ValueError('empty comparison domain')
        knots=np.unique(np.r_[t,u,lo,hi])
        knots=knots[(knots>=lo)&(knots<=hi)]
        # Midpoints of adjacent floats can coincide with an endpoint.
        return np.unique(ex.split(knots))
    x,y=grid('u',0),grid('v',1)
    return tuple(ex.audit(parent,child,x,y,ex.winding(x,y,boxes,boundary=rim),
                          extend=True) for rim in (False,True))
