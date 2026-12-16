# Analytical Benchy sweep

This development example uses the integration boat from the cad-kernel runner. Run it from the runner's `kernels/cad-kernel` directory with the matching geomsolver checkout and a Python environment with NumPy, SciPy and cadquery-ocp.

Build both examples, then run the complete sweep with STEP readback.

```sh
cargo build --release --example analytical_benchy --example trim_kernel
OPENBLAS_NUM_THREADS=1 python3 examples/sweep_benchy.py swept.step
```

This command uses the same 192 intervals and 5e-7 mm inset alignment
as the diagnostic commands below. It starts the tracer before importing
the Python CAD libraries and waits for a successful exit before reading
any trace data. Temporary files live beside the destination. A hard
link makes the final file available only after solid validation and
STEP readback. Choose a new filename on a filesystem supporting hard
links. Set `CARGO_TARGET_DIR` for both commands if using a custom build
directory.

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

For STEP, the exporter evaluates the contact equations in regular parameter charts and interpolates exchange splines. Straight, oblique and turning projections handle different folds. At a self-contact pinch the two visits may require different faces. Additional cuts share vertex and edge identities. No surface mesh, voxel field or spatial welding supplies the boundary.

## Interpreting the result

The exporter also supports incomplete diagnostic inputs. A written file alone does not imply a solid. For a complete exchange, check all of the following.

* There are no skipped panels. Every paired trim passes the sampled 0.000001 mm test.
* The exporter prints a nonempty list of shells per solid. It checks closed oriented shells and uses containment to identify cavities.
* After STEP readback the face and wire counts, paired edge incidence and shell counts agree. OpenCascade validates the result.

The gap checks measure consistency of the two surface traces at sampled positions. They do not bound the global Hausdorff error of the solid. Seed coverage, numerical continuation, source tolerance and STEP interpolation affect the result. Inspect the trace error counts and run independent geometry checks before relying on the model.

## STEP readback and solid validation

The complete sweep uses an independent OpenCascade writer process.
As soon as shell orientation and cavity assignment are final, the
exporter writes an OCCT binary B-rep snapshot beside the temporary
STEP file. The worker reads the snapshot and writes STEP while the
parent validates each original solid. This avoids concurrent access
to mutable OCCT geometry. Allow room for the snapshot (about 51 MB
on the integration boat) in addition to the STEP and trace files.

The parent waits for both checks on the original assembly and a
successful writer exit. It then reads the finished file with
`STEPControl_Reader.ReadFile`, transfers its roots and performs the
same face, wire, edge, validity and shell checks as the diagnostic
command. Only the complete sweep overlaps the work. The individual
diagnostic stages keep the original in-process writer.

The binary round trip may renormalize analytic directions at rounding
precision, so the STEP text can differ from the direct exporter. No
meshing, changes to the trim curves or relaxation of the solver or
validation tolerances are involved.

## Construction performance

For repeatable comparisons set `OPENBLAS_NUM_THREADS=1` before running the Python example. Spline contact charts run on up to four workers. Their results are consumed in wire order to preserve the choice of the first surface used to construct a shared spatial curve. The exporter reports preparation, trim refinement, sewing through write completion, STEP parsing, reconstruction and validation. Writer time overlaps solid validation and is included in the sewing-through-write time. The Rust trace and separate topology audit are outside these times.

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
error and the rounding of the STEP text are outside that bound. Keep the
shared-curve and readback checks enabled.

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
