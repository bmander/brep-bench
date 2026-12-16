"""Group disjoint closed shells of a regularized sweep into OCCT solids.

The trim arrangement must already have resolved intersections. Classifying
witnesses can detect inconsistent nesting but cannot prove disjointness.
"""
from collections import Counter

import numpy as np
from OCP.BRep import BRep_Builder, BRep_Tool
from OCP.BRepCheck import BRepCheck_Analyzer, BRepCheck_Shell, BRepCheck_NoError
from OCP.BRepClass3d import BRepClass3d_SolidClassifier
from OCP.TopAbs import TopAbs_FACE, TopAbs_SOLID, TopAbs_VERTEX, TopAbs_SHELL, TopAbs_OUT, TopAbs_IN
from OCP.TopAbs import TopAbs_WIRE, TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopTools import TopTools_IndexedMapOfShape
from OCP.TopoDS import TopoDS, TopoDS_Solid, TopoDS_Compound
from OCP.gp import gp_Pnt, gp_Lin, gp_Dir
from OCP.Bnd import Bnd_Box
from OCP.BRepBndLib import BRepBndLib
from OCP.IntCurvesFace import IntCurvesFace_Intersector
from OCP.IntCurveSurface import IntCurveSurface_Out, IntCurveSurface_In
from trim_sampling import slabs


def explore(shape,kind):
    exp = TopExp_Explorer(shape,kind)
    while exp.More():
        yield exp.Current()
        exp.Next()


def topology_counts(shape):
    """Count wires per face and uses per edge, ignoring edge orientation."""
    wires = Counter(sum(1 for _ in explore(face, TopAbs_WIRE))
                    for face in explore(shape, TopAbs_FACE))
    ids = TopTools_IndexedMapOfShape()
    uses = Counter(ids.Add(edge) for edge in explore(shape, TopAbs_EDGE))
    return wires, Counter(uses.values())


def check_shell(shell):
    check = BRepCheck_Shell(shell)
    if (not BRep_Tool.IsClosed_s(shell) or check.Closed()!=BRepCheck_NoError
            or check.Orientation()!=BRepCheck_NoError):
        raise ValueError('incomplete or misoriented shell')


def solid_structure(shape):
    counts = []
    for solid in explore(shape,TopAbs_SOLID):
        shells = list(explore(solid,TopAbs_SHELL))
        if not shells:
            raise ValueError('empty swept solid')
        for shell in shells:
            check_shell(TopoDS.Shell_s(shell))
        if infinity(solid,ShellRays(solid)) != TopAbs_OUT:
            raise ValueError('unbounded swept solid')
        counts.append(len(shells))
    if sum(counts)!=sum(1 for _ in explore(shape,TopAbs_SHELL)):
        raise ValueError('unassigned shell')
    return sorted(counts)


def infinity(part, rays):
    state = rays.classify(None)
    if state is None:
        test = BRepClass3d_SolidClassifier(part)
        test.PerformInfinitePoint(1.e-6)
        state = test.State()
    return state


class ShellRays:
    """First crossing from a point, or from both ends of a line at infinity.

    Only accept two agreeing transverse face-interior crossings. A tied
    hit, a missed line or a singular intersection needs a different line
    or the full classifier. See SweepTrim.firstCrossing.
    """
    directions = [gp_Dir(*xyz) for xyz in (
        (1.,.123,.345),(.345,1.,.123),(.123,.345,1.),
        (.345,1.,-.123),(.123,-.345,1.),(1.,-.123,.345))]

    def __init__(self, shell):
        self.faces = [TopoDS.Face_s(f) for f in explore(shell, TopAbs_FACE)]
        self.cache = {}
        boxes = []
        for face in self.faces:
            box = Bnd_Box()
            BRepBndLib.Add_s(face, box, False)
            if box.IsVoid() or box.IsOpen():
                self.bounds = None
                return
            box.Enlarge(1.e-6)
            boxes.append(box.Get())
        if not boxes or not np.isfinite(boxes).all():
            self.bounds = None
            return
        self.bounds = np.asarray(boxes).reshape(-1, 2, 3)
        self.center = (self.bounds[:,0].min(0)+self.bounds[:,1].max(0))*.5

    def inside(self, point):
        return self.classify(point)==TopAbs_IN

    def classify(self, point, reverse=False):
        if self.bounds is None:
            return None
        exterior = point is None
        if exterior:
            point = self.center
        elif (np.any(point < self.bounds[:,0].min(0)) or
              np.any(point > self.bounds[:,1].max(0))):
            return TopAbs_OUT
        intervals = slabs(point, [d.Coord() for d in self.directions], self.bounds)
        if intervals is None:
            return None
        lo, hi = intervals.transpose(2,0,1)
        counts = (lo<=hi).sum(1)
        for j in counts.argsort():
            if not counts[j]:
                continue
            d = self.directions[j]
            left = self.first(point, d, lo[j], hi[j], exterior)
            if left is None:
                continue
            right = self.first(point, d.Reversed(), -hi[j], -lo[j], exterior)
            if left == right:
                return TopAbs_IN if left != reverse else TopAbs_OUT
            if right is not None:
                return None
        return None

    def first(self, point, direction, lo, hi, exterior):
        tol = 1.e-6
        ray = gp_Lin(gp_Pnt(*point), direction)
        ids = np.flatnonzero(lo<=hi) if exterior else np.flatnonzero((lo<=hi) & (hi>=-tol))
        best = np.inf
        leaving = None
        for i in ids[np.argsort(lo[ids])]:
            if lo[i] > best+tol:
                break
            if i not in self.cache:
                self.cache[i] = IntCurvesFace_Intersector(self.faces[i],tol)
            face = self.cache[i]
            # Start before the first possible hit, even for negative
            # line parameters when approaching from infinity.
            face.Perform(ray, lo[i]-tol if exterior else -tol, min(hi[i],best)+tol)
            if not face.IsDone() or face.IsParallel():
                return None
            for k in range(1,face.NbPnt()+1):
                t = face.WParameter(k)
                if not np.isfinite(t) or (not exterior and t<=tol) or abs(t-best)<=tol:
                    return None
                if t<best:
                    hit = face.Transition(k)
                    if face.State(k)!=TopAbs_IN or hit not in (IntCurveSurface_In,IntCurveSurface_Out):
                        return None
                    best = t
                    leaving = hit==IntCurveSurface_Out
        return leaving


