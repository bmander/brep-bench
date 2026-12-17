# Analytical Benchy sweep

This development example uses the integration boat from the cad-kernel runner. Run it from the runner's `kernels/cad-kernel` directory with the matching geomsolver checkout and a Python environment with NumPy, SciPy and cadquery-ocp.

Build both release examples, then time the native sweep from the command line.

```sh
cargo build --release --example analytical_benchy --example trim_kernel
export OPENBLAS_NUM_THREADS=1
time python3 examples/sweep_benchy.py
```

To reproduce a variation, set `BENCHY_MOTION` to three rotation angles in
degrees followed by the offset in millimetres of the third Bézier control
point along Y. The default is `360,180,90,0`.

```sh
BENCHY_MOTION=359,180,90,0 python3 examples/sweep_benchy.py
BENCHY_MOTION=360,180,80,0 python3 examples/sweep_benchy.py
BENCHY_MOTION=360,180,90,1 python3 examples/sweep_benchy.py
python3 examples/check_benchy_variations.py
```

The last command runs the default and all four variations independently,
reports elapsed times and returns a nonzero status if any native solid
fails validation. It does not export STEP.

When the first tracing leaves loose ends, the runner retries local
continuation and exchanges connected groups of trims with independent
tracings. Each retry uses the same boat, trajectory and accuracy gates,
with different search rays, index resolution or prediction steps. A
closed first tracing skips the additional passes. A partial tracing
remains available for the topology audit. The native sweep rejects
open wires and invalid solids.

After continuation the tracer checks the local order of inverse visits
even for closed trim networks. A cap return and a contact can cross
in the same swept edge chart. An edge and incident face can also meet
again at a different time before their apparent endpoint. For either
case the tracer solves a new seam between two distinct visits and
rebuilds the wire permutation. See `lean/BranchOrder.lean` in geomsolver.
The 361° regression exercises both events in a complete native sweep.

```sh
cd examples
python3 -m unittest test_benchy_step.BenchyBranches
```

The 80° yaw regression uses the global visibility checks in geomsolver
to close a returning trim. It exercises a hole on a swept edge and two
returning contact curves whose endpoints coincide in space. The native
result has one outer shell and six cavity shells. This check needs a
kernel with the global visibility repair. A closed graph alone cannot
establish whether its loops bound separate faces or holes.

The default run constructs the integration boat, traces the exposure
network, builds and sews the trimmed surfaces and validates the resulting
OpenCascade B-rep in memory. It uses 192 intervals and the 5e-7 mm inset
allowance described below. Python loads the CAD libraries while the tracer
runs and consumes the temporary files only after a successful exit.
The Python function `sweep_benchy.sweep()` returns the validated shape.
The command reports the time through validation and temporary file
cleanup. Shell `time` also includes Python startup and shutdown.

For optional STEP export, supply a new filename. For the separate STEP
round-trip regression, run the second command. It builds a fresh sweep
and deletes its temporary STEP file after checking it.

```sh
python3 examples/sweep_benchy.py swept.step
(cd examples && python3 -m unittest test_benchy_step)
```

The export command writes temporary files beside the destination and
publishes the STEP file with a hard link only after successful native
validation and export. Use a filesystem supporting hard links. Set
`CARGO_TARGET_DIR` to the same absolute directory for builds and runs
if using a custom target. The full regression needs the release tracer
and skips when it is absent.

To retain intermediate files and run the separate topology audit, use
the individual stages instead. The diagnostic exporter also accepts
incomplete networks.

```sh
cargo run --release --example analytical_benchy -- 192 - topology 5e-7 align-insets > traces.csv
python3 examples/audit_topology.py topology traces.csv
python3 examples/trim_panels.py topology traces.csv diagnostic.step
(cd examples && python3 -m unittest test_contact_chart test_sweep_solid test_compact_chart test_trim_sampling test_step_readback)
```

The source incidence allowance is in millimetres. The current boat fails its own source check. The final argument lets the example align parallel inset planes on a working copy within the allowance. It prints the affected faces and displacement. Omit that argument to test unchanged input. The integration boat construction stays unchanged.

## Construction

The trajectory moves the reference point (0, 0, 15) along the cubic Bézier path with control points (0, 0, 15), (80, 0, 15), (120, 80, 75), (200, 80, 75) and angles (2π, π, π/2). The solver uses intersections of rays with moving source geometry to locate exposed patches and seed branches. Section sampling also gives independent volume estimates. These sections never supply polygons for the output.

