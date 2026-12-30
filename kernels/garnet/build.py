"""Build Garnet's native Blood runner on Linux x86-64."""
from functools import cache
from pathlib import Path
import re
import tomllib
import subprocess

HERE = Path(__file__).resolve().parent
TARGET = HERE / "target"
REPO = "https://github.com/bherbruck/garnet.git"
REV = "4a28d523ad9b32fcde9552d6af6f8e925ee1b776"


def checkout():
    if not (TARGET / ".git").is_dir():
        subprocess.run(["git", "init", "-q", str(TARGET)], check=True)
        subprocess.run(["git", "fetch", "--depth=1", REPO, REV], cwd=TARGET, check=True)
        subprocess.run(["git", "checkout", "--detach", REV], cwd=TARGET, check=True)
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=TARGET, text=True)
    dirty = subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=all"], cwd=TARGET)
    if head.strip() != REV or dirty:
        raise SystemExit("Unexpected Garnet checkout. Move kernels/garnet/target aside and rebuild.")


@cache
def source(path):
    return (TARGET / path).read_text(encoding="utf8").splitlines()


def verify_sources():
    """Fail the build if the displayed recipes differ from the native program."""
    files = {f.name: f for f in (TARGET / "src").rglob("*.blood")}
    for local, original in [(HERE / "runner.blood", TARGET / "src/bench/bench.blood"),
                            (HERE / "workarounds.toml", TARGET / "benchmarks/workarounds.toml")]:
        if local.read_bytes().rstrip(b'\n') != original.read_bytes().rstrip(b'\n'):
            raise SystemExit(f"Stale copy of {original.name}")
    modules = tomllib.loads((HERE / "modules.toml").read_text())
    for paths in modules.values():
        for path in paths:
            local = HERE / path
            if local.read_bytes().rstrip(b'\n') != files[local.name].read_bytes().rstrip(b'\n'):
                raise SystemExit(f"Stale module {path}")
    cases = HERE / "cases"
    for path in cases.glob("*/*.blood"):
        cid = path.relative_to(cases).with_suffix("").as_posix()
        text = path.read_text(encoding="utf8")
        lines = text.splitlines()
        pos = 0
        while pos < len(lines):
            marker = re.fullmatch(r"// (src/[a-zA-Z0-9_/]+\.blood)#L(\d+)-L(\d+)", lines[pos])
            if not marker:
                raise SystemExit(f"Missing source range in {cid} at line {pos+1}")
            name, start, end = marker.groups()
            offset, stop = int(start) - 1, int(end)
            original = source(name)[offset:stop]
            pos += 1
            if not original or lines[pos:pos+len(original)] != original:
                raise SystemExit(f"Source mismatch for {cid} in {name} at line {start}")
            pos += len(original)
        if f'"{cid}"' not in text:
            raise SystemExit(f"No native dispatch for {cid}")


if __name__ == "__main__":
    checkout()
    verify_sources()
    subprocess.run(["bash", "tools/build-linux.sh"], cwd=TARGET, check=True)
