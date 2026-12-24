"""Split trimmed B-splines at knots and keep a common edge per new seam."""
import ctypes as ct
import numpy as np

from exchange_spline import KERNEL, winding


def bands(mask,rows,cols,charge,allowed=None):
    """Minimum total rectangular net size plus a charge per band.

    Each span contributes its starting knot multiplicity, with one
    extra endpoint shared at each break. This is exact on C0 grids
    and a proxy elsewhere. The caller checks the actual result.
    """
    n,m=mask.shape
    if not 0<n<=8192 or m==0 or len(rows)!=n or len(cols)!=m or charge<=0:
        raise ValueError('invalid partition grid')
    if np.any(rows<=0) or np.any(cols<=0):
        raise ValueError('nonpositive span weight')
    if allowed is None:
        allowed=np.ones(n,bool)
    data=np.zeros((n,4),dtype=np.uintp)
    data[:,0]=rows
    data[:,3]=allowed
    prefix=np.r_[0,np.cumsum(cols)]
    data[:,1]=prefix[mask.argmax(axis=1)]
    data[:,2]=prefix[m-mask[:,::-1].argmax(axis=1)]
    data[~mask.any(axis=1),1:3]=0
    pred=np.empty(n,dtype=np.uintp)
    fn=KERNEL.trim_partition
    fn.argtypes=[ct.c_size_t,ct.c_size_t,ct.c_void_p,ct.c_void_p]
    fn.restype=ct.c_size_t
    cost=fn(n,charge,data.ctypes.data,pred.ctypes.data)
    if cost==0:
        raise ValueError('invalid or overflowing partition')
    cuts=[]
    j=n
    while j:
        j=int(pred[j-1])
        if j:
            cuts.append(j)
    return cost,cuts[::-1]


