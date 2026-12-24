"""Compile local polynomial height charts into a shared-edge OCCT shell."""
import numpy as np
from OCP.BRep import BRep_Tool as B,BRep_Builder
from OCP.BRepTools import BRepTools_WireExplorer
from OCP.TopoDS import TopoDS,TopoDS_Shell,TopoDS_Wire,TopoDS_Face
from OCP.TopAbs import TopAbs_WIRE,TopAbs_REVERSED,TopAbs_FORWARD
from sweep_solid import explore,TopAbs_FACE,TopAbs_EDGE,topology_counts
from scipy.interpolate import make_interp_spline
from scipy.optimize import brentq
from compact_step import knots
from trim_panels import surface,array,knots as kv
from OCP.Geom import Geom_BSplineCurve
from OCP.Geom2d import Geom2d_BSplineCurve
from OCP.gp import gp_Pnt,gp_Pnt2d
from OCP.TColgp import TColgp_Array1OfPnt,TColgp_Array1OfPnt2d
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge,BRepBuilderAPI_MakeVertex
from OCP.BRepCheck import BRepCheck_Analyzer
from dataclasses import dataclass
from functools import cached_property
from OCP.TopExp import TopExp
from OCP.GeomConvert import GeomConvert_BSplineCurveToBezierCurve
from OCP.Geom2d import Geom2d_TrimmedCurve
from numpy.polynomial.chebyshev import chebvander
from math import comb
import ctypes as ct


def wires(f):
    for wi in explore(f,TopAbs_WIRE):
        we=BRepTools_WireExplorer(TopoDS.Wire_s(wi),f)
        a=[]
        while we.More():
            a.append(we.Current());we.Next()
        yield a

@dataclass(eq=False)
class Node:
    uv: np.ndarray
    point: np.ndarray

    @cached_property
    def vertex(self):
        return BRepBuilderAPI_MakeVertex(gp_Pnt(*self.point)).Vertex()


class Arc:
    """A parent curve with all cut stations shared by both incident panels."""
    def __init__(self,a,b,l,r,xyz,uv,stations=()):
        self.nodes={l:a,r:b}
        self.xyz=xyz
        self.uv=uv
        self.stations=np.unique(np.r_[l,stations,r])
        self.edges={}

    def point(self,t):
        if t in self.nodes:return self.nodes[t]
        q=self.uv(t)
        return Node(q,np.asarray(self.xyz.Value(t).Coord()) if self.xyz else None)


@dataclass
class Use:
    arc: Arc
    l: float
    r: float

    @property
    def start(self):return self.arc.nodes[self.l]

    @property
    def end(self):return self.arc.nodes[self.r]

    def parts(self):
        inner=sorted((t for t in self.arc.nodes if min(self.l,self.r)<t<max(self.l,self.r)),reverse=self.r<self.l)
        return [Use(self.arc,l,r) for l,r in zip([self.l]+inner,inner+[self.r])]


def boundary(face):
    rings=list(wires(face))
    if len(rings)!=1:raise ValueError('expected one boundary circuit')
    edges=[];nodes=[];data=[]
    for e in rings[0]:
        pc=B.CurveOnSurface_s(e,face,0.,0.)
        l,r=B.Range_s(e,face)
        if B.Degenerated_s(e):
            if not TopExp.FirstVertex_s(e).IsSame(TopExp.LastVertex_s(e)):
                raise ValueError('distinct degenerate endpoints')
            continue
        c=B.Curve_s(e,0.,0.)
        if not isinstance(c,Geom_BSplineCurve) or c.IsRational() or c.IsPeriodic():
            raise ValueError('expected clamped polynomial edge')
        if e.Orientation()==TopAbs_REVERSED:l,r=r,l
        v=TopExp.FirstVertex_s(e,True)
        nodes.append(Node(np.array(pc.Value(l).Coord()),np.array(B.Pnt_s(v).Coord())))
        data.append((c,pc,l,r,e,v))
    for a,b,(c,pc,l,r,e,v) in zip(nodes,nodes[1:]+nodes[:1],data):
        if np.linalg.norm(b.uv-pc.Value(r).Coord())>1.e-6:raise ValueError('discontinuous UV loop')
        if max(np.linalg.norm(x.point-c.Value(t).Coord()) for x,t in [(a,l),(b,r)])>1.e-5:
            raise ValueError('edge and vertex disagree')
        basis=pc.BasisCurve() if isinstance(pc,Geom2d_TrimmedCurve) else pc
        knots2=knots(basis.KnotSequence()) if isinstance(basis,Geom2d_BSplineCurve) else []
        stations=np.unique(np.r_[knots2,knots(c.KnotSequence()),l,r])
        # Bracket crossings at knots and midpoints. This assumes transverse
        # cuts with at most one crossing per sampled subinterval.
        stations=np.r_[stations,(stations[1:]+stations[:-1])/2]
        arc=Arc(a,b,l,r,c,lambda t,f=pc: np.array(f.Value(t).Coord()),stations)
        arc.original=e
        arc.start_vertex=v
        edges.append(Use(arc,l,r))
    return edges


