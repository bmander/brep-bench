"""STEP export and independent readback for the analytical sweep."""
from collections import Counter
from pathlib import Path
import subprocess
import sys
import tempfile
from time import perf_counter

from OCP.BinTools import BinTools
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader, STEPControl_Writer, STEPControl_AsIs
from OCP.TopAbs import TopAbs_FACE, TopAbs_WIRE, TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopTools import TopTools_IndexedMapOfShape
from OCP.TopoDS import TopoDS_Shape


def write_step(part, dest):
    start = perf_counter()
    writer = STEPControl_Writer()
    if (writer.Transfer(part, STEPControl_AsIs) != IFSelect_RetDone or
            writer.Write(str(dest)) != IFSelect_RetDone):
        raise ValueError("STEP transfer failed")
    print(f'STEP write {perf_counter()-start:.3f}s', flush=True)


def write_snapshot(snapshot, dest):
    part = TopoDS_Shape()
    if not BinTools.Read_s(part, str(snapshot)) or part.IsNull():
        raise ValueError("cannot read sweep snapshot")
    write_step(part, dest)


def export_solid(shape, dest):
    """Validate the original assembly concurrently with private STEP output.

    OCCT holds the Python interpreter lock. Give the writer its own
    binary B-rep so validation and export never mutate the same object.
    The caller owns the private destination until readback succeeds.
    """
    from sweep_solid import assemble, solid_structure
    worker = None
    with tempfile.TemporaryDirectory(dir=Path(dest).parent) as tmp:
        snapshot = str(Path(tmp)/'source.brep')

        def start(part):
            nonlocal worker
            if not BinTools.Write_s(part, snapshot):
                raise ValueError("cannot save sweep snapshot")
            worker = subprocess.Popen([sys.executable, __file__, snapshot, dest])

        try:
            part = assemble(shape, before_validation=start)
            structure = solid_structure(part)
            if worker.wait() != 0:
                raise ValueError("STEP writer failed")
        finally:
            if worker is not None and worker.poll() is None:
                worker.terminate()
                worker.wait()
    return structure


def hole_counts(part):
    exp = TopExp_Explorer(part, TopAbs_FACE)
    loops = Counter()
    while exp.More():
        inner = TopExp_Explorer(exp.Current(), TopAbs_WIRE)
        n = 0
        while inner.More():
            n += 1
            inner.Next()
        loops[n] += 1
        exp.Next()
    return loops


def validate(dest, faces, wires, uses, structure):
    start = perf_counter()
    reader = STEPControl_Reader()
    if reader.ReadFile(str(dest)) != IFSelect_RetDone:
        raise ValueError("STEP import failed")
    parsed = perf_counter()
    if not reader.TransferRoots():
        raise ValueError("STEP import failed")
    result = reader.OneShape()
    transferred = perf_counter()
    found = hole_counts(result)
    count = sum(found.values())
    if found != wires:
        raise ValueError("STEP readback changed the wire count per face")
    print("wires per face", wires)
    valid = BRepCheck_Analyzer(result, theIsParallel=True).IsValid()
    print('faces after STEP import', count, 'valid', valid)
    exp = TopExp_Explorer(result, TopAbs_EDGE)
    ids = TopTools_IndexedMapOfShape()
    counts = Counter()
    while exp.More():
        counts[ids.Add(exp.Current())] += 1
        exp.Next()
    print("edge uses", Counter(counts.values()))
    if structure is not None:
        from sweep_solid import solid_structure
        if solid_structure(result) != structure:
            raise ValueError("STEP readback changed solid or cavity count")
    if count != faces or not valid or Counter(counts.values()) != uses:
        raise ValueError("STEP readback changed panel count, validity or incidence")
    print(f'STEP parse {parsed-start:.3f}s, reconstruction {transferred-parsed:.3f}s, '
          f'validation {perf_counter()-transferred:.3f}s', flush=True)


if __name__ == '__main__':
    write_snapshot(*sys.argv[1:])
