# The kernels

Each kernel's entry in `kernels.json` says how to build and run it and where its implementations
live; [SPEC.md](../SPEC.md#kernelsjson) describes the fields. The `name` there (`occt`,
`solidcraft`, `aetheris`, …) is the argument to `harness/run.py --kernel`.

| kernel | its implementations |
|---|---|
| [Open CASCADE](https://github.com/Open-Cascade-SAS/OCCT) | `kernels/occt` (Python, through OCP); the reference, whose results the drawings are made from where it passes |
| [arris](https://github.com/arris-labs/arris) | `kernels/arris` (Rust) |
| [cad-kernel](https://crates.io/crates/cad-kernel) | `kernels/cad-kernel` (Rust, on a release pinned in its `Cargo.toml`) |
| [vcad](https://github.com/ecto/vcad) | `kernels/vcad` (Rust); measured from its mesh |
| [popkern](https://github.com/popkern-dev/popkern) | `kernels/popkern` (Rhai, popkern's scripts, run by a Rust runner) |
| [SolidCraft](https://solidcraft.io) | `kernels/solidcraft` (Rust, on SolidCraft's kernel crate, solidcraft-kernel, and, where that has no operation for a case, on solidcore-ops, the modelling layer of solidcore, SolidCraft's port of SMLib beneath it; both from SolidCraft's repository at a release tag pinned in its `Cargo.toml`) |
| [Aetheris](https://github.com/yuechen-li-dev/Aetheris) | `kernels/aetheris` (Firmament, Aetheris's modeling language, compiled by a C# runner, built from Aetheris's source at the `AetherisCommit` in its `.csproj`); measured from its mesh |
| [next.BREP](https://github.com/mmiscool/next.BREP.io_RUST_BREP_KERNEL) | `kernels/next.BREP` (Rust, on its kernel crate, `BREP_kernel` from crates.io, pinned in its `Cargo.toml`) |
| [brepkit](https://github.com/andymai/brepkit) | `kernels/brepkit` (Rust, on the `brepkit-*` crates from crates.io, pinned in its `Cargo.toml`) |
| [geop](https://github.com/geop-cad/geop) | `kernels/geop` (Rust programs of geop's operations, on its crates from its repository at a release tag pinned in its `Cargo.toml`) |
| [cadrs](https://github.com/rvdende/cadrs) | `kernels/cadrs` (Rust, through the `Kernel` trait of cadrs's kernel crate, `cadrs_kernel`, from its repository at a commit pinned in its `Cargo.toml`) |
| [springrep](https://github.com/springcraft-ai/springrep) | `kernels/springrep` (Rust, on its crate, `springrep` from crates.io, pinned in its `Cargo.toml`) |
| [SMLib](https://github.com/NVIDIA-Omniverse/usd-brep) | `kernels/smlib` (Python, through NVIDIA's `usd-brep` package from PyPI, pinned in its `build`); no STEP, which the package cannot write |
| [geomsolver](https://github.com/bmander/geomsolver) | `kernels/geomsolver` (Solvent, geomsolver's declarative constraint language: each case a `.sv` document naming its solid `part`, compiled by geomsolver's own `solventc`, built from its source at the release tag `build.py` pins; its solids are built and written as STEP by the core's B-rep kernel, a newer cad-kernel than the one listed above) |
| [AnvilCAD](https://github.com/swperb/anvilcad) | `kernels/anvilcad` (Rust, on AnvilCAD's exact kernel, `anvil-brep`, and its STEP writer, `anvil-step`, from AnvilCAD's repository at a commit pinned in its `Cargo.toml`); measured from its mesh where it writes no STEP |
| [Workpiece](https://workpiece.dev/) | `kernels/workpiece` (Rust, on Workpiece's kernel crates, `workpiece-boolean` and `workpiece-shape`, and the operations of its editor, from its repository at a release tag pinned in its `Cargo.toml`) |
| [3DCraft](https://github.com/johancoppens/3dcraft) | `kernels/3dcraft` (3DCraft's command scripts, JSON, run by a Rust runner on its engine crate, `craft3d-engine`, from its repository at a release tag pinned in its `Cargo.toml`) |
| [OCCT-Rust](https://github.com/Thrivima-Labs/OCCT-Rust) | `kernels/occt-rs` (Rust, pure-Rust port of Open CASCADE Technology 8.0.2, on the `occt-*` crates from its repository at a commit pinned in its `Cargo.toml`) |
| [mechacad-kernel](https://github.com/realitymatrix/mechacad-kernel) | `kernels/mechacad-kernel` (Rust, on MechaCAD's kernel crate, `mechacad-kernel`, from its repository at a commit pinned in its `Cargo.toml`) |
| [monstertruck](https://github.com/virtualritz/monstertruck) | listed, with no runner yet: wanted |

A kernel **measured from its mesh** has no exact measures of its own: the harness takes its volume
and area from the triangles it writes and grades them to 1e-3 rather than 1e-6.

The **software built on** a kernel (its `software` in `kernels.json`) is linked beside it on the
board and on its page: the CAD applications that model with it, and the libraries others model
through. A kernel with none known lists none; a pull request adding one is welcome, from the
kernel's authors above all.

## Applications

The board's applications page lists the solid modellers people design in, whatever their kernel,
each with its kernel, its constraint solver and the languages it is scripted in, from
`applications.json`. An entry is:

| field | meaning |
|---|---|
| `name` | the application's name; shown once |
| `url` | its home page, which its name links to; left out where none answers |
| `repo` | its repository on GitHub, `owner/name`, for an open-source application: its stars are read from it when the site is built |
| `license` | its license, for an open-source application |
| `maker` | who makes it, for a commercial one (an entry has one of `license` and `maker`) |
| `kernel`, `kernel_note` | the B-rep kernel that builds its solids, and a line under it (whose it is) |
| `board` | the kernel's `name` in `kernels.json`, where it is on the board: a chevron links to its page |
| `solver`, `solver_note` | the constraint solver that settles its sketches (`none: …` where it has none), and a line under it; left out where not yet known |
| `scripting` | the languages it can be scripted in, most used first (`none` where it has none); left out where not yet known |
| `script_native` | `true` where its model is its script: an editor or a library of code CAD (build123d, geomsolver), not a drawing a script can also reach; starred on the page |
| `unconfirmed` | the fields among `license`, `maker`, `kernel`, `solver` and `scripting` not yet confirmed from a public source (a maker's documentation, a licensing announcement, a credits page), marked `?` on the page |

An open-source application whose own license is not yet known gives its kernel's, unconfirmed.
`harness/site.py` stops on an entry that names a kernel not in `kernels.json`, is listed twice,
has neither or both of `license` and `maker`, or a `repo` that is not `owner/name`. It reads the
repositories' stars from GitHub's search when it builds the page, a few repositories a call
(with `GITHUB_TOKEN` where it is set, as in CI's nightly build); a repository GitHub does not
find is named on its output and its stars left blank, and a build with no network leaves them
all blank. Mesh modellers are left out: what they make is
not a B-rep. A pull request that adds an application, or confirms a field, is welcome, with the
public source it rests on.
