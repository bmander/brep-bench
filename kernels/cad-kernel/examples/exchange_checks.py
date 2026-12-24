"""Compare the STEP edge graph before import and the solid after healing."""
from collections import Counter,defaultdict

from OCP.BRep import BRep_Tool
from OCP.StepShape import StepShape_ManifoldSolidBrep,StepShape_BrepWithVoids
from OCP.TopAbs import TopAbs_EDGE,TopAbs_FACE,TopAbs_VERTEX,TopAbs_WIRE
from OCP.TopTools import TopTools_IndexedMapOfShape
from OCP.TopoDS import TopoDS
from sweep_solid import explore


def graph(edges):
    """A multiset of incident faces, including seams and parallel edges."""
    return Counter(tuple(sorted(faces)) for faces in edges.values())


def native_graph(shape):
    ids=TopTools_IndexedMapOfShape()
    edges=defaultdict(list)
    collapsed=Counter()
    wires=[]
    for i,face in enumerate(explore(shape,TopAbs_FACE)):
        wires.append(sum(1 for _ in explore(face,TopAbs_WIRE)))
        for item in explore(face,TopAbs_EDGE):
            e=TopoDS.Edge_s(item)
            edges[ids.Add(e)].append(i)
            if BRep_Tool.Degenerated_s(e):
                collapsed[i]+=1
    return wires,graph(edges),collapsed


def step_graph(model):
    """Read all shell/wire/edge references before OCCT's ShapeFix stage."""
    edges=defaultdict(list)
    wires=[]
    def shell(s):
        for j in range(1,s.NbCfsFaces()+1):
            face=s.CfsFacesValue(j)
            i=len(wires)
            wires.append(face.NbBounds())
            for k in range(1,face.NbBounds()+1):
                loop=face.BoundsValue(k).Bound()
                for l in range(1,loop.NbEdgeList()+1):
                    edge=loop.EdgeListValue(l).EdgeElement()
                    edges[edge].append(i)

    # The private writer emits one solid for each B-rep item. A model
    # may have millions of Cartesian points. Start from representation
    # items instead of materializing every entity in Python.
    from OCP.StepShape import StepShape_AdvancedBrepShapeRepresentation
    for i in range(1,model.NbEntities()+1):
        rep=model.Value(i)
        if isinstance(rep,StepShape_AdvancedBrepShapeRepresentation):
            for j in range(1,rep.NbItems()+1):
                item=rep.ItemsValue(j)
                if isinstance(item,StepShape_ManifoldSolidBrep):
                    shell(item.Outer())
                    if isinstance(item,StepShape_BrepWithVoids):
                        for k in range(1,item.NbVoids()+1):
                            shell(item.VoidsValue(k).ClosedShellElement())
            break
    if not wires:
        raise ValueError("expected an advanced STEP solid")
    return wires,graph(edges)


def tolerances(shape):
    return max([BRep_Tool.Tolerance_s(TopoDS.Edge_s(e)) for e in explore(shape,TopAbs_EDGE)]
               +[BRep_Tool.Tolerance_s(TopoDS.Vertex_s(v)) for v in explore(shape,TopAbs_VERTEX)])


def changed_faces(before,after):
    """Faces implicated by an importer adjacency or degeneracy change."""
    if len(before[0])!=len(after[0]):
        raise ValueError('STEP healing changed the face count')
    faces={i for i,(a,b) in enumerate(zip(before[0],after[0])) if a!=b}
    for left,right in ((before,after),(after,before)):
        for incident in left[1]-right[1]:
            faces.update(incident)
        faces.update(left[2]-right[2])
    return faces


def neighboring_faces(encoded,changed):
    """Expand one step in the unhealed graph, including periodic seams."""
    return set(changed).union(*(set(incident) for incident in encoded[1]
                                if not changed.isdisjoint(incident)))


