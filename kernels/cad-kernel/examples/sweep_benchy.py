"""Build and validate the native analytical Benchy sweep, optionally writing STEP."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile
from time import perf_counter


def tracer_path():
    target = Path(os.environ.get('CARGO_TARGET_DIR', Path(__file__).resolve().parents[1]/'target'))
    name = 'analytical_benchy.exe' if os.name == 'nt' else 'analytical_benchy'
    return target/'release'/'examples'/name


def sweep(destination=None):
    """Return the validated OCCT shape. Supply a new path to also export it."""
    start = perf_counter()
    if destination is not None and destination.exists():
        raise FileExistsError(destination)
    tracer = tracer_path()
    parent = destination.parent if destination is not None else None
    with tempfile.TemporaryDirectory(dir=parent) as tmp:
        folder = Path(tmp)
        traces = folder/'traces.csv'
        step = folder/'sweep.step' if destination is not None else None
        command = [tracer, '192', '-', folder, '5e-7', 'align-insets']
        with traces.open('wb') as stream, subprocess.Popen(command, stdout=stream) as proc:
            try:
                # Load the CAD libraries while the tracer builds
                # the source boat. Only consume files after a clean exit.
                import trim_panels
                code = proc.wait()
            except BaseException:
                proc.terminate()
                raise
            if code:
                raise subprocess.CalledProcessError(code, command)
        print(f'Tracing and CAD startup {perf_counter()-start:.3f}s', flush=True)
        part = trim_panels.main(folder, traces, step, require_solid=True)
        if destination is not None:
            # Publish only after validation and writer success. No overwrite.
            os.link(step, destination)
    label = 'Native sweep and STEP export' if destination is not None else 'Native sweep'
    print(f'{label} with B-rep validation in {perf_counter()-start:.3f}s', flush=True)
    return part


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination', type=Path, nargs='?',
                        help='optional new path for STEP export')
    sweep(parser.parse_args().destination)