def assemble(shape, *, before_validation=None):
    shells = [TopoDS.Shell_s(q) for q in explore(shape,TopAbs_SHELL)]
    if not shells:
        raise ValueError('empty shell set')
    builder = BRep_Builder()

    def solid(boundaries):
        part = TopoDS_Solid()
        builder.MakeSolid(part)
        for shell in boundaries:
            builder.Add(part,shell)
        return part

    # Orient each shell as the boundary of a bounded region, then
    # identify its containers independently of its input orientation.
    witnesses,oriented,indices = [],[],[]
    for shell in shells:
        check_shell(shell)
        shell.Closed(True)
        rays = ShellRays(shell)
        outside = infinity(solid([shell]),rays)
        if outside not in (TopAbs_IN,TopAbs_OUT):
            raise ValueError('inconsistent shell orientation')
        flip = outside==TopAbs_IN
        oriented.append(shell.Reversed() if flip else shell)
        indices.append((rays,flip))
        vertices = explore(shell,TopAbs_VERTEX)
        p = np.array([BRep_Tool.Pnt_s(TopoDS.Vertex_s(v)).Coord() for v in vertices])
        if not len(p):
            raise ValueError('no vertex for shell classification')
        witnesses.append(p[np.unique(np.r_[p.argmin(0),p.argmax(0)])])

    tests = {}
    parents = [set() for _ in shells]
    for i,pts in enumerate(witnesses):
        for j,(rays,flip) in enumerate(indices):
            if i==j:
                continue
            states = set()
            for pt in pts:
                state = rays.classify(pt,flip)
                if state is None:
                    if j not in tests:
                        tests[j] = BRepClass3d_SolidClassifier(solid([oriented[j]]))
                    tests[j].Perform(gp_Pnt(*pt),1.e-6)
                    state = tests[j].State()
                states.add(state)
            if states=={TopAbs_IN}:
                parents[i].add(j)
            elif states!={TopAbs_OUT}:
                raise ValueError(f'ambiguous shell nesting {i} {j} {states}')

    # In a containment forest the ancestors have consecutive depths,
    # and every ancestor's containers also contain this shell.
    for ancestors in parents:
        if (sorted(len(parents[j]) for j in ancestors)!=list(range(len(ancestors)))
                or any(not parents[j]<ancestors for j in ancestors)):
            raise ValueError('inconsistent shell containment')
    result = TopoDS_Compound()
    builder.MakeCompound(result)
    for i,outer in enumerate(oriented):
        if len(parents[i])%2:
            continue
        inner = [s.Reversed() for j,s in enumerate(oriented) if parents[j]==parents[i]|{i}]
        builder.Add(result, solid([outer,*inner]))
    # A private export can start once the topology is final. Every
    # original solid must still pass OCCT validation before we return.
    if before_validation is not None:
        before_validation(result)
    for part in explore(result, TopAbs_SOLID):
        if not BRepCheck_Analyzer(part, theIsParallel=True).IsValid():
            raise ValueError('invalid swept solid')
    return result