For a source face P(u,v) with normal N, the envelope condition is

```text
g(u,v,t) = N · (velocity(t) + angular_velocity(t) × P) = 0.
```

The other supports are the endpoint faces and swept source edges. Rust continues contact, source-boundary and intersection curves, clips buried portions, and assigns junction and coedge identities. The network records both material visits along each shared curve. The topology audit checks the cycles at vertices, opposing coedges, holes and Euler characteristics before exchange.

To build the native B-rep, the sweep evaluates the contact equations in regular parameter charts and interpolates spline surfaces. The same surfaces feed optional STEP export. Straight, oblique and turning projections handle different folds. At a self-contact pinch the two visits may require different faces. Additional cuts share vertex and edge identities. No surface mesh, voxel field or spatial welding supplies the boundary.

### Constructing the yaw solid

An edge generates a surface with coordinates `(edge parameter, time)`.
For periodic edges each ring is unwrapped independently. Its nearest
periodic copy is tested against the enclosing ring. The builder then
checks containment again on their common exchange surface. This avoids
filling the same region twice, which could otherwise leave the cavity
classifier testing vertices on the outer boundary.

A section at fixed time can have multiple inverse visits. The rotating
chart uses the two outer visits of the projected trim to predict the
contact root across a strip. Interpolation nodes still require a solve
of the contact equation. The fallback for a narrow ruled sheet spends
more interpolation nodes along the profile than along its rulings.

For stubborn shared curves, let `x = (u,v,s,t)` be the two surface
parameters together and `D` a diagonal matrix of parameter ranges.
Given adjacent stations `l,r`, solve

```text
A(u,v) - B(s,t) = 0
dot(D⁻¹ (r-l), D⁻¹ (x-(l+r)/2)) = 0
```

The extra equation keeps each correction in the normal section of the
scaled chord. The algorithm inserts points only on failed intervals
and preserves both original visits. At rank loss it can retry with
centripetal parameter spacing. Both routes must pass the same sampled
gap checks and final solid validation. At a pinch, adjacent opposite
uses of the same coedge trigger a chart cut even if the wire already
closes in 3D.

## Interpreting the result

The exporter also supports incomplete diagnostic inputs. A written file alone does not imply a solid. The complete sweep enforces the following checks.

* There are no skipped panels. Every paired trim passes the sampled 0.000001 mm test.
* The exporter prints a nonempty list of shells per solid. It checks closed oriented shells and uses containment to identify cavities.
* OpenCascade validates each native solid. The face counts, wires per face and edge incidence of the sewn shape agree with the trim network.

The gap checks measure consistency of the two surface traces at sampled positions. They do not bound the global Hausdorff error of the solid. Seed coverage, numerical continuation, source tolerance and STEP interpolation affect the result. Inspect the trace error counts and run independent geometry checks before relying on the model.

## STEP export and regression tests

The default sweep avoids the STEP writer, binary snapshot and reader.
With a destination, an independent OpenCascade writer receives a private
binary B-rep snapshot as soon as shell orientation and cavity assignment
are final. It writes STEP while the parent validates the original solids.
Allow about 51 MB for this snapshot in addition to the STEP and trace
files for the integration boat. The diagnostic command uses an in-process
writer. Neither command reopens the STEP file.

Only the regression tests run `STEPControl_Reader.ReadFile` and transfer
the roots. They check the imported shape with OpenCascade and compare
face count, wires per face, edge incidence and shells per solid against
the native result. The binary snapshot can renormalize analytic directions
at rounding precision, so the STEP text can differ from direct export.

## Construction performance

For repeatable comparisons use the no-argument command with
`OPENBLAS_NUM_THREADS=1` and the release trim library. Spline contact
charts run on up to four workers. Their results are consumed in wire
order to preserve the choice of the first surface used to construct each
shared spatial curve. The construction timer covers support preparation,
trim refinement, sewing and validation. When exporting it includes the
overlapping writer time. The overall sweep timer also includes tracing.
Compilation, the separate topology audit and STEP regression are outside
the native benchmark.

For a complete network the exporter builds the shared 3D lifts once and validates the assembled solid. A tentative cut at a self-contact still requires local face validation before it can be accepted. The exporter rejects a cut early when a sign change along a trim brackets an intersection and every active spline pole projects strictly between the cut endpoints. Nonnegative B-spline basis functions then place the whole bracket between those endpoints. This can change which artificial cut divides a contact sheet. The source trims remain fixed.