def loops(uses):
    out={e.start:e for e in uses}
    if len(out)!=len(uses):raise ValueError('branching trim')
    while out:
        start=next(iter(out));v=start
        ring=[]
        while True:
            if v not in out:raise ValueError('unpaired crossing')
            e=out.pop(v);ring.append(e);v=e.end
            if v is start:break
        yield ring


def split(ring,cut,s):
    key,axis,offset=cut
    plane=key=='space'
    if plane:axis=np.array(axis)
    pieces=[[],[]]
    hits=[]
    for e in ring:
        arc=e.arc
        def value(t):
            if plane:
                p=arc.xyz.Value(t).Coord() if arc.xyz else s.Value(*arc.uv(t)).Coord()
                return np.dot(axis,p)-offset
            return arc.uv(t)[axis]-offset
        lo,hi=sorted((e.l,e.r))
        st=arc.stations
        t=np.r_[lo,st[(lo<st)&(st<hi)],hi]
        z=np.array([value(x) for x in t])
        if min(abs(z[0]),abs(z[-1]))<1.e-12:
            raise ValueError('cut coincides with a vertex')
        roots=[]
        for j in np.where((z[:-1]<0)!=(z[1:]<0))[0]:
            a=brentq(value,t[j],t[j+1],xtol=1.e-14)
            node=arc.point(a)
            if node.point is None:node.point=np.array(s.Value(*node.uv).Coord())
            # Opposite branches can land on the same T-junction a few
            # ulps apart. Only reuse an existing cut of this very arc.
            for old,other in arc.nodes.items():
                if (lo<old<hi and abs(old-a)<1.e-11*(hi-lo)
                        and np.linalg.norm(node.point-other.point)<1.e-9):
                    node,a=other,old
                    break
            arc.nodes[a]=node
            roots.append(a);hits.append(node)
        if e.r<e.l:roots.reverse()
        for l,r in zip([e.l]+roots,roots+[e.r]):
            pieces[int(value((l+r)/2)>0)].append(Use(arc,l,r))
    if len(hits)%2:raise ValueError('odd cut incidence')
    if plane and hits:
        if len(hits)!=2:raise ValueError('non-simple plane section')
        free=int(np.argmax(abs(hits[0].uv-hits[1].uv)))
    elif hits:
        free=1-axis
        hits.sort(key=lambda v:v.uv[free])
    exits={e.end for e in pieces[0]}
    for a,b in zip(hits[::2],hits[1::2]):
        if b in exits:a,b=b,a
        if a not in exits or b in exits:raise ValueError('nonalternating trim')
        def uv(t,a=a,b=b):
            q=(1-t)*a.uv+t*b.uv
            if plane and t!=0. and t!=1.:
                j=1-free
                bounds=s.Bounds()[2*j:2*j+2]
                def residual(x):
                    q[j]=x
                    return np.dot(axis,s.Value(*q).Coord())-offset
                q[j]=brentq(residual,*bounds,xtol=2.e-14)
            return q
        arc=Arc(a,b,0.,1.,None,uv,np.linspace(0.,1.,33) if plane else ())
        pieces[0].append(Use(arc,0.,1.))
        pieces[1].append(Use(arc,1.,0.))
    return [list(loops(u)) for u in pieces]


def partition(face,model,outer=None):
    s=B.Surface_s(face)
    nodes=iter(model['tree'])
    panels=[]
    def visit(rings):
        node=next(nodes)
        if node[0]=='leaf':
            panels.extend((node[1],ring) for ring in rings)
            return
        key,j,x=node
        if key=='uv':x=model['lo'][j]+model['span'][j]*x
        elif key!='space':raise ValueError('unknown split')
        groups=[[],[]]
        for ring in rings:
            for bucket,children in zip(groups,split(ring,(key,j,x),s)):
                bucket.extend(children)
        for group in groups:visit(group)
    visit([outer if outer is not None else boundary(face)])
    if next(nodes,None) is not None:raise ValueError('unused partition')
    return [(j,[e for u in ring for e in u.parts()]) for j,ring in panels]


