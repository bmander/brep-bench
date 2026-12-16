"""Build the analytical Benchy example and publish only a validated STEP solid."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile
from time import perf_counter


def sweep(destination):
    start = perf_counter()
    if destination.exists():
        raise FileExistsError(destination)
    target = Path(os.environ.get('CARGO_TARGET_DIR', Path(__file__).resolve().parents[1]/'target'))
    name = 'analytical_benchy.exe' if os.name == 'nt' else 'analytical_benchy'
    tracer = target/'release'/'examples'/name
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        folder = Path(tmp)
        traces, step = folder/'traces.csv', folder/'sweep.step'
        command = [tracer, '192', '-', folder, '5e-7', 'align-insets']
        with traces.open('wb') as stream, subprocess.Popen(command, stdout=stream) as proc:
            try:
                # Load the exchange libraries while the tracer builds
                # the source boat. Only consume files after a clean exit.
                import trim_panels
                code = proc.wait()
            except BaseException:
                proc.terminate()
                raise
            if code:
                raise subprocess.CalledProcessError(code, command)
        print(f'Tracing and exporter startup {perf_counter()-start:.3f}s', flush=True)
        trim_panels.main(folder, traces, str(step), require_solid=True)
        # Same filesystem, no duplicate 196 MB copy and no overwrite.
        os.link(step, destination)
    print(f'Validated STEP in {perf_counter()-start:.3f}s')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination', type=Path, help='new path for the swept STEP solid')
    sweep(parser.parse_args().destination)