### Trim and shell acceleration

The Rust example builds a local dynamic library in
`target/release/examples`. The Python exporter loads it automatically
from that directory. With a custom Cargo target directory, place the
library there before running Python. Without the library the exporter
uses OCCT evaluators and NumPy slab intervals. To test the native code,
run `cargo test --release --example trim_kernel` and the Python tests above.

The exporter samples each spline using only the active tensor stencil.
Only immutable, unsegmented nets are registered. Out-of-domain probes,
invalid weights and unregistered surfaces use OCCT. Near the refinement
threshold and at competing maxima, OCCT resolves small numerical
differences. In the ordinary panel pass each coedge keeps the actual
pcurve used for the probes. Sewing attaches it by arc and side. Reversal
changes traversal, including after the face orientation pass.

For orientation the exporter approaches the solid from both ends of a
line. For shell nesting it uses the same vertex witnesses as before,
starting a pair of opposite rays at each witness. It visits conservative
face boxes in order of possible intersection and stops beyond the nearest
hit plus tolerance. Two agreeing face-interior transverse crossings are
required. It uses the full OCCT solid classifier when a query remains
ambiguous. As before, this assumes that the trim arrangement has resolved
all shell intersections. See `lean/SweepTrim.md` in cad-kernel.

## Compact exchange splines

For generated polynomial contact charts above 10,000 poles,
`compact_chart.py` tries removing repeated interior knots. This leaves
the parameterization, degree and distinct break locations in place.
Inherited source faces, swept edge definitions and rational splines
bypass this step. The original pole counts still determine which
incident panel supplies the first spatial lift.

The first derivative jump at each knot filters out impossible removals.
Higher derivative jumps suggest a multiplicity. A banded least-squares
solve proposes new poles. Reinsertion of the original knots and midpoint
subdivision give a coefficient check over both halves of every span,
including regions outside the trim. Rejected spans regain knot copies.
If the check fails or the saving is too small, the input axis is retained.

The additional displacement budget is 0.02 nm relative to the existing
exchange chart on its parameter rectangle. See the contact chart section
of geomsolver's `rust/cad-kernel/lean/SplineBudget.md`. The numerical check
uses binary64 with a roundoff allowance. The analytical surface, derivative
error and the rounding of the STEP text are outside that bound. Run the
STEP regression when changing these charts.

## Turning sections

On a dense turning contact the exporter tries a cubic transverse
coordinate change. It keeps the time sections and both strip boundaries
and puts more interpolation points near the boundaries. Trim stations,
cap corrections and pinch vertices use the inverse coordinate map.
The identities and secant bounds are in geomsolver's
`rust/cad-kernel/lean/ContactDegree.md`.

The initial grid has 72 by 24 spans plus any interior pinch knots.
Four additional contact solves per span on each perpendicular knot line
check the interpolation independently in each direction. At a trim
station both directions can require refinement. The checks use a normal
displacement threshold of 0.4 nm and a total displacement threshold of
160 nm before local trim projection. The second check limits tangential
drift. The existing 1 nm station and paired-trim checks remain in place
after correction. These are sampled checks.

The exporter bisects the implicated intervals and reuses nodes whose
coordinates match exactly. If the chart is singular at a probe, the
retries run out, or the grid reaches the original span budget, it
retries the original uniform 96 by 36 chart. The ordinary 48 by 16
attempt still runs first. Contact solves stop evaluating individual
stations that have already converged to the tighter step tolerance.

## Shared derivatives in chart construction

Rebuild the release example `trim_kernel` alongside the exporter after
updating it. The optional library also evaluates contact charts. With
a missing or older library the same solves use SciPy.

For two velocity splines on a common time basis, `chart_twist` evaluates
the linear velocity, angular velocity and both rates from the same span.
For a biquadratic, bicubic or mixed quadratic/cubic source,
`chart_contact` also reads each active homogeneous pole once per sample
to form the six local rows for position, tangent and second derivatives.
It preserves the material parameter, time and extrapolation on the
first and last polynomial pieces. See `lean/ChartJets.lean` in geomsolver.
Other degrees and unsupported knot layouts use the existing evaluator.

The same interpolation nodes, convergence rules, direction tests and
trim checks apply. This accelerates the analytical evaluator used to
construct exchange splines. The STEP representation is still interpolated.
The main thread constructs ordinary supports while the workers solve
contact charts, then collects all results in their original wire order.
