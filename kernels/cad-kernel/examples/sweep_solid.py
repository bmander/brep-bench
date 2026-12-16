"""Group disjoint closed shells of a regularized sweep into OCCT solids.

The trim arrangement must already have resolved intersections. Classifying
witnesses can detect inconsistent nesting but cannot prove disjointness.
"""
import numpy as np
from OCP.BRep import BRep_Builder, BRep_Tool
from OCP.BRepCheck import BRepCheck_Analyzer, BRepCheck_Shell, BRepCheck_NoError
from OCP.BRepClass3d import BRepClass3d_SolidClassifier
from OCP.TopAbs import TopAbs_FACE, TopAbs_SOLID, TopAbs_VERTEX, TopAbs_SHELL, TopAbs_OUT, TopAbs_IN
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS, TopoDS_Solid, TopoDS_Compound
from OCP.gp import gp_Pnt, gp_Lin, gp_Dir
from OCP.Bnd import Bnd_Box
from OCP.BRepBndLib import BRepBndLib
from OCP.IntCurvesFace import IntCurvesFace_Intersector
from OCP.IntCurveSurface import IntCurveSurface_Out


def explore(shape,kind):
    exp = TopExp_Explorer(shape,kind)
    while exp.More():
        yield exp.Current()
        exp.Next()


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
        test = BRepClass3d_SolidClassifier(solid)
        test.PerformInfinitePoint(1.e-6)
        if test.State()!=TopAbs_OUT:
            raise ValueError('unbounded swept solid')
        counts.append(len(shells))
    if sum(counts)!=sum(1 for _ in explore(shape,TopAbs_SHELL)):
        raise ValueError('unassigned shell')
    return sorted(counts)


class ShellRays:
    """Check an interior witness by two transverse exits on an outward shell.

    For a regular line through the witness the first positive crossing
    must leave material iff the origin is inside. Require this in both
    directions. Missing, tied or grazing hits go to the solid classifier.
    """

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
        self.bounds = np.asarray(boxes).reshape(-1, 2, 3).transpose(1, 0, 2)

    def inside(self, point):
        if self.bounds is None:
            return False
        # Rank lines by how many face boxes they intersect. Nonzero
        # components keep the slab calculation well defined.
        directions = np.array([[1.,.123,.345],[.345,1.,.123],[.123,.345,1.],
                               [.345,1.,-.123],[.123,-.345,1.],[1.,-.123,.345]])
        directions /= np.linalg.norm(directions, axis=1)[:,None]
        a, b = ((bound-point)/directions[:,None] for bound in self.bounds)
        lo = np.minimum(a,b).max(2)
        hi = np.maximum(a,b).min(2)
        j = (lo<=hi).sum(1).argmin()
        return (self.exits(point, directions[j], lo[j], hi[j]) and
                self.exits(point, -directions[j], -hi[j], -lo[j]))

    def exits(self, point, direction, lo, hi):
        tol = 1.e-6
        ray = gp_Lin(gp_Pnt(*point), gp_Dir(*direction))
        ids = np.flatnonzero((lo<=hi) & (hi>=-tol))
        best = np.inf
        exits = False
        for i in ids[np.argsort(lo[ids])]:
            if lo[i] > best+tol:
                break
            if i not in self.cache:
                self.cache[i] = IntCurvesFace_Intersector(self.faces[i],tol)
            face = self.cache[i]
            face.Perform(ray, -tol, min(hi[i],best)+tol)
            if not face.IsDone() or face.IsParallel():
                return False
            for k in range(1,face.NbPnt()+1):
                t = face.WParameter(k)
                if not np.isfinite(t) or t<=tol or abs(t-best)<=tol:
                    return False
                if t<best:
                    best = t
                    exits = (face.Transition(k)==IntCurveSurface_Out
                             and face.State(k)==TopAbs_IN)
        return exits


def assemble(shape):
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
    witnesses,oriented,tests = [],[],[]
    for shell in shells:
        check_shell(shell)
        shell.Closed(True)
        part = solid([shell])
        # Constructing the classifier builds an index over the surfaces.
        # Reuse it for nesting if the shell is already outward. Rebuild
        # after reversing since box rejection assumes a bounded solid.
        test = BRepClass3d_SolidClassifier(part)
        test.PerformInfinitePoint(1.e-6)
        outside = test.State()
        if outside not in (TopAbs_IN,TopAbs_OUT):
            raise ValueError('inconsistent shell orientation')
        if outside==TopAbs_IN:
            shell = shell.Reversed()
            test = BRepClass3d_SolidClassifier(solid([shell]))
        oriented.append(shell)
        tests.append(test)
        vertices = explore(shell,TopAbs_VERTEX)
        p = np.array([BRep_Tool.Pnt_s(TopoDS.Vertex_s(v)).Coord() for v in vertices])
        if not len(p):
            raise ValueError('no vertex for shell classification')
        witnesses.append(p[np.unique(np.r_[p.argmin(0),p.argmax(0)])])

    rays = {}
    parents = [set() for _ in shells]
    for i,pts in enumerate(witnesses):
        for j,test in enumerate(tests):
            if i==j:
                continue
            states = set()
            # Keep one independent full classification per pair. Only
            # accelerate the corroborating witnesses for a nested shell.
            for pt in pts:
                if states=={TopAbs_IN}:
                    if j not in rays:
                        rays[j] = ShellRays(oriented[j])
                    if rays[j].inside(pt):
                        continue
                test.Perform(gp_Pnt(*pt),1.e-6)
                states.add(test.State())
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
        part = solid([outer,*inner])
        if not BRepCheck_Analyzer(part, theIsParallel=True).IsValid():
            raise ValueError('invalid swept solid')
        builder.Add(result,part)
    return result