def seam(arc,l,r,s):
    # Constant UV cuts have an exact isocurve on the native reference.
    # Keep all original breaks during the first closure test.
    a,b=arc.nodes[l],arc.nodes[r]
    delta=b.uv-a.uv
    ax=int(np.argmin(abs(delta)))
    if abs(delta[ax])<1.e-13:
        c=(s.UIso if ax==0 else s.VIso)(a.uv[ax])
        c.Segment(*sorted((a.uv[1-ax],b.uv[1-ax])))
        if delta[1-ax]<0:c.Reverse()
        c.SetPole(1,gp_Pnt(*a.point))
        c.SetPole(c.NbPoles(),gp_Pnt(*b.point))
        return c
    # Free-form intersection with a cutting plane. Use the same curve
    # on both sides, refining against independent section roots.
    def points(v):return np.array([s.Value(*arc.uv(t)).Coord() for t in v])
    x=np.linspace(l,r,13)
    for _ in range(18):
        p=points(x)
        p[0],p[-1]=a.point,b.point
        f=make_interp_spline(x,p,k=5)
        v=x[:-1,None]+np.diff(x)[:,None]*[.2,.5,.8]
        err=np.linalg.norm(points(v.ravel())-f(v.ravel()),axis=1).reshape(v.shape)
        bad=err.max(1)>2.e-6
        if not bad.any():
            return Geom_BSplineCurve(array(TColgp_Array1OfPnt,f.c,lambda q:gp_Pnt(*q)),*kv(f.t),f.k)
        x=np.sort(np.r_[x,v[bad,1]])
    raise ValueError('plane section did not converge')


def make_edge(use,s,builder):
    arc=use.arc
    l,r=sorted((use.l,use.r))
    if (l,r) not in arc.edges:
        if arc.xyz:
            c=arc.xyz.Copy()
            c.Segment(l,r)
        else:
            c=seam(arc,l,r,s)
        a,b=arc.nodes[l],arc.nodes[r]
        for node,t in ((a,c.FirstParameter()),(b,c.LastParameter())):
            gap=np.linalg.norm(node.point-c.Value(t).Coord())
            if gap>1.e-5:raise ValueError(f'endpoint gap {gap}')
            builder.UpdateVertex(node.vertex,float(gap+1.e-7))
        maker=BRepBuilderAPI_MakeEdge(c,a.vertex,b.vertex)
        if not maker.IsDone():raise ValueError((maker.Error(),a.uv,b.uv,np.linalg.norm(a.point-b.point),B.Tolerance_s(a.vertex),B.Tolerance_s(b.vertex)))
        edge=maker.Edge()
        poles=np.array([c.Pole(i+1).Coord() for i in range(c.NbPoles())])
        bez=GeomConvert_BSplineCurveToBezierCurve(c)
        spans=np.array([[q.Pole(j+1).Coord() for j in range(q.NbPoles())]
                        for q in (bez.Arc(i+1) for i in range(bez.NbArcs()))])
        arc.edges[l,r]=edge,poles,spans,knots(c.KnotSequence()),c.Degree()
    return arc.edges[l,r]


def chart(patch):
    origin,frame,center,scale=[np.array(patch[key]) for key in ('origin','frame','center','scale')]
    k,l=patch['degrees']
    if k!=l or not 1<=k<=10 or np.any(scale<=0.) or not np.allclose(frame.T@frame,np.eye(3),rtol=0.,atol=1.e-12):
        raise ValueError('incompatible frame')
    coeff=np.reshape(patch['coefficients'],(k+1,k+1))
    def project(p):return ((p-origin)@frame[:,:2]-center)/scale
    return origin,frame,center,scale,k,coeff,project


def graph_net(k,coeff,lo,hi):
    # Chebyshev to Bernstein by a univariate change of basis in each direction.
    t=np.linspace(0.,1.,k+1)
    b=np.column_stack([comb(k,j)*t**j*(1-t)**(k-j) for j in range(k+1)])
    x,y=[np.linalg.solve(b,chebvander(a+(z-a)*t,k)) for a,z in zip(lo,hi)]
    return np.ascontiguousarray(x@coeff@y.T)


