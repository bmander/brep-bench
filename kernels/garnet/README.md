# Garnet

[Garnet](https://github.com/bherbruck/garnet/tree/4a28d523ad9b32fcde9552d6af6f8e925ee1b776) is a Blood solid modeling kernel. Its command line reports Garnet 0.3.0. The native runner is the public `--bench` command. It accepts the case ID and output paths, and reads parameters from `BREP_BENCH_PARAMS`. It has no dependency on the grading harness.

## Reproduce

On Linux x86-64 with Git, Python 3.11+, clang, curl, sha256sum, tar and the harness dependencies, run from the repository root.

~~~sh
python3 harness/build.py garnet
python3 harness/run.py --kernel garnet
~~~

The build fetches a pinned Git commit under `target/` and uses the project's SHA-256 checked Blood 0.0.24 SDK. No library or harness code is patched. To switch pins, move the old checkout aside first.

## Read a case

Garnet ships its runner and named constructions inside the kernel. The compiler builds the original sources as one package. The files under `cases/` are source excerpts for review, not separate entry points. Each range comment names a file and inclusive line numbers in the pinned repository. Other dispatch arms may be omitted. Cases using a common branch can show adjacent alternatives. The build checks these ranges against the compiled sources, along with the complete runner, the workarounds and the modules listed for the vessel examples. The line counts describe those excerpts and modules. They do not measure all code in the kernel.

The public CLI calls internal helpers, some specific to a family of cases. See [modeling limits](https://github.com/bherbruck/garnet/blob/4a28d523ad9b32fcde9552d6af6f8e925ee1b776/docs/operation-limits.md) and `workarounds.toml` for the alternative constructions. A passing measurement applies to one case. It cannot establish support for a general editing operation.

## License

Garnet contributors, 2026. Blood code and build glue in this directory are under Apache-2.0. The hull survey uses the CC0 release of 3DBenchy by Daniel Noree. See the [survey method](https://github.com/bherbruck/garnet/blob/4a28d523ad9b32fcde9552d6af6f8e925ee1b776/docs/boat-survey.md) and [upstream notices](https://github.com/bherbruck/garnet/blob/4a28d523ad9b32fcde9552d6af6f8e925ee1b776/NOTICE).
