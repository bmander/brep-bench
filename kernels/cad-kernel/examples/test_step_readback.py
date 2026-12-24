"""Check both sides of the concurrent STEP export and validation."""
from collections import Counter
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox

import step_export as step
from sweep_solid import solid_structure, topology_counts
from step_export import validate
from trim_panels import finish


class StepReadback(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dest = Path(tmp.name) / 'solid.step'
        self.box = BRepPrimAPI_MakeBox(1., 2., 3.).Shape()
        self.wires = Counter({1: 6})
        self.uses = Counter({2: 12})

    def test_batched_writer_keeps_exact_records_and_forward_references(self):
        writer = step.STEPControl_Writer()
        self.assertEqual(writer.Transfer(self.box, step.STEPControl_AsIs), step.IFSelect_RetDone)
        self.assertEqual(writer.Write(str(self.dest)), step.IFSelect_RetDone)
        expected = self.dest.read_bytes()
        model = writer.Model()
        for size in (11, model.NbEntities(), model.NbEntities()+1):
            with self.subTest(batch=size):
                step._write_batches(model, self.dest, size)
                self.assertEqual(self.dest.read_bytes(), expected)
        validate(self.dest, 6, self.wires, self.uses, [1])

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