def plan(u,v,boxes,charge=None):
    """Choose cuts in one direction to avoid crossing artificial seams."""
    (x,cx),(y,cy)=[np.unique(t,return_counts=True) for t in (u,v)]
    if max(len(x),len(y))>8193:
        return
    mask=winding(x,y,boxes).astype(bool)
    if not mask.any():
        return
    cx,cy=cx[:-1].copy(),cy[:-1].copy()
    cx[0]-=1
    cy[0]-=1
    size=(cx.sum()+1)*(cy.sum()+1)
    if charge is None:
        charge=max(1500,int(size)//80)
    options=[]
    for dim,(m,r,c,g) in enumerate(((mask,cx,cy,x),(mask.T,cy,cx,y))):
        cost,ids=bands(m,r,c,charge)
        if ids:
            options.append((cost,dim,g[ids]))
    if options:
        return min(options,key=lambda o:o[0])


def reduced_basis(t,k,d,*,breaks=None):
    """Interpolate each span on Lobatto nodes, sharing both end poles.

    This proposes a lower degree. Only the subsequent coefficient test
    on the common subcells can accept the proposal.
    """
    from math import comb
    from scipy.sparse import eye,kron
    from exchange_spline import basis
    nodes=(1-np.cos(np.linspace(0,np.pi,d+1)))/2

    def bernstein(n):
        return np.stack([comb(n,j)*nodes**j*(1-nodes)**(n-j)
                         for j in range(n+1)],axis=1)

    weights=np.linalg.solve(bernstein(d),bernstein(k))
    weights[[0,-1]]=np.eye(k+1)[[0,-1]]
    grid=np.unique(t) if breaks is None else breaks
    op=kron(eye(len(grid)-1),weights,format='csr') @ basis(t,k,grid,k)
    # Keep exactly one copy of each knot value to form a C0 spline.
    keep=np.arange(op.shape[0])%(d+1)!=d
    keep[-1]=True
    mult=np.full(len(grid),d)
    mult[[0,-1]]=d+1
    return op[keep],np.repeat(grid,mult)


def reduce_tiles(src,boxes,limit):
    """Degree reduction on an existing continuous grid, no topology change."""
    from exchange_spline import audit,split,tensor,incidence
    from scipy.sparse import csr_matrix
    u,v,k,l=src['u'],src['v'],src['k'],src['l']
    for t,d in ((u,k),(v,l)):
        if np.any(np.unique(t,return_counts=True)[1][1:-1]>d):
            return
    x,y=split(u),split(v)
    active=winding(x,y,boxes)
    if not active.any():
        return
    for degree in range(4,max(k,l)):
        a,b=min(degree,k),min(degree,l)
        n=(a*(len(x)//2)+1)*(b*(len(y)//2)+1)
        if n>=limit:
            return
        left,tx=reduced_basis(u,k,a)
        right,ty=reduced_basis(v,l,b)
        q=tensor(left,right,src['p'])
        trial=dict(p=q,u=tx,v=ty,k=a,l=b)
        # The unrounded fit is subject to the tighter seam budget.
        xx,yy=split(x),split(y)
        keep=winding(xx,yy,boxes)
        err=audit(src,trial,xx,yy,keep,boxes)
        if not err<=1.5e-7:
            continue
        rim=winding(x,y,boxes,boundary=True).astype(bool)
        fixed=(csr_matrix(incidence(tx,a).T) @ csr_matrix(rim)
               @ csr_matrix(incidence(ty,b))).toarray().astype(bool)
        q[~fixed]=np.round(q[~fixed],4)
        bound=audit(src,trial,xx,yy,keep,boxes)
        if bound<=.0009:
            return dict(**trial,err=err,coverage=active.mean()),bound


def divide_face(face,axis,cuts):
    """Compose exact restricted supports with the original UV wires.

    Return both the shell and the substitutions for neighboring faces.
    The caller can discard the whole trial before updating the solid.
    """
    from OCP.BRep import BRep_Builder,BRep_Tool
    from OCP.BRepLib import BRepLib
    from OCP.ShapeBuild import ShapeBuild_ReShape
    from OCP.ShapeFix import ShapeFix_ComposeShell
    from OCP.ShapeUpgrade import ShapeUpgrade_SplitSurface
    from OCP.TColStd import TColStd_HSequenceOfReal
    from OCP.TopLoc import TopLoc_Location
    from OCP.TopoDS import TopoDS
    from sweep_solid import explore,TopAbs_EDGE,TopAbs_FACE

    tool=ShapeUpgrade_SplitSurface()
    tool.Init(BRep_Tool.Surface_s(face))
    params=TColStd_HSequenceOfReal()
    for x in cuts:
        params.Append(float(x))
    (tool.SetUSplitValues if axis==0 else tool.SetVSplitValues)(params)
    tool.Build(True)
    ctx=ShapeBuild_ReShape()
    compose=ShapeFix_ComposeShell()
    compose.SetContext(ctx)
    compose.Init(tool.ResSurfaces(),TopLoc_Location(),face,1.e-6)
    if not compose.Perform():
        raise ValueError("cannot divide trim loops")
    shell=compose.Result()
    if sum(1 for _ in explore(shell,TopAbs_FACE))<2:
        raise ValueError("no usable seam")
    # Only new segments can need a 3D curve or a common parameter.
    # Avoid SameParameter on the entire solid, which can refit unrelated trims.
    seen=[e for e in explore(face,TopAbs_EDGE)]
    builder=BRep_Builder()
    for item in explore(shell,TopAbs_EDGE):
        edge=TopoDS.Edge_s(item)
        if any(edge.IsSame(e) for e in seen):
            continue
        seen.append(edge)
        if BRep_Tool.Degenerated_s(edge):
            raise ValueError("degenerate seam")
        builder.SameParameter(edge,False)
        builder.SameRange(edge,False)
        if not BRepLib.BuildCurve3d_s(edge,1.e-7):
            raise ValueError("missing seam curve")
        BRepLib.SameParameter_s(edge,1.e-7)
    ctx.Replace(face,shell)
    return shell,ctx


def crop(face):
    """Restrict to a containing knot rectangle, retaining native UV values."""
    from compact_step import B,boxes,knots,replace
    s=B.Surface_s(face)
    b=boxes(face,True)
    if b is None:
        return
    lo,hi=b[:,0].min(0),b[:,1].max(0)
    bounds=[]
    for j,t in enumerate([knots(s.UKnotSequence()),knots(s.VKnotSequence())]):
        pad=max(abs(t).max(),1)*1.e-12
        a=t[max(0,np.searchsorted(t,lo[j]-pad)-1)]
        h=t[min(len(t)-1,np.searchsorted(t,hi[j]+pad))]
        if not a<h:
            return
        bounds.extend((a,h))
    if tuple(bounds)!=s.Bounds():
        n=s.Copy()
        n.Segment(*bounds)
        replace(face,n,1.e-6)


def control_cost(poles):
    # Reused exterior values share a single CARTESIAN_POINT record.
    # Each entry still takes one reference, roughly 10% of a full pole.
    n=poles.size//3
    unique=len(np.unique(poles.reshape(-1,3),axis=0))
    return unique+(n-unique)//10


def trial(face,axis,cuts):
    """Test the actual fitted pieces on a private copy of the topology."""
    from OCP.BRepBuilderAPI import BRepBuilderAPI_Copy
    from OCP.BRepCheck import BRepCheck_Analyzer
    from compact_step import B,TopoDS,select,replace,surface
    from exchange_checks import tolerances
    from sweep_solid import explore,TopAbs_FACE
    private=TopoDS.Face_s(BRepBuilderAPI_Copy(face,False,False).Shape())
    shell,_=divide_face(private,axis,cuts)
    cost=0
    results=[]
    for item in explore(shell,TopAbs_FACE):
        g=TopoDS.Face_s(item)
        crop(g)
        support=B.Surface_s(g)
        pair=select(g,support)
        if pair is None:
            cost+=support.NbUPoles()*support.NbVPoles()
        else:
            z,_=pair
            fitted=surface(z['k'],z['l'],z['u'],z['v'],z['p'],[])
            replace(g,fitted,float(z['err'])+1.e-6)
            cost+=control_cost(z['p'])
        results.append(pair)
    if tolerances(shell)>.001 or not BRepCheck_Analyzer(shell).IsValid():
        raise ValueError('invalid fitted patches')
    return cost+1500*(len(results)-1),results


def install(part,face,axis,cuts):
    """Apply a band plan, propagating every new vertex to incident faces."""
    from OCP.BRepCheck import BRepCheck_Analyzer
    from OCP.TopoDS import TopoDS
    from OCP.TopTools import TopTools_IndexedMapOfShape
    from sweep_solid import explore,TopAbs_FACE,TopAbs_VERTEX,topology_counts
    from exchange_checks import tolerances

    def euler(shape):
        vertices=TopTools_IndexedMapOfShape()
        for v in explore(shape,TopAbs_VERTEX):
            vertices.Add(v)
        wires,uses=topology_counts(shape)
        if set(uses)!={2}:
            raise ValueError("split did not preserve paired edges")
        return vertices.Extent()-uses[2]+sum((2-w)*n for w,n in wires.items())

    before=euler(part)
    shell,ctx=divide_face(face,axis,cuts)
    children=[TopoDS.Face_s(f) for f in explore(shell,TopAbs_FACE)]
    for child in children:
        crop(child)
    if tolerances(shell)>.001 or not BRepCheck_Analyzer(shell).IsValid():
        raise ValueError('invalid restricted supports')
    result=ctx.Apply(part)
    if before!=euler(result):
        raise ValueError('split changed Euler characteristic')
    return result,children


def prepare(part,minimum=100000):
    """Partition only worthwhile, independent faces on a private snapshot."""
    from OCP.BRepCheck import BRepCheck_Analyzer
    from OCP.Geom import Geom_BSplineSurface
    from OCP.Standard import Standard_Failure,Standard_ConstructionError,Standard_DomainError
    from compact_step import B,TopoDS,boxes,knots,select
    from sweep_solid import explore,TopAbs_FACE,solid_structure

    original_structure=solid_structure(part)
    proposals=[]
    for i,item in enumerate(explore(part,TopAbs_FACE)):
        face=TopoDS.Face_s(item)
        s=B.Surface_s(face)
        if (not isinstance(s,Geom_BSplineSurface) or not face.Location().IsIdentity()
                or s.IsUPeriodic() or s.IsVPeriodic() or s.IsURational() or s.IsVRational()
                or max(s.UDegree(),s.VDegree())>12 or s.NbUPoles()*s.NbVPoles()<minimum):
            continue
        try:
            trim=boxes(face,True)
            if trim is None:
                continue
            layout=plan(knots(s.UKnotSequence()),knots(s.VKnotSequence()),trim)
            if layout is None:
                continue
            _,axis,cuts=layout
            single=select(face,s,tiles=True)
            cost=control_cost(single[0]['p']) if single else s.NbUPoles()*s.NbVPoles()
            if cost<minimum:
                continue
            price,_=trial(face,axis,cuts)
            if price<cost:
                proposals.append((cost-price,i,face,axis,cuts))
        except (Standard_Failure,Standard_ConstructionError,Standard_DomainError,ValueError,np.linalg.LinAlgError,FloatingPointError) as exc:
            print(f'Keeping face {i} intact after partition trial ({exc})',flush=True)

    for gain,i,face,axis,cuts in sorted(proposals,key=lambda p:(-p[0],p[1])):
        # A cut on a neighboring face can already have changed this wire.
        # Never apply an old plan to the modified face.
        if not any(item.IsSame(face) for item in explore(part,TopAbs_FACE)):
            continue
        part,children=install(part,face,axis,cuts)
        print(f'Face {i} divided into {len(children)} pieces, estimated savings '
              f'{gain} control point equivalents',flush=True)
    if solid_structure(part)!=original_structure or not BRepCheck_Analyzer(part).IsValid():
        raise ValueError('invalid partitioned reference')
    return part
