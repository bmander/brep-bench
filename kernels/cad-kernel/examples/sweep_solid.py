"""Group disjoint closed shells of a regularized sweep into OCCT solids.

The trim arrangement must already have resolved intersections. Classifying
witnesses can detect inconsistent nesting but cannot prove disjointness.
"""
import numpy as np
from OCP.BRep import BRep_Builder, BRep_Tool
from OCP.BRepCheck import BRepCheck_Analyzer, BRepCheck_Shell, BRepCheck_NoError
from OCP.BRepClass3d import BRepClass3d_SolidClassifier
from OCP.BRepLib import BRepLib
from OCP.TopAbs import TopAbs_SOLID, TopAbs_VERTEX, TopAbs_SHELL, TopAbs_OUT, TopAbs_IN
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS, TopoDS_Solid, TopoDS_Compound
from OCP.gp import gp_Pnt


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
        if not BRepLib.OrientClosedSolid_s(part):
            raise ValueError('inconsistent shell orientation')
        oriented.append(next(explore(part,TopAbs_SHELL)))
        tests.append(BRepClass3d_SolidClassifier(part))
        vertices = explore(shell,TopAbs_VERTEX)
        p = np.array([BRep_Tool.Pnt_s(TopoDS.Vertex_s(v)).Coord() for v in vertices])
        if not len(p):
            raise ValueError('no vertex for shell classification')
        witnesses.append(p[np.unique(np.r_[p.argmin(0),p.argmax(0)])])

    parents = [set() for _ in shells]
    for i,pts in enumerate(witnesses):
        for j,test in enumerate(tests):
            if i==j:
                continue
            states = set()
            for pt in pts:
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
        if not BRepCheck_Analyzer(part).IsValid():
            raise ValueError('invalid swept solid')
        builder.Add(result,part)
    return result
