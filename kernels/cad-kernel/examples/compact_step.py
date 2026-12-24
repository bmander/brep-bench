"""Optional trim-aware STEP exchange of a private analytical sweep snapshot."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

import numpy as np
from pole_transfer import read_poles
from OCP.BRep import BRep_Builder, BRep_Tool as B
from OCP.BinTools import BinTools
from OCP.Geom import Geom_BSplineSurface
from OCP.Geom2d import Geom2d_BSplineCurve, Geom2d_Line, Geom2d_TrimmedCurve
from OCP.TopAbs import TopAbs_VERTEX, TopAbs_FORWARD, TopAbs_REVERSED
from OCP.TopLoc import TopLoc_Location
from OCP.TopoDS import TopoDS, TopoDS_Shape

import exchange_spline as fit
from sweep_solid import explore, TopAbs_EDGE, TopAbs_FACE, topology_counts, solid_structure
from trim_panels import surface


def knots(a):
    return np.array([a(i+1) for i in range(a.Length())])


def boxes(f, tight, *, allow_seams=False, arc_nets=None):
    """Enclose complete UV knot spans. Decline unsupported parameter curves.

    A seam has two coedges. Only accept it when the caller tracks both
    oriented pcurves and handles periodic translations of the wire.
    When requested, collect oriented Bernstein polygons in hull order.
    None entries represent endpoint extensions enclosed only by a box.
    Discard the collection if the wire traversal fails.
    """
    from OCP.BRepTools import BRepTools_WireExplorer
    from OCP.TopAbs import TopAbs_WIRE

    def spans(edge):
        c = B.CurveOnSurface_s(edge,f,0.,0.)
        if isinstance(c,Geom2d_TrimmedCurve):
            # The coedge range still restricts the unwrapped basis below.
            c=c.BasisCurve()
        left,right=B.Range_s(edge,f)
        if not left<right or (not allow_seams and B.IsClosed_s(edge,f)):
            return
        if isinstance(c,Geom2d_Line):
            p,q=(np.array(c.Value(t).Coord()) for t in (left,right))
            if edge.Orientation()==TopAbs_REVERSED:
                p,q=q,p
            if arc_nets is not None:
                arc_nets.append(np.array([p,q]))
            return np.array([[np.minimum(p,q),np.maximum(p,q),p,q]])
        if (not isinstance(c,Geom2d_BSplineCurve) or c.IsPeriodic() or
                c.IsRational() or c.Degree()>12):
            return
        p = c.Degree()
        a = np.array([c.Pole(j+1).Coord() for j in range(c.NbPoles())])
        t = knots(c.KnotSequence())
        if t[p]!=t[0] or t[-p-1]!=t[-1]:
            return
        # Split edges retain their parent's pcurve. Restrict the blossom
        # directly to the used range, without re-fitting the shared edge.
        partial=(left,right)!=(t[0],t[-1])
        if tight or partial or arc_nets is not None:
            lo,hi=max(left,t[0]),min(right,t[-1])
            if lo>=hi:
                return
            b=np.unique(np.r_[lo,t[(lo<t)&(t<hi)],hi])
            if tight:
                x=np.unique(np.r_[np.ravel(b[:-1,None]+np.diff(b)[:,None]*np.arange(8)/8),b[-1]])
            else:
                x=b
            g=(fit.basis(t,p,x,p)@a).reshape(-1,p+1,2)
            # OCCT can leave an endpoint a few ulps outside a clamped
            # domain. At fractional extension d the sum of absolute
            # Bernstein weights is (1+2d)^p. Enclose the extrapolated
            # arc in an extra box with its actual endpoint chord.
            for index,delta,width,param in [(0,lo-left,x[1]-x[0],left),
                                           (-1,right-hi,x[-1]-x[-2],right)]:
                if delta<=0:
                    continue
                if delta>width*1.e-5:
                    return
                q=g[index,index]
                radius=np.expm1(p*np.log1p(2*delta/width))*abs(g[index]-q).max(axis=0)
                end=c.Value(param).Coord()
                extra=np.array([end,q-radius,q+radius,q]).reshape(1,4,2)
                # Only the hull and chord are used below.
                def hull(net):
                    return np.stack((net.min(1),net.max(1),net[:,0],net[:,-1]),axis=1)
                if index==0:
                    head=hull(extra)
                else:
                    tail=hull(extra[:,::-1])
        else:
            j=np.flatnonzero(np.diff(t)>0)
            g=a[j[:,None]-p+np.arange(p+1)]
        arcs=np.stack((g.min(1),g.max(1),g[:,0],g[:,-1]),axis=1)
        if left<t[0]:
            arcs=np.concatenate((head,arcs))
        if right>t[-1]:
            arcs=np.concatenate((arcs,tail))
        if edge.Orientation()==TopAbs_REVERSED:
            arcs=arcs[::-1][:,[0,1,3,2]]
        if arc_nets is not None:
            nets=([None] if left<t[0] else [])+list(g)+([None] if right>t[-1] else [])
            if edge.Orientation()==TopAbs_REVERSED:
                nets=[None if c is None else c[::-1] for c in reversed(nets)]
            arc_nets.extend(nets)
        return arcs

    result=[]
    for shape in explore(f,TopAbs_WIRE):
        wire=TopoDS.Wire_s(shape)
        walk=BRepTools_WireExplorer(wire,f)
        loop=[]
        while walk.More():
            arc=spans(walk.Current())
            if arc is None:
                return
            loop.append(arc)
            walk.Next()
        if not loop or len(loop)!=sum(1 for _ in explore(wire,TopAbs_EDGE)):
            return
        # Include UV gaps at a shared vertex. This closes the polygon used
        # for parity even when endpoints differ at modelling tolerance.
        result.extend(loop)
        for a,b in zip(loop,loop[1:]+loop[:1]):
            q,r=a[-1,3],b[0,2]
            if arc_nets is not None:
                arc_nets.append(np.array([q,r]))
            result.append(np.array([[np.minimum(q,r),np.maximum(q,r),q,r]]))
    return np.concatenate(result) if result else None


def select(f,s,*,tiles=False):
    """Keep the original support whenever a smaller net cannot be checked."""
    k,l=s.UDegree(),s.VDegree()
    if (max(k,l)>12 or s.IsURational() or s.IsVRational() or s.IsVPeriodic()
            or s.NbUPoles()*s.NbVPoles()<=60):
        return
    periodic=s.IsUPeriodic()
    if periodic:
        s=s.Copy()
        s.Segment(*s.Bounds())
    u,v=knots(s.UKnotSequence()),knots(s.VKnotSequence())
    if u[0]!=u[k] or v[0]!=v[l] or u[-1]!=u[-1-k] or v[-1]!=v[-1-l]:
        return
    p=read_poles(s)
    src=dict(p=p,u=u,v=v,k=k,l=l)
    x,y=np.unique(u),np.unique(v)
    coarse=None if periodic else boxes(f,False)
    mask=np.ones((len(x)-1,len(y)-1),dtype=np.uint8)
    best=None
    if coarse is not None and p.size//3<500000:
        best=fit.simplify(**src,boxes=coarse)
        if best is not None:
            mask=fit.cells(x,y,coarse)

    def count():
        return (best['p'] if best else p).size//3

    if (best is None or count()>2000) and (p.size//3<400000 or periodic or max(k,l)==10):
        full=fit.unmasked(**src,periodic=periodic)
        if full is not None and full['p'].size//3<count():
            best=full
            mask.fill(1)
    if not periodic and count()>12000:
        tight=boxes(f,True)
        if tight is not None:
            reduced=fit.local_fit(**src,boxes=tight)
            if reduced is not None and reduced['p'].size//3<=count():
                best=reduced
                x,y=fit.split(u),fit.split(v)
                mask=fit.winding(x,y,tight)
    if tiles and not periodic and max(k,l)>=8 and count()>=100000:
        from patch_partition import reduce_tiles,control_cost
        tight=boxes(f,True)
        if tight is not None:
            lower=reduce_tiles(src,tight,count())
            if lower and (not best or control_cost(lower[0]['p'])<control_cost(best['p'])):
                return lower
    if not best or not mask.any():
        return
    # The nominal rectangle alone may omit the extrapolated part of
    # an edge. Charge both directions of extrapolation simultaneously.
    hull=None if periodic else boxes(f,True)
    if not periodic and hull is None:
        return
    bound=fit.audit(src,best,x,y,mask,hull)
    if not np.isfinite(bound) or bound>.0009:
        return
    # Local rounding only affects interior basis functions. The error
    # used for edge tolerances is from the unrounded two-pass fit.
    return best,bound


def replace(f,s,tol,transform=None):
    b=BRep_Builder()
    ff=TopoDS.Face_s(f.Oriented(TopAbs_FORWARD))
    old=[]
    for edge in explore(ff,TopAbs_EDGE):
        e=TopoDS.Edge_s(edge.Oriented(TopAbs_FORWARD))
        if B.IsClosed_s(e,ff) and edge.Orientation()==TopAbs_REVERSED:continue
        cs=[B.CurveOnSurface_s(e,ff,0.,0.)]
        if B.IsClosed_s(e,ff):
            cs.append(B.CurveOnSurface_s(TopoDS.Edge_s(e.Reversed()),ff,0.,0.))
        if transform is not None:
            cs=[transform(c,B.Range_s(e,ff)) for c in cs]
        old.append((e,cs,B.Range_s(e,ff)))
    for e,cs,ab in old:
        b.UpdateEdge(e,None,ff,tol)
    b.UpdateFace(ff,s,TopLoc_Location(),B.Tolerance_s(ff))
    for e,cs,ab in old:
        b.UpdateEdge(e,*cs,ff,tol)
        b.Range(e,ff,*ab)
        for v in explore(e,TopAbs_VERTEX):
            b.UpdateVertex(TopoDS.Vertex_s(v),tol)


def simplify_part(part, preserve=frozenset(), *, tiles=False, natural=False, adaptive=False, ordinary=frozenset(), panels=None, lower_grids=False, merge_spans=False):
    merged_faces = set()
    from OCP.BRepCheck import BRepCheck_Analyzer
    count=0
    worst=0.
    for i,face in enumerate(explore(part,TopAbs_FACE)):
        if i in preserve:
            continue
        f=TopoDS.Face_s(face)
        s=B.Surface_s(f)
        if not isinstance(s,Geom_BSplineSurface) or not f.Location().IsIdentity():
            continue
        try:
            planned=panels is not None and i in panels and i not in ordinary
            pair=panels[i] if planned else select(f,s,tiles=tiles)
            if adaptive and not planned and i not in ordinary:
                from adaptive_spans import alternative
                pair=alternative(f,s,pair)
            if natural and not planned and i not in ordinary:
                from contact_coordinate import optimize
                try:
                    improved=optimize(f,s,pair)
                except (ValueError,np.linalg.LinAlgError,FloatingPointError):
                    improved=None
                if improved is not None:
                    worst=max(worst,improved)
                    count+=1
                    continue
        except (np.linalg.LinAlgError,FloatingPointError):
            continue
        if lower_grids:
            from span_degree import lower
            from span_merge import merged
            native = s.NbUPoles()*s.NbVPoles()
            limit = pair[0]['p'].size//3 if pair else native
            # Each trial compares against the original chart and wires.
            # Never spend a second displacement budget on a previous fit.
            choice = None
            trial = lower(f, s) if native >= 40000 else None
            if trial is not None:
                chart, cost = trial
                size = chart.NbUPoles()*chart.NbVPoles()
                if size < limit:
                    limit = size
                    choice = (chart, cost, cost)
            coarser = None
            if merge_spans and i not in ordinary and limit >= 15000:
                try:
                    coarser = merged(f, s, limit)
                    choice = coarser or choice
                except (ValueError, np.linalg.LinAlgError, FloatingPointError):
                    pass
            if choice is not None:
                chart, edge, bound = choice
                replace(f, chart, 1.e-6+edge)
                if BRepCheck_Analyzer(f).IsValid():
                    if coarser is not None:
                        merged_faces.add(i)
                    worst = max(worst, bound)
                    count += 1
                    continue
                replace(f, s, 1.e-6)
                if not BRepCheck_Analyzer(f).IsValid():
                    raise ValueError(f'could not restore face {i}')
        if pair is None:
            continue
        z,bound=pair
        updated=surface(z['k'],z['l'],z['u'],z['v'],z['p'],[])
        if s.IsUPeriodic():
            updated.SetUPeriodic()
        replace(f,updated,float(z['err'])+1.e-6)
        if not BRepCheck_Analyzer(f).IsValid():
            replace(f,s,1.e-6)
            if not BRepCheck_Analyzer(f).IsValid():
                raise ValueError(f'could not restore face {i}')
            continue
        worst=max(worst,bound)
        count+=1
    if not BRepCheck_Analyzer(part).IsValid():
        raise ValueError('invalid compact native solid')
    print(f'Replaced {count} supports, maximum coefficient bound {worst:.9g} mm',flush=True)
    return merged_faces


def retry_contact(source,original,candidate,encoded,baseline,subdivided=()):
    """Retry from clean topology. Never publish a failed reader result."""
    from exchange_checks import neighboring_faces,unresolved_readback
    from step_export import InvalidImportedFaces
    ordinary=set()
    preserve=set()
    for stage in range(3):
        rejected=set()
        def inspect(shape,graph):
            rejected.update(unresolved_readback(shape,baseline,graph))
        try:
            candidate(source if stage==0 else original(),preserve,inspect,ordinary)
        except InvalidImportedFaces as error:
            rejected.update(error.indices)
        if not rejected:
            return
        if not rejected.isdisjoint(subdivided):
            raise InvalidImportedFaces(rejected)
        affected=neighboring_faces(encoded,rejected)
        if stage==0:
            ordinary.update(affected)
        else:
            preserve.update(affected)
        print(f'Unresolved STEP faces {sorted(rejected)}, incident set {len(affected)}',flush=True)
    raise ValueError('contact export failed STEP validation after local restoration')


def export(part,dest,snapshot=None,*,partition=False,natural=False,adaptive=False,degrees=False):
    """Only publish after independent import and topology checks."""
    adaptive=adaptive or degrees
    natural=natural or adaptive
    partition=partition or natural
    if partition:
        from patch_partition import prepare
        part=prepare(part)
        snapshot=None

    def attempt(shape,panels):
        return _exchange(shape,dest,snapshot,partition,natural,adaptive,panels)

    if degrees:
        return degree_exchange(part,attempt)
    return attempt(part,None)


def degree_exchange(part,attempt):
    """Discard rejected cuts and rebuild from untouched parent topology."""
    from OCP.BRepBuilderAPI import BRepBuilderAPI_Copy
    from step_export import InvalidImportedFaces
    from trim_degrees import prepare
    excluded=set()
    # Bound retries even if healing moves the defect to another parent.
    for _ in range(2):
        parents={}
        private=BRepBuilderAPI_Copy(part,False,False).Shape()
        try:
            segmented,panels=prepare(private,exclude=excluded,parents=parents)
            if not panels:
                break
            return attempt(segmented,panels)
        except InvalidImportedFaces as error:
            failed={parents[i] for i in error.indices if i in parents}
            if not failed:
                break
            excluded.update(failed)
            print(f'Removing cuts from parent faces {sorted(failed)}',flush=True)
        except ValueError as error:
            print(f'Abandoning degree partition after {error}',flush=True)
            break
    return attempt(part,None)


def _exchange(part,dest,snapshot,partition,natural,adaptive,panels):
    from step_export import write_step,validate
    from step_condition import condition
    from exchange_checks import native_graph, changed_faces, neighboring_faces, check_extra_uses
    wires,uses=topology_counts(part)
    structure=solid_structure(part)
    target=Path(os.environ.get('CARGO_TARGET_DIR',Path(__file__).resolve().parents[1]/'target'))
    tool=target/'release'/'examples'/('compact_points.exe' if os.name=='nt' else 'compact_points')
    if not tool.is_file():
        raise RuntimeError('build the compact_points release example')
    encoded=native_graph(part)
    with tempfile.TemporaryDirectory(dir=Path(dest).parent) as tmp:
        if snapshot is None:
            snapshot=Path(tmp)/'reference.brep'
            if not BinTools.Write_s(part,str(snapshot)):
                raise ValueError('cannot preserve native reference')
        raw=Path(tmp)/'raw.step'
        final=Path(tmp)/'compact.step'

        packed = os.environ.get("BENCHY_COMPACT_STEP") == "packed"

        merged_faces = set()

        def candidate(source,preserve=frozenset(),inspect=None,ordinary=frozenset(), *,
                      lower_grids=False, merge_spans=False):
            nonlocal merged_faces
            merged_faces = simplify_part(
                source, preserve, tiles=partition, natural=natural, adaptive=adaptive,
                ordinary=ordinary, panels=panels, lower_grids=lower_grids,
                merge_spans=merge_spans)
            # The ordinary polynomial fit reserves 0.1 micrometre. Leave
            # independently budgeted chart remaps and partitions unchanged.
            if not partition:
                condition(source)
            write_step(source,raw)
            flags = ['--packed'] if packed else []
            subprocess.run([str(tool),str(raw),str(final),*flags],check=True)
            raw.unlink()
            return validate(final,sum(wires.values()),wires,uses,structure,
                            encoded=encoded,max_tolerance=.001,inspect=inspect)

        def original():
            reference=TopoDS_Shape()
            if not BinTools.Read_s(reference,str(snapshot)) or reference.IsNull():
                raise ValueError('cannot recover native reference')
            return reference

        if natural:
            # Establish the reader's own healing on this exact partition.
            write_step(part,raw)
            baseline=validate(raw,sum(wires.values()),wires,uses,structure,encoded=encoded)
            raw.unlink()
            retry_contact(part,original,candidate,encoded,baseline,panels or ())
            os.replace(final,dest)
            return

        if packed and not partition:
            # Never retain mutations from a rejected trial. A fresh copy
            # also clears any increases in edge and vertex tolerances.
            excluded = set()
            for mode in ('merged', 'selective', 'degree', 'ordinary'):
                if mode == 'selective' and not excluded:
                    continue
                if mode == 'degree' and not merged_faces:
                    continue
                try:
                    after = candidate(part if mode == 'merged' else original(),
                                      ordinary=excluded, lower_grids=mode != 'ordinary',
                                      merge_spans=mode in ('merged', 'selective'))
                    if after == encoded:
                        break
                    if mode == 'merged':
                        # Only a successful transfer with a comparable
                        # graph can identify specific merges to undo.
                        changed = changed_faces(encoded, after) & merged_faces
                        if changed and changed != merged_faces:
                            excluded = changed
                    raise ValueError('packed spline readback changed adjacency')
                except ValueError as error:
                    if mode == 'ordinary':
                        raise
                    print(f'Rejected {mode} spline trial ({error})', flush=True)
        else:
            after = candidate(part)
        if after!=encoded and packed:
            raise ValueError('packed STEP readback changed the adjacency graph')
        if after!=encoded:
            # Compare any healing against the native reference. Its
            # tolerance does not set the limit on the delivered solid.
            reference=original()
            if not partition:
                condition(reference)
            write_step(reference,raw)
            baseline=validate(raw,sum(wires.values()),wires,uses,structure,encoded=encoded)
            raw.unlink()
            if after!=baseline:
                preserve=changed_faces(baseline,after)
                print(f'Restoring {len(preserve)} original supports after STEP healing',flush=True)
                # After restoring native supports, the reader can still
                # add a collapsed use. Require a one-vertex enclosure
                # and exact agreement for all other incidences.
                certified=False
                def inspect(shape,graph):
                    nonlocal certified
                    certified=(changed_faces(baseline,graph)<=preserve and
                               check_extra_uses(shape,baseline,graph))
                after=candidate(original(),preserve,inspect)
                if after!=baseline and not certified:
                    # A neighboring surface also contributes to edge healing.
                    # Keep the supports already restored in the first pass.
                    remaining=changed_faces(baseline,after)
                    expanded=preserve | neighboring_faces(encoded,remaining)
                    if expanded==preserve or candidate(original(),expanded)!=baseline:
                        raise ValueError('STEP healing differs from unmodified export')
        os.replace(final,dest)


if __name__=='__main__':
    part=TopoDS_Shape()
    if not BinTools.Read_s(part,sys.argv[1]) or part.IsNull():
        raise ValueError('invalid native sweep snapshot')
    export(part,sys.argv[2],sys.argv[1],partition=os.environ.get("BENCHY_PATCH_STEP")=="1",
           natural=os.environ.get("BENCHY_CONTACT_STEP")=="1",
           adaptive=os.environ.get("BENCHY_ADAPTIVE_STEP")=="1",
           degrees=os.environ.get("BENCHY_TRIM_DEGREES")=="1")
