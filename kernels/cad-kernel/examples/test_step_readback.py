"""Check both sides of the concurrent STEP export and validation."""
from collections import Counter
from pathlib import Path
from time import perf_counter
import tempfile
import unittest
from unittest.mock import patch

from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader

import step_export as step
from sweep_solid import solid_structure, topology_counts
from trim_panels import finish


def validate(dest, faces, wires, uses, structure):
    """Import the exported file independently of the in-memory assembly."""
    start = perf_counter()
    reader = STEPControl_Reader()
    if reader.ReadFile(str(dest)) != IFSelect_RetDone:
        raise ValueError("STEP import failed")
    parsed = perf_counter()
    if not reader.TransferRoots():
        raise ValueError("STEP import failed")
    result = reader.OneShape()
    transferred = perf_counter()
    found, incidence = topology_counts(result)
    if found != wires:
        raise ValueError("STEP readback changed the wire count per face")
    valid = BRepCheck_Analyzer(result, theIsParallel=True).IsValid()
    print('faces after STEP import', sum(found.values()), 'valid', valid,
          'wires per face', found, 'edge uses', incidence)
    if solid_structure(result) != structure:
        raise ValueError("STEP readback changed solid or cavity count")
    if sum(found.values()) != faces or not valid or incidence != uses:
        raise ValueError("STEP readback changed panel count, validity or incidence")
    print(f'STEP parse {parsed-start:.3f}s, reconstruction {transferred-parsed:.3f}s, '
          f'validation {perf_counter()-transferred:.3f}s', flush=True)


class StepReadback(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dest = Path(tmp.name) / 'solid.step'
        self.box = BRepPrimAPI_MakeBox(1., 2., 3.).Shape()
        self.wires = Counter({1: 6})
        self.uses = Counter({2: 12})

    def test_native_sweep_needs_no_writer(self):
        with patch.object(step, 'export_solid') as export, patch.object(step, 'write_step') as write:
            part = finish(self.box, self.wires, self.uses, complete=True,
                          require_solid=True, dest=None)
            self.assertEqual(solid_structure(part), [1])
            export.assert_not_called()
            write.assert_not_called()

    def test_native_checks_are_mandatory(self):
        for complete, wires, uses, error in [
                (False, self.wires, self.uses, 'incomplete sweep'),
                (True, Counter({2: 6}), self.uses, 'face or wire'),
                (True, self.wires, Counter({1: 24}), 'incidence')]:
            with self.subTest(error=error), self.assertRaisesRegex(ValueError, error):
                finish(self.box, wires, uses, complete=complete, require_solid=True, dest=None)
        with patch('sweep_solid.BRepCheck_Analyzer') as analyzer:
            analyzer.return_value.IsValid.return_value = False
            with self.assertRaisesRegex(ValueError, 'invalid swept solid'):
                finish(self.box, self.wires, self.uses, complete=True, require_solid=True, dest=None)

    def test_complete_roundtrip(self):
        part = finish(self.box, self.wires, self.uses, complete=True,
                      require_solid=True, dest=self.dest)
        structure = solid_structure(part)
        self.assertEqual(structure, [1])
        self.assertEqual(list(self.dest.parent.iterdir()), [self.dest])
        validate(self.dest, 6, self.wires, self.uses, structure)

    def test_invalid_source_cancels_export(self):
        with patch.object(step.subprocess, 'Popen') as launch, \
                patch('sweep_solid.BRepCheck_Analyzer') as analyzer:
            process = launch.return_value
            process.poll.return_value = None
            analyzer.return_value.IsValid.return_value = False
            with self.assertRaisesRegex(ValueError, 'invalid swept solid'):
                step.export_solid(self.box, self.dest)
            process.terminate.assert_called_once()
            process.wait.assert_called_once()
        self.assertEqual(list(self.dest.parent.iterdir()), [])

    def test_writer_failure(self):
        with patch.object(step.subprocess, 'Popen') as launch:
            launch.return_value.wait.return_value = 1
            with self.assertRaisesRegex(ValueError, 'writer failed'):
                step.export_solid(self.box, self.dest)
        self.assertEqual(list(self.dest.parent.iterdir()), [])

    def test_readback_must_match_source(self):
        step.write_step(self.box, self.dest)
        for faces, wires, uses, shells in [
                (5, self.wires, self.uses, [1]),
                (6, Counter({2: 6}), self.uses, [1]),
                (6, self.wires, Counter({1: 24}), [1]),
                (6, self.wires, self.uses, [2])]:
            with self.subTest(faces=faces, wires=wires, uses=uses, shells=shells):
                with self.assertRaisesRegex(ValueError, 'STEP readback changed'):
                    validate(self.dest, faces, wires, uses, shells)


if __name__ == '__main__':
    unittest.main()
