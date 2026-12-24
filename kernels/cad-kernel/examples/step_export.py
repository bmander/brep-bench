"""Optional STEP export for the analytical sweep."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile
from time import perf_counter

from OCP.BinTools import BinTools
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Writer, STEPControl_AsIs
from OCP.TopoDS import TopoDS_Shape


def _write_batches(model, dest, batch=65536):
    """Flush complete STEP entities before OCCT buffers the whole DATA section.

    One model and one protocol assign every reference. Flush only between
    entities, so even a large tensor grid stays a single STEP record.
    """
    from io import BytesIO
    from OCP.StepData import StepData_StepWriter, StepData_WriterLib
    protocol = model.Protocol()
    encoder = StepData_StepWriter(model)
    library = StepData_WriterLib(protocol)
    with open(dest, 'wb') as out:
        def flush():
            buffer = BytesIO()
            if not encoder.Print(buffer):
                raise ValueError('STEP batch write failed')
            out.write(buffer.getbuffer())

        # Header-only mode starts at HEADER and includes its ENDSEC.
        out.write(b'ISO-10303-21;\n')
        encoder.SendModel(protocol, True)
        encoder.SendData()
        for i in range(1, model.NbEntities()+1):
            encoder.SendEntity(i, library)
            if i % batch == 0:
                flush()
                # Some OCP builds retain lines even after Print().
                encoder = StepData_StepWriter(model)
        encoder.EndSec()
        encoder.EndFile()
        flush()


def write_step(part, dest):
    start = perf_counter()
    writer = STEPControl_Writer()
    if writer.Transfer(part, STEPControl_AsIs) != IFSelect_RetDone:
        raise ValueError("STEP transfer failed")
    model = writer.Model()
    if model.NbEntities() > 1_000_000:
        _write_batches(model, dest)
    elif writer.Write(str(dest)) != IFSelect_RetDone:
        raise ValueError("STEP write failed")
    print(f'STEP write {perf_counter()-start:.3f}s', flush=True)


class InvalidImportedFaces(ValueError):
    """A localized OCCT failure after all structural checks passed."""

    def __init__(self,indices):
        super().__init__(f'STEP readback changed validity on faces {sorted(indices)}')
        self.indices=indices


def validate(dest, faces, wires, uses, structure, *, encoded=None, max_tolerance=None, inspect=None):
    """Import the exported file independently of the in-memory assembly."""
    from OCP.BRepCheck import BRepCheck_Analyzer
    from OCP.STEPControl import STEPControl_Reader
    from sweep_solid import solid_structure, topology_counts
    start = perf_counter()
    reader = STEPControl_Reader()
    if reader.ReadFile(str(dest)) != IFSelect_RetDone:
        raise ValueError("STEP import failed")
    if encoded is not None:
        from exchange_checks import native_graph, step_graph
        if step_graph(reader.StepModel()) != encoded[:2]:
            raise ValueError("STEP file changed the wire or edge adjacency graph")
    parsed = perf_counter()
    if not reader.TransferRoots():
        raise ValueError("STEP import failed")
    result = reader.OneShape()
    transferred = perf_counter()
    found, incidence = topology_counts(result)
    if found != wires:
        raise ValueError("STEP readback changed the wire count per face")
    analyzer = BRepCheck_Analyzer(result, theIsParallel=True)
    valid = analyzer.IsValid()
    print('faces after STEP import', sum(found.values()), 'valid', valid,
          'wires per face', found, 'edge uses', incidence)
    if solid_structure(result) != structure:
        raise ValueError("STEP readback changed solid or cavity count")
    if max_tolerance is not None:
        from exchange_checks import tolerances
        if tolerances(result) > max_tolerance:
            raise ValueError("imported edge or vertex tolerance exceeds budget")
    if not valid and encoded is not None and inspect is not None:
        from sweep_solid import explore,TopAbs_FACE
        bad={i for i,f in enumerate(explore(result,TopAbs_FACE)) if not analyzer.IsValid(f)}
        if bad:
            inspect(result,native_graph(result))
            raise InvalidImportedFaces(bad)
    if sum(found.values()) != faces or not valid or (encoded is None and incidence != uses):
        raise ValueError("STEP readback changed panel count, validity or incidence")
    print(f'STEP parse {parsed-start:.3f}s, reconstruction {transferred-parsed:.3f}s, '
          f'validation {perf_counter()-transferred:.3f}s', flush=True)
    if encoded is not None:
        graph=native_graph(result)
        if inspect is not None:
            inspect(result,graph)
        return graph


def write_snapshot(snapshot, dest):
    part = TopoDS_Shape()
    if not BinTools.Read_s(part, str(snapshot)) or part.IsNull():
        raise ValueError("cannot read sweep snapshot")
    partition = os.environ.get("BENCHY_PATCH_STEP") == "1"
    natural = os.environ.get("BENCHY_CONTACT_STEP") == "1"
    adaptive = os.environ.get("BENCHY_ADAPTIVE_STEP") == "1"
    degrees = os.environ.get("BENCHY_TRIM_DEGREES") == "1"
    if degrees or adaptive or natural or partition or os.environ.get("BENCHY_COMPACT_STEP") in {"1", "packed"}:
        from compact_step import export
        export(part, dest, snapshot, partition=partition, natural=natural, adaptive=adaptive, degrees=degrees)
    else:
        from step_condition import condition
        condition(part)
        write_step(part, dest)


def export_solid(shape, dest):
    """Validate the original assembly concurrently with private STEP output.

    OCCT holds the Python interpreter lock. Give the writer its own
    binary B-rep so validation and export never mutate the same object.
    The caller owns the private destination until native checks pass.
    """
    from sweep_solid import assemble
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
            if worker.wait() != 0:
                raise ValueError("STEP writer failed")
        finally:
            if worker is not None and worker.poll() is None:
                worker.terminate()
                worker.wait()
    return part


if __name__ == '__main__':
    write_snapshot(*sys.argv[1:])
