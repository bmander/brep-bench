"""Build the Concrete runner from its source: the release named TAG of REPOSITORY, checked out into
kernels/concrete/upstream/, built with CMake into kernels/concrete/bin/brep-bench-concrete.

    python3 kernels/concrete/build.py

Needs git, CMake (3.20 or later) and a C++17 compiler. CONCRETE_SOURCE=<path> builds a local
checkout instead (for testing a new version).
"""
import os
import shutil
import subprocess
import sys
from pathlib import Path

REPOSITORY = "https://github.com/Paulllux/concrete"
TAG = "v14.2"

HERE = Path(__file__).resolve().parent
UPSTREAM = HERE / "upstream"
BUILD = HERE / "build"
BIN = HERE / "bin"


def run(*cmd):
    print("+", " ".join(map(str, cmd)), flush=True)
    subprocess.run([str(c) for c in cmd], check=True)


def main():
    source = os.environ.get("CONCRETE_SOURCE")
    if source:
        source = Path(source)
    else:
        if not (UPSTREAM / ".git").exists():
            run("git", "clone", "--quiet", "--depth", "1", "--branch", TAG, REPOSITORY, UPSTREAM)
        else:
            run("git", "-C", UPSTREAM, "fetch", "--quiet", "--depth", "1", "origin", "tag", TAG)
            run("git", "-C", UPSTREAM, "checkout", "--quiet", TAG)
        source = UPSTREAM
    run("cmake", "-S", source / "kern", "-B", BUILD, "-DCMAKE_BUILD_TYPE=Release",
        "-DKERNEL_NAME=Concrete", "-DKERNEL_BINARY=brep-bench-concrete",
        f"-DCMAKE_RUNTIME_OUTPUT_DIRECTORY={BIN}")
    run("cmake", "--build", BUILD, "--config", "Release", "-j", str(os.cpu_count() or 2))
    exe = BIN / ("brep-bench-concrete" + (".exe" if os.name == "nt" else ""))
    if not exe.exists():
        sys.exit(f"build did not produce {exe}")
    print(f"Concrete {TAG}: {exe.relative_to(HERE.parent.parent)}")


if __name__ == "__main__":
    main()
