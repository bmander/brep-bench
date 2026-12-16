"""Check both sides of the concurrent STEP export and validation."""
from collections import Counter
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox

import step_readback as step


class StepReadback(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dest = Path(tmp.name) / 'solid.step'
        self.box = BRepPrimAPI_MakeBox(1., 2., 3.).Shape()
        self.wires = Counter({1: 6})
        self.uses = Counter({2: 12})

    def test_complete_roundtrip(self):
        structure = step.export_solid(self.box, self.dest)
        self.assertEqual(structure, [1])
        self.assertEqual(list(self.dest.parent.iterdir()), [self.dest])
        step.validate(self.dest, 6, self.wires, self.uses, structure)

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
                    step.validate(self.dest, faces, wires, uses, shells)


if __name__ == '__main__':
    unittest.main()
