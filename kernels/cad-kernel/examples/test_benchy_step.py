"""Full analytical Benchy STEP regression. Requires the release tracer."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from sweep_benchy import sweep, tracer_path
from sweep_solid import solid_structure, topology_counts
from test_step_readback import validate


class SweepDriver(unittest.TestCase):
    def test_default_requests_native_solid_only(self):
        with patch('sweep_benchy.subprocess.Popen') as launch, patch('trim_panels.main') as build:
            launch.return_value.__enter__.return_value.wait.return_value = 0
            self.assertIs(sweep(), build.return_value)
            folder, traces, destination = build.call_args.args
            self.assertIsNone(destination)
            self.assertTrue(build.call_args.kwargs['require_solid'])
            self.assertFalse(folder.exists())
            self.assertFalse(traces.exists())

    def test_failed_sweep_never_publishes(self):
        def fail(folder, traces, step, *, require_solid):
            self.assertTrue(require_solid)
            step.write_bytes(b'unvalidated')
            raise ValueError('invalid solid')

        with tempfile.TemporaryDirectory() as tmp, patch('sweep_benchy.subprocess.Popen') as launch, \
                patch('trim_panels.main', side_effect=fail) as build:
            path = Path(tmp) / 'swept.step'
            wait = launch.return_value.__enter__.return_value.wait
            wait.return_value = 1
            with self.assertRaises(subprocess.CalledProcessError):
                sweep(path)
            build.assert_not_called()
            wait.return_value = 0
            with self.assertRaisesRegex(ValueError, 'invalid solid'):
                sweep(path)
            self.assertEqual(list(path.parent.iterdir()), [])
            path.write_bytes(b'existing')
            with self.assertRaises(FileExistsError):
                sweep(path)
            self.assertEqual(path.read_bytes(), b'existing')


class BenchyBranches(unittest.TestCase):
    @unittest.skipUnless(tracer_path().is_file(), 'build the analytical_benchy release example')
    def test_yaw_swept_edge_hole_and_returning_contacts(self):
        with patch.dict(os.environ, BENCHY_MOTION='360,180,80,0'):
            native = sweep()
        self.assertEqual(solid_structure(native), [7])
        wires, uses = topology_counts(native)
        self.assertEqual(sum((n-1)*count for n,count in wires.items()), 22)
        self.assertEqual(set(uses), {2})

    @unittest.skipUnless(tracer_path().is_file(), 'build the analytical_benchy release example')
    def test_roll_past_one_turn(self):
        # Both the cap/edge and the contact/edge returns used to
        # cross their own wires even though the graph audit passed.
        with patch.dict(os.environ, BENCHY_MOTION='361,180,90,0'):
            native = sweep()
        self.assertEqual(solid_structure(native), [6])
        _, uses = topology_counts(native)
        self.assertEqual(set(uses), {2})


class BenchyStep(unittest.TestCase):
    @unittest.skipUnless(tracer_path().is_file(), 'build the analytical_benchy release example')
    def test_roundtrip(self):
        with tempfile.TemporaryDirectory() as tmp:
            destination = Path(tmp) / 'swept.step'
            native = sweep(destination)
            wires, uses = topology_counts(native)
            shells = solid_structure(native)
            self.assertTrue(shells)
            self.assertEqual(set(uses), {2})
            validate(destination, sum(wires.values()), wires, uses, shells)


if __name__ == '__main__':
    unittest.main()