def enclosure(kernel,k,h,xy,z):
    net=np.ascontiguousarray(np.dstack((xy,z)),float)
    h=np.ascontiguousarray(h,dtype=float)
    if h.shape!=(k+1,k+1) or net.ndim!=3 or net.shape[-1]!=3:
        raise ValueError('invalid polynomial coefficient buffer')
    fn=kernel.trim_graph_bound
    fn.argtypes=[ct.c_size_t,ct.c_void_p,ct.c_size_t,ct.c_size_t,ct.c_void_p]
    fn.restype=ct.c_double
    return fn(k,h.ctypes.data,net.shape[1]-1,len(net),net.ctypes.data)


def refit_support(s,ring,edges,patch,kernel,target=.0007):
    """Recheck interior and boundary data before accepting a local degree."""
    from contact_complexity import design
    origin,frame,center,scale,k,coeff,project=chart(patch)
    # Keep the original in-plane coordinate system and the entire wire.
    allpoints=np.vstack([row[1] for row in edges])
    projected=project(allpoints)
    lo,hi=projected.min(0)-1.e-6,projected.max(0)+1.e-6
    start=np.vstack([u.start.uv for u in ring])
    x,y=np.linspace(start.min(0),start.max(0),49).T
    # Screen with reference positions inside the polygonal circuit.
    path=[]
    for u in ring:
        a=u.arc
        steps=a.stations[(min(u.l,u.r)<a.stations)&(a.stations<max(u.l,u.r))]
        if u.r<u.l:steps=steps[::-1]
        path.append(u.start.uv)
        path.extend(a.uv(t) for t in steps)
    uv=np.asarray(path)
    x0,y0=uv.T;x1,y1=np.roll(uv,-1,axis=0).T
    inside=[]
    for v in y:
        cross=(y0>v)!=(y1>v)
        hits=np.sort(x0[cross]+(v-y0[cross])*(x1[cross]-x0[cross])/(y1[cross]-y0[cross]))
        inside.extend(s.Value(u,v).Coord() for u in x[np.searchsorted(hits,x)%2==1])
    if not inside:raise ValueError('no interior samples for local refit')
    points=[np.asarray(inside)]
    for _,_,spans,_,d in edges:
        t=np.linspace(0,1,5)
        b=np.column_stack([comb(d,j)*t**j*(1-t)**(d-j) for j in range(d+1)])
        points.append((b@spans).reshape(-1,3))
    samples=np.vstack(points)
    xy=project(samples);z=(samples-origin)@frame[:,2]
    for degree in range(k,min(k+5,11)):
        a=design(xy,(degree,degree))
        # Increase the influence of the worst residuals without hiding
        # the undamped uniform maximum on the full set.
        weight=np.ones(len(z))
        for attempt in range(4):
            net=np.linalg.lstsq(a*weight[:,None],z*weight,rcond=1.e-10)[0]
            residual=abs(a@net-z)
            if residual.max()<=target:
                coeff=net.reshape(degree+1,degree+1)
                h=graph_net(degree,coeff,lo,hi)
                edge_error=max(enclosure(kernel,degree,h,(project(q)-lo)/(hi-lo),
                                         (q-origin)@frame[:,2]) for _,_,q,_,_ in edges)
                if edge_error<=target:
                    return dict(patch,degrees=[degree,degree],coefficients=net.tolist())
            weight*=np.maximum(1.,residual/target)**.5
    raise ValueError('no local degree met the seam budget')


