"""The files an implementation is written in, for the lines counted and the code shown: its own, the
one the kernel's `source` names, and after it the modules the kernel lists for the case in
`kernels/<kernel>/modules.toml` (SPEC.md, "An implementation"). Standard library only."""
import os
import tomllib

from highlight import loc
from suite import ROOT, source

MODULES = "modules.toml"


def files(kernel, cid):
    """The paths of `kernel`'s implementation of case `cid`, its own file first; none where it has
    no implementation. A module listed that is not there is an error when it is read."""
    src = source(kernel, cid)
    if not src or not os.path.exists(src):
        return []
    home = os.path.join(ROOT, "kernels", kernel.get("name", ""))
    path = os.path.join(home, MODULES)
    if not os.path.exists(path):
        return [src]
    with open(path, "rb") as f:
        return [src] + [os.path.join(home, m) for m in tomllib.load(f).get(cid, [])]


def read(kernel, cid):
    """Each file of `kernel`'s implementation of case `cid`, its path and its text, or none."""
    out = []
    for path in files(kernel, cid):
        with open(path, encoding="utf-8") as f:
            out.append((path, f.read()))
    return out


def lines(code):
    """The lines of code of the files `read` gave, or None for none."""
    return sum(loc(text, path) for path, text in code) if code else None
