"""Optional STEP export for the analytical sweep."""
from pathlib import Path
import subprocess
import sys
import tempfile
from time import perf_counter

from OCP.BinTools import BinTools
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Writer, STEPControl_AsIs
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