def assemble(face,model,kernel,*,limit=.001,diagnostic=False,refits=None,outer=None):
    if not 0.<limit<=.001:
        raise ValueError('invalid edge tolerance budget')
    s=B.Surface_s(face)
    rings=partition(face,model,outer)
    builder=BRep_Builder()
    shell=TopoDS_Shell()
    builder.MakeShell(shell)
    stats=[]
    for _,ring in rings:
        for use in ring:make_edge(use,s,builder)
    for index,(j,ring) in enumerate(rings):
        origin,frame,center,scale,k,coeff,project=chart(model['charts'][j])
        edges=[make_edge(e,s,builder) for e in ring]
        points=np.vstack([project(row[1]) for row in edges])
        lo,hi=points.min(0)-1.e-6,points.max(0)+1.e-6
        h=graph_net(k,coeff,lo,hi)
        grid=np.linspace(lo,hi,k+1)*scale+center
        net=origin+grid[:,None,0,None]*frame[:,0]+grid[None,:,1,None]*frame[:,1]+h[:,:,None]*frame[:,2]
        def exceeds():
            return any(enclosure(kernel,k,h,(project(spans)-lo)/(hi-lo),
                       (spans-origin)@frame[:,2])+3.e-7>limit for _,_,spans,_,_ in edges)
        if refits is not None and exceeds():
            if sum(id_==j for id_,_ in rings)>1:
                raise ValueError('joint refit of disconnected chart required')
            new=refit_support(s,ring,edges,model['charts'][j],kernel)
            refits[j]=new
            origin,frame,center,scale,k,coeff,project=chart(new)
            h=graph_net(k,coeff,lo,hi)
            grid=np.linspace(lo,hi,k+1)*scale+center
            net=origin+grid[:,None,0,None]*frame[:,0]+grid[None,:,1,None]*frame[:,1]+h[:,:,None]*frame[:,2]
        sheet=surface(k,k,*[np.repeat([a,b],k+1) for a,b in zip(lo,hi)],net,[])
        f=TopoDS_Face()
        builder.MakeFace(f,sheet,1.e-7)
        wire=TopoDS_Wire()
        builder.MakeWire(wire)
        area=0.
        worst=0.
        for use,(edge,poles,spans,t,d) in zip(ring,edges):
            xy=project(poles)
            curve=Geom2d_BSplineCurve(array(TColgp_Array1OfPnt2d,xy,lambda q:gp_Pnt2d(*q)),*kv(t),d)
            check=(project(spans)-lo)/(hi-lo)
            err=enclosure(kernel,k,h,check,(spans-origin)@frame[:,2])
            if not np.isfinite(err):raise ValueError('nonfinite seam gap')
            worst=max(worst,err)
            if diagnostic and err>.00065: print("miss",j,err,use.start.uv,use.end.uv,use.arc.xyz is None,flush=True)
            if err+3.e-7>limit:raise ValueError(f'chart {j} edge error {err}')
            tol=float(err+2.e-7)
            builder.UpdateEdge(edge,curve,f,tol)
            for t0 in (use.l,use.r):
                builder.UpdateVertex(use.arc.nodes[t0].vertex,tol+1.e-7)
            if use.r<use.l:
                edge=TopoDS.Edge_s(edge.Reversed())
                xy=xy[::-1]
            area+=np.sum(xy[:-1,0]*xy[1:,1]-xy[:-1,1]*xy[1:,0])
            builder.Add(wire,edge)
        wire.Closed(True)
        if area<0:wire.Reverse()
        builder.Add(f,wire)
        if area<0:f.Reverse()
        if face.Orientation()==TopAbs_REVERSED:f.Reverse()
        builder.Add(shell,f)
        stats.append((j,len(ring),worst,area))
        if diagnostic:print('chart',index,j,len(ring),worst,area,flush=True)
    if not stats or not BRepCheck_Analyzer(shell).IsValid():
        raise ValueError('invalid graph shell')
    return shell,stats


def install(part,face,model,kernel,refits):
    """Replace one disk and propagate its split edges to incident wires.

    Work on a private B-rep. This updates vertex tolerances in place.
    Validate the resulting solid and STEP before publishing either.
    """
    from OCP.ShapeBuild import ShapeBuild_ReShape
    source=TopoDS.Face_s(face.Oriented(TopAbs_FORWARD))
    outer=boundary(source)
    for use in outer:
        use.start.vertex=use.arc.start_vertex
    shell,stats=assemble(source,model,kernel,refits=refits,outer=outer)
    builder=BRep_Builder()
    ctx=ShapeBuild_ReShape()
    for use in outer:
        arc=use.arc
        original=TopoDS.Edge_s(arc.original.Oriented(TopAbs_FORWARD))
        neighbors=[TopoDS.Face_s(f) for f in explore(part,TopAbs_FACE)
                   if not f.IsSame(source) and any(item.IsSame(original) for item in explore(f,TopAbs_EDGE))]
        if len(neighbors)!=1:raise ValueError('expected one neighbor')
        adj=neighbors[0]
        pc=B.CurveOnSurface_s(original,adj,0.,0.)
        if isinstance(pc,Geom2d_TrimmedCurve):pc=pc.BasisCurve()
        wire=TopoDS_Wire()
        builder.MakeWire(wire)
        for (l,r),(new,*_) in sorted(arc.edges.items()):
            p=pc.Copy()
            if isinstance(p,Geom2d_BSplineCurve) and not p.IsPeriodic():
                p.Segment(l,r)
            builder.UpdateEdge(new,p,adj,B.Tolerance_s(original))
            builder.Add(wire,new)
        ctx.Replace(original,wire)
    ctx.Replace(source,shell)
    result=ctx.Apply(part)
    if set(topology_counts(result)[1])!={2}:
        raise ValueError('graph insertion left unpaired edges')
    return result,stats