def collapsed_bound(face,edge):
    """Enclose an imported, topologically degenerate use at one vertex."""
    import numpy as np
    from OCP.Geom import Geom_BSplineSurface
    from OCP.Geom2d import Geom2d_Line, Geom2d_BSplineCurve
    from OCP.TopoDS import TopoDS
    from exchange_spline import basis,tensor
    f=TopoDS.Face_s(face)
    verts=[TopoDS.Vertex_s(v) for v in explore(edge,TopAbs_VERTEX)]
    if len(verts)!=2 or not verts[0].IsSame(verts[1]) or not BRep_Tool.Degenerated_s(edge):
        return np.inf
    vertex=BRep_Tool.Pnt_s(verts[0]).Coord()
    support=BRep_Tool.Surface_s(f)
    if (not isinstance(support,Geom_BSplineSurface) or support.IsUPeriodic()
            or support.IsVPeriodic() or support.IsURational() or support.IsVRational()
            or max(support.UDegree(),support.VDegree())>12):
        return np.inf
    c=BRep_Tool.CurveOnSurface_s(edge,f,0.,0.)
    a,b=BRep_Tool.Range_s(edge,f)
    if isinstance(c,Geom2d_Line):
        pts=np.array([c.Value(a).Coord(),c.Value(b).Coord()])
    elif isinstance(c,Geom2d_BSplineCurve) and not c.IsPeriodic():
        if a<c.FirstParameter() or b>c.LastParameter():
            return np.inf
        pts=np.array([c.Pole(i+1).Coord() for i in range(c.NbPoles())])
    else:
        return np.inf
    # Restrict the support to every knot cell in the UV hull. A line
    # parallel to one parameter is enclosed by a thin nonempty strip.
    maps=[]
    growth=1.
    for axis,(knots,k) in enumerate(((support.UKnotSequence(),support.UDegree()),
                                     (support.VKnotSequence(),support.VDegree()))):
        t=np.array([knots(i+1) for i in range(knots.Length())])
        l,h=pts[:,axis].min(),pts[:,axis].max()
        # A tiny imported segment may extend past the last knot. Include
        # enough of the terminal polynomial for a well-conditioned
        # extrapolation bound, even if the entire segment is outside.
        from exchange_spline import extension
        outside=max(t[k]-l,h-t[-k-1],0.)
        pad=max(max(abs(l),abs(h),1.)*1.e-12,32*k*outside)
        limits=np.array([[l,h]])
        l,h=max(l-pad,t[k]),min(h+pad,t[-k-1])
        grid=np.unique(np.r_[l,t[(l<t)&(t<h)],h])
        if len(grid)<2:
            return np.inf
        growth*=extension(grid,k,limits).max()
        maps.append(basis(t,k,grid,k))
    # A degenerate use normally touches a single knot cell. Only fetch
    # controls that occur in the two sparse restriction matrices.
    rows,cols=[np.unique(m.indices) for m in maps]
    net=np.array([[support.Pole(int(i)+1,int(j)+1).Coord() for j in cols] for i in rows])
    local=tensor(maps[0][:,rows],maps[1][:,cols],net)
    return growth*np.sqrt(3)*np.max(abs(local-vertex))


def unresolved_readback(part,baseline,after):
    """Localize unexplained incidence changes and bound every extra use."""
    if baseline[0]!=after[0] or baseline[1]-after[1] or baseline[2]-after[2]:
        return changed_faces(baseline,after)
    added=after[2]-baseline[2]
    if after[1]-baseline[1]!=Counter({(i,):n for i,n in added.items()}):
        return changed_faces(baseline,after)
    seen=Counter()
    failed=set()
    for i,face in enumerate(explore(part,TopAbs_FACE)):
        if i not in added:
            continue
        for item in explore(face,TopAbs_EDGE):
            e=TopoDS.Edge_s(item)
            if BRep_Tool.Degenerated_s(e):
                seen[i]+=1
                bound=collapsed_bound(face,e)
                print(f'Imported degenerate edge on face {i}, vertex enclosure {bound:.9g} mm')
                if not bound<=.001:
                    failed.add(i)
    return failed | {i for i in added if seen[i]!=after[2][i]}


def check_extra_uses(part,baseline,after):
    return not unresolved_readback(part,baseline,after)
