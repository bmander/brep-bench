"""Run the analytical sweeps independently, retaining the native validation gates."""
import os
from pathlib import Path
import subprocess
import sys
from time import perf_counter


MOTIONS = {
    "default": "360,180,90,0",
    "roll-359": "359,180,90,0",
    "roll-361": "361,180,90,0",
    "control-y+1": "360,180,90,1",
    "yaw-80": "360,180,80,0",
}


def main():
    results = {}
    for name, motion in MOTIONS.items():
        print(f"Running {name} ({motion})", flush=True)
        start = perf_counter()
        proc = subprocess.run(
            [sys.executable, str(Path(__file__).with_name("sweep_benchy.py"))],
            env={**os.environ, "BENCHY_MOTION": motion},
        )
        results[name] = (proc.returncode, perf_counter() - start)

    for name, (code, seconds) in results.items():
        print(f"{name:15} {'failed' if code else 'passed':7} {seconds:.2f} s")
    return int(any(code for code, _ in results.values()))


if __name__ == "__main__":
    sys.exit(main())
