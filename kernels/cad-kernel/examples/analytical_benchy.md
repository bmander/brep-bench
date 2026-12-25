# Analytical Benchy sweep

This development example uses the integration boat from the cad-kernel runner. Run it from the runner's `kernels/cad-kernel` directory with a Python environment with NumPy, SciPy and cadquery-ocp.

The draft pins the kernel revision from [geomsolver#1287](https://github.com/bmander/geomsolver/pull/1287).
The scoreboard case, `src/cases/swept/tumbling_benchy.rs`, needs none of
what follows: it makes one kernel call, `swept::shell::sweep`, which does
in Rust and without Open CASCADE what this example does in two programs.
Through the bench's own harness on four cores, run with `--timeout 120`,
four runs took 92 to 107 s, and it writes a 31 MB STEP stating 1 µm. This example stays as the independent route.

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

For one to 32 unresolved ends after primary continuation, the runner
tries a smaller search before full retries. It keeps the alternate
section grid but only starts traces on generator pairs within two
junctions of an open arc, plus any pair within one grid pitch of an
open end. A long arc can reach outside that spatial neighborhood.
Continuation still follows the whole arc. The trial is intentionally
incomplete. It contributes only through the normal component exchange
and must close the entire merged network after branch ordering. If it
fails, the runner restarts full retries from the unchanged primary.
See `lean/TrimRetry.lean` for the graph neighborhood and score policy.

For trial moving projections, each degree-seven span shares endpoint
controls with its neighbors. Solving only the interior rows gives a
sparse interpolation operator. The extended grid still uses the full
banded interpolator and all boundary and interior checks. The conditional
row identity is in `lean/ChartRefinement.lean`. Large unweighted grids
transfer to OCCT as an in-memory BinTools record when its writer matches
a reference sample. The actual returned surface must serialize to the
same bytes or construction falls back to individual pole assignments.

Each tracing runs through interval continuation, branch ordering and
clipping before the runner compares it with another grid. If the primary
network closes, the runner skips the retry grids. Otherwise it exchanges
whole components between compatible junctions, checks the resulting
branch order, and accepts only a strict reduction in the pair
(unassigned ends, open wires), compared lexicographically. Ties and failed
retries keep the earlier network. The native sweep rejects open wires
and invalid solids. Set `BENCHY_PRIMARY_ONLY=1` to test the first grid alone.

On a fitted B-spline edge with an inverse pcurve, the solver can use the
declared source uncertainty to continue near-tangent contacts. It checks
for a second contact at the same material parameter and bounds inverse
motion normal to both tangent planes over the bracket. This local bound
allows tangential drift. It does not certify the global surface error.
At a self-intersection approaching a cap, a visit time can replace the
spatial section in the continuation solve. Both visits still have to stay
on their respective knot spans, advance monotonically and pass the
visibility checks.

If the terminal samples on a smooth edge have passed a fold, the
solver walks back the negative run on one material edge. It requires
the same incident sheet to stay negative and the material parameters
to remain ordered. It re-solves the transition from the last regular
sample. The event has to lie strictly inside the sign-changing interval,
including at a repeated knot. A cap and two incident edge sweeps can
also close on their shared source vertex across a periodic chart cut.
The cap residual uses the nearest periodic lift during the solve.
See `lean/ContactSupport.lean` and `lean/TrimRetry.lean` in geomsolver.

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

The ordinary STEP writer conditions the private exchange copy. Where
a face misses its shared vertices by more than 1e-7 mm, the writer
solves simultaneous linear endpoint equations for the local polynomial
poles. A candidate must match all endpoints within 1e-8 mm in the solve
and respect an additional 2e-6 mm bound on displacement. The estimate
uses convexity over the clamped chart and includes terminal polynomial
growth if the trims extend outside it. Unsupported supports, unsolved
constraints and excessively large systems keep the original poles.

The endpoint solve uses the release trim kernel to bound extrapolation.
Without that kernel the writer skips the endpoint edits. A trial
that exceeds the pole budget can redistribute the correction in
the null space of the endpoint constraints. The final budget and
residual checks apply to every accepted solution.

For a short edge (nonloop chord below 1e-4 mm), or a seam on a chart
with a closed edge, the writer can multiply both surface knot vectors
and all spline pcurve coordinates by 128. This changes the UV units
while preserving the 3D curves. It helps avoid loss of short features
to importer tolerances. An invalid face rolls back locally. See
`lean/StepCondition.lean` for the algebra and `lean/SplineBudget.lean`
for convex blends. These are exact-arithmetic identities. Neither
establishes how an external reader will heal the model.

To retain intermediate files and run the separate topology audit, use
the individual stages instead. The diagnostic exporter also accepts
incomplete networks.

```sh
cargo run --release --example analytical_benchy -- 192 - topology 5e-7 align-insets > traces.csv
python3 examples/audit_topology.py topology traces.csv
python3 examples/trim_panels.py topology traces.csv diagnostic.step
(cd examples && python3 -m unittest test_contact_chart test_sweep_solid test_compact_chart test_trim_sampling test_step_readback)
```

The source incidence allowance is in millimetres. Some versions of the boat fail their own source check. The final argument lets the example align parallel inset planes on a working copy within the allowance. It prints the affected faces and displacement. Omit that argument to test unchanged input. The integration boat construction stays unchanged.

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
The 1,031-face source produced a roughly 480 MB sweep snapshot in
addition to the STEP and trace files. The diagnostic command uses an
in-process writer. Ordinary export does not reopen the STEP file.

For models above one million entities, the writer keeps the transferred
model and its protocol but emits DATA in batches of 65,536 entities.
A fresh encoder per batch releases the accumulated text while the
single model supplies the global reference numbers. The header and
trailer occur only once. This addresses peak memory. It does not reduce
the number of poles or switch to a mesh representation.

The regression tests run `STEPControl_Reader.ReadFile` and transfer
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

## Timing adjacency and closure separately

To isolate the sweep from the time to build the input, supply a native
cad-kernel B-rep written with `swept::dump::write`. The example validates
that source, then constructs the sweep from scratch. No traces are loaded.

```sh
BENCHY_SOURCE=boat.json BENCHY_PRIMARY_ONLY=1 \
  target/release/examples/analytical_benchy 192 - - 5e-7 align-insets >/dev/null
```

The second dash skips the support and topology files. Setting
`BENCHY_PRIMARY_ONLY` skips independent retry grids and still runs
interval closure and branch ordering. An open primary network fails this
diagnostic. A closed network still needs native solid construction and
validation through the full example above. Unset both variables for the
standard benchmark.

## Trim-aware polynomial STEP exchange

This is an experimental, opt-in export pass. It works on the writer's
private copy of the completed model. The native sweep and default writer
are unchanged. Use a large temporary volume for the intermediate STEP,
compact file and independent import. A reference export may also be needed.

```sh
cargo build --release --example analytical_benchy --example trim_kernel --example compact_points
export OPENBLAS_NUM_THREADS=1
BENCHY_COMPACT_STEP=1 python3 examples/sweep_benchy.py small.step
```

For short entity names and shared surface point records, use the
following variant with a freshly built `compact_points` binary.

```sh
BENCHY_COMPACT_STEP=packed python3 examples/sweep_benchy.py packed.step
```

On large open polynomial grids (at least 40,000 poles) the packed
variant also tries degrees three and four along the two axes. It
interpolates each original span on Lobatto nodes and bisects spans
that exceed a directional proposal threshold. The candidate must
reduce the existing control count. A final comparison re-extracts
the original and trial surfaces on a common refinement, including
the terminal extensions needed by the trims. Together with any
endpoint adjustments in this fit, the displacement bound must be
at most 0.18 µm on the complete chart.

If the best grid still needs at least 15,000 controls, the packed
exporter also tries merging adjacent spans at the original degree.
Each pass interpolates the original spline on pairs of intervals.
It retains difficult breaks and shares the endpoint of surviving
pieces. The second axis uses the support of the new first axis. If
any fitted coedge endpoint misses its vertex by more than 1e-7 mm,
the exporter retries with the containing intervals protected on
both axes. It drops the proposal if the retry still misses.
A merge must save more than 35% of the remaining controls. After
rounding, endpoint correction or periodic conversion, the returned
OCCT poles are compared with the native surface on every retained
half-cell. The limits are 0.83 µm on the surface and 0.21 µm on trim
cells. A U-periodic surface uses the tighter limit everywhere over
one period. The exporter also includes terminal extrapolation in
the comparison. These checks bound exchange displacement relative
to the native splines. See `lean/SpanMerge.lean` for the conditional
coefficient bound in exact arithmetic.

When a successful readback changes adjacency, the packed exporter
uses the graph difference to exclude implicated span merges in one
retry. If no changes can be isolated or a retry fails, it disables
all merges and then degree reduction as needed. Each retry starts
with a pristine copy. The exporter skips duplicate attempts.
The native construction and dense reference stay unchanged.

The exporter applies the vertex and UV
conditioning pass before writing, and runs `compact_points --packed`
(the flag follows both paths). The packer also interns repeated controls
across supports and reassigns labels by frequency. Some readers require
long names. The ordinary packed path requires exact face/edge incidence
on independent readback. The separate partition and reparameterization
experiments have their own comparison baselines and budgets.

For iteration on the same native model, start with a BinTools snapshot
from the exporter. This path skips tracing, surface fitting and sewing.

```sh
python3 examples/compact_step.py source.brep small.step
PYTHONPATH=examples python3 -m unittest test_exchange_spline test_step_readback
cargo test --release --example trim_kernel --example compact_points
```

The 0.001 mm budget is for displacement from the input B-rep at fixed UV.
It excludes the upstream sweep approximation and any changes a CAD
importer makes during healing. This procedure does not certify the swept
set against the entire continuous motion.

* For polynomial supports, restrict both tensor nets to common unit
  cells with the Rust blossom map and degree elevation. Keep the original
  UV frame and both curves of each periodic seam. Rational supports,
  unsupported degrees and unhelpful fits keep the original geometry.
* On ordinary faces intersect the row and column trim envelopes. On
  large faces split the knot spans, enclose boundary subarcs by their
  Bézier hulls, and include every touched cell. Away from those hulls,
  replacing arcs with chords preserves parity. The input wires must form
  valid closed trim loops. Unsupported trims use full-domain bounds.
* Fit candidate knots by least squares. For large nets group transverse
  control points by occupied intervals and solve banded systems. Preserve
  all poles affecting the trim during interior rounding. Exterior poles
  reuse their nearest active neighbor. The STEP postprocessor shares
  repeated Cartesian points and leaves numerical tokens intact.
* Independently compare final Bernstein coefficients on every retained
  cell. The three coordinate bounds give a Euclidean displacement bound
  by convexity. See `lean/TrimmedSpline.lean` in geomsolver for the
  exact-arithmetic argument. Knot extraction, trim enclosure and floating
  point evaluation in the exporter remain implementation assumptions.
* Write privately, import with the standard STEP reader, and require OCCT
  validity, the original wire histogram and shell counts, and edge and
  vertex tolerances no larger than 0.001 mm. Check wire counts per face
  and the full edge-to-face graph directly on the STEP entities before
  healing. If the importer changes the graph, export and read back a
  private unsimplified reference. For a mismatch, restore original
  supports on the affected faces and retry. Accept an extra degenerate
  use only on a restored face when both ends are the same vertex, a
  whole-curve Bernstein enclosure lies within 0.001 mm of that vertex,
  and all other adjacency matches the reference. Otherwise expand the
  restored set once to neighboring faces and require an identical
  readback graph. A residual mismatch or invalid solid stops publication. This comparison adds time and RAM. The
  one-micron importer tolerance check applies to the candidate. The
  original export is used only to compare the behavior of the reader.

### Partition large trimmed regions before exchange

Use the same dependencies and release examples as for compact exchange.
Set `BENCHY_PATCH_STEP=1` for either entry point.

```sh
BENCHY_PATCH_STEP=1 python3 examples/sweep_benchy.py partitioned.step
BENCHY_PATCH_STEP=1 python3 examples/compact_step.py source.brep partitioned.step
PYTHONPATH=examples python3 -m unittest test_patch_partition test_exchange_spline test_step_readback
```

Partitioning changes the face count. It runs on a private copy after
native construction. The readback reference is the solid after exact
restriction and before fitting. Ordinary STEP export is unchanged.

1. Enclose each trimmed domain in its knot grid. For either direction,
   merge consecutive spans into bands. The Rust recurrence charges each
   band for its bounding rectangle, weighted by knot multiplicities, plus
   a fixed seam cost. It minimizes that additive estimate. Measured file
   size also depends on repeated points, numeric precision and trim edges.
2. Trial the cuts with OCCT on a separate face, keeping native UV values.
   Crop to containing knot rectangles. Compare fitted control counts with
   a whole-face fit, discounting repeated poles. A lower degree on the
   existing grid can be cheaper than cutting. Every such proposal must
   pass the common-cell coefficient test.
3. Apply independent beneficial plans in descending order of estimated
   savings. Propagate each divided boundary edge to neighboring faces.
   Discard stale plans. Check seam pairing, Euler characteristic, shell
   structure and validity. A failure in final assembly aborts export.
4. Project the trim boxes onto the parameter rectangle for basis support
   selection. For a trim extending a fraction d past an endpoint cell,
   multiply that cell's error bound by (1+2d) to the power of the degree.
   Apply both factors at corners. Check the fitted faces and the complete
   native solid before writing and performing the STEP checks above.

See `PatchPartition.lean` in geomsolver for the Bellman conditions, coverage,
seam and extrapolation lemmas. They concern exact arithmetic under the
stated assumptions. The OCCT splitting operation, numerical fit, serialization
and importer healing are checked separately.

### Trim-weighted contact coordinates

`BENCHY_CONTACT_STEP=1` enables the partitioned exchange path plus a
comparison of three fits on large polynomial faces. Rebuild both Rust
examples before use. For a saved native solid run

```sh
BENCHY_CONTACT_STEP=1 python3 examples/compact_step.py source.brep contact.step
PYTHONPATH=examples python3 -m unittest test_contact_coordinate test_patch_partition test_exchange_spline test_step_readback
```

The new coordinate is a strictly increasing piecewise affine function
of each original parameter. At an interior knot, collect the two one-sided
derivative vectors A and B for the transverse controls that influence
the retained region on both sides. Rust uses the ratio (A·B)/(A·A)
when it explains most of the speed jump and keeps the map well conditioned.
Normalize the cumulative widths to retain the original endpoint coordinates.
The two transverse directions are fitted in succession. Changing an axis
can make a neighboring span more expensive, so the exporter also tries the
same budget in the original coordinates. It ranks candidates by estimated
storage cost and falls back to an accepted ordinary fit or the input support.

The knots of the surface and the face's parameter curves must change
together. Split the latter at hinge crossings, then transport each piece
by the corresponding affine map. Check the Bernstein hull on each piece
and re-extract the mapped coefficients. Keep the edge's 3D geometry,
parameter range and ownership. Reject unresolved crossings. Periodic
supports only use full-period fitting without warping.

For each retained cell, compare the new and old Bernstein nets at
corresponding local parameters with the same degree. The numerical
displacement ceiling is 0.0009 mm on the retained region with a tighter
0.00001 mm limit in trim cells for the new candidates. Validate the
remapped face privately and check the complete solid before STEP transfer.
`ContactCoordinates.lean` proves the least-squares ratio, the speed
matching identity and affine transport through de Casteljau evaluation
under exact-arithmetic assumptions. The export uses floating point and
does not establish a continuous-time error bound against the input motion.

Readback can fail on a face whose own coefficient test and native
validity checks passed. In contact mode the exporter first imports the
unfitted segmented reference. It then checks the candidate for invalid
faces, changed incidence and additional degenerate uses. An extra
degenerate use needs a whole-curve enclosure about its single vertex.
Every other incidence must agree with the reference. On a localized
failure, retry the affected faces and their immediate neighbors with
the earlier simplifier, starting from a fresh snapshot. A further local
failure triggers one retry with original supports. Unexplained changes,
a remaining invalid solid or an excessive tolerance stop publication.
Reference readback and any retries can be expensive.

### Adaptive polynomial spans

Build the release examples as above. Set `BENCHY_ADAPTIVE_STEP=1` for
the optional contact export with adaptive knot removal. For example, run

```sh
BENCHY_ADAPTIVE_STEP=1 python3 examples/compact_step.py source.brep adaptive.step
```

The adaptive pass groups polynomial pieces inside the same tensor spline.
It adds no topological seams. The existing partition pass still runs first.
The pass considers nonperiodic, nonrational supports with at least 20,000
poles and an estimated remaining cost of at least 10,000 poles. It tries
both fitting orders and compares the resulting storage costs with the
ordinary fit before the contact-coordinate search.

At a junction, extract the two adjacent half-spans in Bernstein form.
For order j the derivative at the end is a finite difference times a
falling factorial divided by the span width to power j. The common
factorial cancels. Scale both sides to the shorter width and divide
each successive difference by two. An error of at most e in each
coefficient produces at most e in every normalized difference. A jump
larger than the sum of the scaled errors rules out this continuity
order under those directional coefficient constraints. In a degree d
spline it requires multiplicity at least d-j+1. A knot with no such
obligation may be removed. The proposal uses 80% of the threshold to
leave headroom for a simultaneous fit. The first obstruction alone
does not establish existence of a fit or a minimum geometric error.

Group columns by their trim obligations. On each group solve the weighted
banded system and refine near failing cells. A weak penalty toward source
values at the Greville abscissae controls poorly determined poles near
thin trims. Check the final net on all original half-spans, including
breaks that disappeared, after rounding interior poles and filling the
exterior. Reject excessive control hulls, trim error above 0.00001 mm or
retained error above 0.0009 mm. The existing private face, native solid,
STEP readback and restoration checks still apply.

`AdaptiveSpans.lean` proves the normalized error propagation and the
junction obstruction assuming Bernstein extraction and matching scaled
jets. `trim_kernel/adaptive.rs` evaluates the junctions. The solver and
the tensor audit in `adaptive_spans.py` use floating point. The reference
is the native B-rep. These results do not certify the distance between
the original continuous motion and that reference.

### Independent degrees on trimmed regions

Set `BENCHY_TRIM_DEGREES=1` to include a second partition search before
adaptive STEP simplification. Build the release trim kernel and compact
point writer first, then run

```sh
BENCHY_TRIM_DEGREES=1 python3 examples/compact_step.py source.brep panels.step
```

For each nonperiodic polynomial support with at least 100,000 controls,
try reducing the degree along one direction at a time. Extract the
difference from the original on each half-span in Bernstein form. Track
separate local degrees for retained cells and cells touching an existing
or prospective trim. Trial degrees are proposals only. The joint error
of the final two-direction fit must pass a separate audit.

Consider cuts at existing isoparametric knots. A trim hull crossing count
limits the candidates and sets a seam charge. Each strip takes the maximum
degree in each direction over its active cells, including the stricter
requests at both cut ends. The Rust dynamic program scores a full C0
rectangle with discounted references outside the active domain. It
explicitly charges for the cut. This is an estimate of storage. The
actual shell can contain multiple disconnected faces in one strip.
Price each fitted component and charge for every additional face before
accepting a proposal. Compare both directions to the unsplit fit.

Decomposition uses the existing OCCT shared-edge partitioner. It rejects
degenerate cuts and checks paired edges, Euler characteristic and native
validity. A cut on an incident edge invalidates an earlier plan. Each
fitted component must also pass the parent coefficient test over its
actual wire, with the same 0.0009 mm displacement and 0.00001 mm boundary
budgets. The exact segmented snapshot remains available for STEP
readback comparison and restoration. The separate flag leaves ordinary
export unchanged.

`TrimDegrees.lean` proves the componentwise degree rule given the screened
requirements, monotonicity of the cost model and a shared-trace error
bound. `PatchPartition.lean` covers the additive dynamic program. These
results do not establish globally minimal spline degree or file size.

Readback can reject a panel even when its private shell passes. The
degree exporter first runs on a private topology copy. If the reader
identifies a failing child, discard all cuts on its parent and retry
once from the clean input. For unlocalized validation failures or a
second rejection, rerun the existing adaptive export on the input
without the degree cuts. Every path requires independent STEP import
before replacing the destination.

For an independent check of an imported polynomial panel in the same
parameterization, use `trim_degrees.audit_readback(parent, child, boxes)`.
It refines both knot grids and includes the complete UV trim rectangle.
When the terminal knots differ slightly after STEP rounding, the end
polynomial is extracted directly on the exterior interval. Applying
a growth factor to the final common interval can be ill-conditioned
when that interval is only a few ulps wide. The extension is explicit
and opt-in. The ordinary blossom routine still rejects exterior spans.

### Measuring chart complexity

The research routines in `contact_complexity.py` consume analytical
contact samples in mm. Build the release trim kernel to use
`obstructions(KERNEL, samples, degree)`. Its input is a rectangular
array of equally spaced samples in the parameter under test. Use NaN
outside the trim. The output gives disjoint open witness intervals and
transverse row indices. A degree d continuous polynomial spline needs
at least one interior knot per witness in that direction. This assumes
an accurate sample oracle and fixed coordinates. It does not apply
across a change of parameters or to rational approximations.

`graph_atlas(train, validation, tree=cuts)` fits independent polynomial
heights over local principal planes. Supply an empty list for cuts.
Pass optional `domains=(train_uv,validation_uv)` to keep cuts in source
coordinates when distinct sheets come close in space. The prefix tree
records a split followed by its left and right subtrees. Points strictly
below the cut go left. Patch coefficients are tensor Chebyshev
coefficients in the normalized local plane, with the second index
varying fastest. The first two coordinates of each graph are affine.

The error is measured vertically at each contact sample. A small
residual gives a nearby point on the polynomial support. It does not
certify continuous accuracy, a bijective chart, valid trims, or a sewn
solid. The experiment is independent of the production STEP exporter.

### Sewing polynomial graph charts (experimental)

Use `graph_sew.install(part, face, model, kernel, refits)` on a private
native solid. Pass the chart tree for that face, the release trim kernel
and an empty dictionary for any locally refitted charts. The call returns
the new shape and per-panel edge statistics. It can change shared vertex
tolerances even if a later check fails. Discard the copy on failure.

The prototype accepts a single trim circuit on a polynomial support,
coordinate cuts and simple two-crossing plane sections. A chart can
produce multiple connected panels. Shared cuts subdivide the incident
wire on both faces. An affine projection of each space curve supplies
its pcurve on each local height graph. The Rust kernel bounds the
Bernstein coefficients of the height residual on each complete curve
span. The exact-arithmetic statements for projection and the convex
hull bound are in `GraphSew.lean`. Floating-point evaluation, root
discovery, section fitting and interior surface accuracy remain numerical.

Run `test_graph_sew.py` with the release kernel built. Check every new
shell, paired uses, solid validity, STEP topology and readback geometry
separately. This experiment does not change default export.

### Polynomial seam simplification (experimental)

`seam_step.simplify(data, report)` accepts the compact, densely numbered
millimetre STEP bytes produced by the private OCCT export above. Pass
a text stream for the per-curve audit. It requires the release trim
kernel with `trim_seam`. It returns new bytes with the same entity IDs
except for removed control points. Run once on a fresh export. This
reader is specific to this writer and does not handle arbitrary STEP.

The space curve and the two parameter curves can each keep their
original parameter and endpoints. Only polynomial curves with private
point records are eligible. For a plane or a clamped polynomial support,
charge a parameter change against maximum derivative control lengths in
each direction. Skip unsupported, extrapolated or periodic cases.
The default **incremental** budgets are 0.03 µm per space curve and
0.02 µm per incident parameter curve. The triangle inequality leaves
0.95 µm for the old edge-to-support gap under a 1 µm limit. Establish
that allowance separately when an absolute accuracy claim is required.

The Rust fitter restricts the source and candidate to the same intervals
and degree. It fits the Bernstein coefficients by banded least squares
while fixing endpoints. Repeated subdivision of the residual gives
tighter enclosures for high-degree curves. The Python driver adds
breaks and restores local knot multiplicity on failed spans. It keeps
the source whenever the proposed records are larger or fail the budget.
`SeamReduction.lean` proves residual transport and both de Casteljau
restriction identities in exact arithmetic. Rust uses floating point.

Always compare the written STEP graph and validate a complete readback.
This prototype leaves default production export unchanged.

After the seam pass, `share_controls.rs` can intern surface control
point records across OCCT panels using exact STEP token equality.
It reads standard input and writes standard output. The compact writer
places the point records immediately after each spline surface. The
sharing tool rejects references crossing between those records and
other kinds of entity. Use a private output stream and check process
success before consuming it. Face, edge and surface entities stay distinct.

### Optional two-parameter support exchange

The tensor study works on polynomial supports after seam exchange and
before cross-surface point sharing. Rebuild the release trim kernel.
Pass a clamped polynomial control net and conservative trim hulls to
`tensor_reduction.candidate`. Coordinates are in millimetres. The default
displacement allowances are 0.00012 in the interior and 0.00000002 in
cells touching the trim. A missing trim mask protects the full rectangle.
Only the study adapter converts eligible closed supports to a virtual
clamped basis with duplicate end rows.

The least-squares proposals vary knot multiplicities independently along
the two axes. Restore local knot windows around failed cells and repeat
the complete test after any such change. The Rust routine bounds each
component of the Bernstein difference, subdividing along the direction
of greater control variation. TensorReduction.lean proves the scalar
subdivision, transposition and enclosure results in exact arithmetic.
Extraction and evaluation use floating point.

Only the full exchange protocol can accept a replacement. Recheck the
imported domain and compare the imported surface to the source at the
same parameters. Restore failed supports and repeat the complete readback.
A valid solid can still have an altered trim or large surface discrepancy.
The support displacement measures a change from the incoming surface.
The original sweep error, edge and pcurve errors require separate accounting.
The default writer is unchanged.

### Interior patches with fixed boundary curves

The optional inlay study splits a clamped polynomial face at four interior
knot lines. Use `patch_inlay.rectangle` with complete conservative UV trim
hulls. The Rust histogram search maximizes the number of original poles
whose open basis support fits inside a single trim-free rectangle. It
prices the full knot windows, including repeated knots. The caller must
check the actual byte cost after constructing the replacement.

Use `tile` for the original restricted surface and `sides` for its four
fixed edge curves. `propose_tile` returns the independent net and two
numerical displacement bounds in mm. Require both bounds to fit the
budget before committing the change. Only call `clear` on a copy whose
face will have that exact rectangle excluded by a new inner wire.
InteriorPatch.lean proves the stencil locality implication and boundary
row identities in exact arithmetic. The fitter uses floating point.

The study writer sews each of four new edges by identity with a UV line
on both charts. The outer trim and original 3D seam geometry remain
fixed. The interior support is allowed a bounded displacement at that
seam. Recheck the new STEP graph, validity, support locality, geometric
bounds and every new edge after import. This pass leaves the production
writer unchanged.

### Optional decomposition of the surrounding face

After a rectangular patch is sewn, the remaining chart is still a full
tensor grid. The rim experiment partitions its complement into four
bands and retains the original inner edges. The STEP adapter expects a
single outer wire and one rectangular hole. It tries both directions
and normalizes the outer wire to positive cyclic order. Pass four
distinct, ordered, transverse crossings to `rim_bands.layout`. The Rust
planner rejects empty bands and interleaved crossings. Each band uses
its outer arc, the next spoke inward, the reversed inner edge and its
own spoke outward. Each spoke has two opposite uses.

`RimBands.lean` checks cell ownership, area and spoke pairing for this
layout. This assumes that the outer arcs fall inside their respective
bands. Intersection isolation, classification of arbitrary trim wires,
floating point error and imported shape validity remain separate checks.
Restrict the three spline representations of each split edge over the
same intervals. Split the neighboring wire at the same vertices. Compare
the new support with its restriction, including the trim, then validate
the complete sewn STEP. A positive cost estimate alone cannot accept
an edit. These routines do not change the default exporter.

### Optional two-sided tangential correspondence

For a polynomial STEP support and a proposed replacement with the same
breaks, call `tangent_transport.compare` on both nets and the input UV
hulls. Check every cell against its own returned limit. Contact with a
trim forces comparison at identical coordinates. With a periodic U seam
use a virtual clamped representation, collect both oriented coedges with
`compact_step.boxes(face, False, allow_seams=True)`, and pass
`periodic=True`. The unfolded wire must close in the covering plane.

On a whole interior cell the Rust kernel can subtract a polynomial UV
shift from the fixed-coordinate residual using interval bounds on both
secants. It checks both directions and can cross a continuous knot only
inside a rectangle of eligible cells. TangentTransport.lean proves
the scalar secant and transport inequalities in exact arithmetic.
The comparison bounds geometric displacement, with no claim of a single
invertible reparameterization. The controls for the correspondence are
temporary. Only the replacement surface goes into the STEP file.

`tangent_transport.shorten` proposes shorter decimal coordinates for
interior controls. Always test the serialized support again with imported
trims and check topology. Healing can change which cells are exposed.
The bound is relative to the input support, computed in double precision,
and cannot certify the accuracy of the earlier sweep. This experiment
leaves the default writer unchanged.

### Optional removal of control rows and columns

Use `grid_elimination.candidate` to try complete knot removals on a
clamped polynomial chart. For each knot copy, inverse insertion has
one redundant equation per transverse control and component. Its
alternating left null vector determines a weighted minimax correction.
The Rust kernel solves inward from both ends and checks reinsertion.
A final Bernstein comparison checks the accumulated displacement of
both directions on retained cells. Keep the original knot window
available for the independent STEP readback.

For positive rational charts, `projective_grid.candidate` tries a
smaller degree along the second axis. It interpolates four homogeneous
coordinates, splitting only failed spans. In `projective_grid.cells`
the Rust comparison uses a lower bound on source weights, an upper
bound on the Cartesian candidate controls and separate homogeneous
numerator and weight residuals. Reject nonpositive restricted weights.
A polynomial control comparison alone cannot handle varying weights.

The exact arithmetic arguments are in GridElimination.lean. Both
algorithms require conservative trim coverage. Check imported supports
against both input and imported trim hulls, restore failed charts, then
validate the complete new file. This is an experimental exchange pass.

### Coupled spline row fitting

For an optional exchange-only reduction of a trimmed polynomial chart,
run `grouped_fit.candidate` with the same inputs as the polynomial
grid pass. Try the two methods as alternatives from a common source.
Neighboring control rows can move together while preserving the surface
within tolerance even if an individual inverse insertion fails its pole
box. The candidates here reduce knot multiplicities at unchanged degree.
A fixed-UV comparison with `joint=True, transport=False` also supports
two independently coarsened charts on the union of their breaks.

The multiplicity estimate compares derivative jumps to the influence
of displacements at Chebyshev extrema in the two neighboring spans.
The Rust kernel uses banded Givens rotations on all rows of each axis,
sharing the factorization across columns with identical trim weights.
Refit after reinstating knot copies near large sampled residuals. See
GroupedFit.lean for the exact scalar identities and the optimality of
the discrete solve under the stated triangularization hypotheses.
The sample objective and the derivative estimate only guide the search.
Test the finished, rounded tensor net on every retained half-cell and
repeat after STEP import. Reject any failing replacements and rebuild
from the source. Reusing an earlier input requires the same parameter
charts and trims and the error allocation applicable to that input.

### Checking the actual trim curves

For a clamped polynomial chart, collect `arcs = curve_guard.capture(face)`
and pass `arcs['b']` and `arcs=arcs` to `grouped_fit.candidate`.
The oriented pcurve spans and the chords used for winding must come
from the same traversal. Include both coedges of a periodic seam.
Unsupported pcurves require keeping the existing chart or using a
different complete enclosure.

The candidate search uses the interior allowance throughout the occupied
domain. Samples on each pcurve drive knot restoration at the tighter
edge allowance. For acceptance, `curve_guard.check` compares the entire
occupied domain and independently bounds every arc on the common
Bernstein grid. It uses closed hull intersections, including zero-width
ranges, on every relevant periodic copy. Rust restricts the residual
polynomial in both directions and subdivides inconclusive curves.
Depth exhaustion rejects an unresolved arc. Endpoint extrapolation
boxes use the full enclosure. See CurveGuard.lean for the identities
and assumptions. A failed cell's value is a rejection indicator,
since subsequent arcs in that cell may have been skipped.

Repeat the check after STEP import against the original arc set and
the new one. Preserve the previous export for comparison when fitting
from an older, higher-precision reference. Check the complete solid
and the original edge incidences before accepting the exchange file.

### Joint interior and boundary constraints

Use `joint_fit.candidate(chart, arcs, inner, edge)` to try smaller
polynomial grids on a fixed UV chart, with `arcs` from
`curve_guard.capture`. For each proposed knot space use a shared
signed pole correction for all trim and interior constraints of each
Cartesian coordinate. The LP minimizes the sum of absolute pole
corrections. The two nonnegative parts of each correction are bounded
in units of the interior budget. Periodic seam copies use the same
unknown. Each finite problem proposes a net. Test its entire occupied
domain and the continuous boundary. Add constraints at new UV points
in rejected regions and solve again from the original proposal. Abandon
a plan when its search budget runs out or the LP cannot be solved.
Always repeat the full comparison after rounding and STEP import.

For an arc in a restricted rectangle, the Rust curve check can subtract
an affine trend from the residual. Evaluate the plane on the UV control
polygon using the shared curve parameter and bound the tensor remainder
over the rectangle. This can preserve cancellation along diagonal
curves. Extrapolation boxes without a curve still use the conservative
rectangle bound. JointFit.lean proves the affine and linear constraint
identities in exact arithmetic under the stated chart hypotheses.

### Independent fitting problems

Rebuild the release trim kernel before using the joint fitter.
The Rust function `trim_fit_blocks` labels the connected components
of the site-to-pole graph. Coalesce the two copies of a periodic
seam and sum duplicate coefficients before dropping tiny weights.
Every surviving weight joins its site to the corresponding pole.
Solve each component separately for each Cartesian coordinate.
Keep already satisfied sites in active components. A new cut may
join components, so compute the labels again after every round.

BlockFit.lean shows that disjoint support preserves the constraints
and the sum of pole costs. The theorem applies to the finite, filtered
design matrix. The full geometric checks still use the original
polynomials. The 2,400-site solve limit applies per active component.
The separate guards on total design size, failed cells and rounds
still apply to the whole chart. Any unresolved component rejects
the proposed grid.

Pass `compact=True` to `joint_fit.candidate` to consider a second
encoding of each successful grid. Increase precision on the supports
of failing cells and repeat both geometric checks after each update.
This can preserve shorter STEP numbers on distant poles. Compare
serialized costs, since even fewer control references may take more
bytes. Retain the input if readback or the geometric comparisons fail.

### Reducing a rebuilt polynomial contact band

Rebuild the release trim kernel first. For a clamped, nonrational
degree (10,10) band from the analytical contact solver, call
`contact_reduction.reduce_band(u, v, poles, budget=.001)` with expanded
knots and coordinates in mm. The result proposes a degree (5,10)
surface in the same parameters. Keep the original if the search fails
or the subsequent checks fail.

The search scores removing one knot across many columns. For a
weighted design A and the row w annihilating the insertion matrix,
solve (AᵀA)d = w. Each column p changes by −d(wᵀp)/(wᵀd).
RemovalProjection.lean proves feasibility and the squared error identity
under the normal equation hypotheses. The Rust function
`trim_removal_scores` evaluates candidate residuals. Since the Gram
solve can be ill-conditioned and deletions can interact, refit each
batch using QR. Nine reweighted tensor fits then use all columns.

This optional search only measures samples. Bound the displacement on
common polynomial cells, check contact and trim errors and repeat
the checks on the STEP readback. Verify the incidence graph, the
collapsed edges and the full solid. On face 677 the experiment changed
the model's declared STEP uncertainty as well, so a successful
readback there depends on the exchange settings. The fitter itself
does not change any export settings.

### Optional knot removal on trimmed contact regions

Use `masked_removal.reduce(original, candidate, boxes)` on a clamped
nonrational tensor spline. Supply a same-degree candidate obtained
by removing knots from the original in the same UV coordinates.
The optional routine uses the existing Rust grouped QR, rank-one
removal scores and tensor comparison. Rebuild the release trim
kernel before use. It leaves the production exporter unchanged.

Group transverse control columns by their support on interior, trim
and inactive cells. Each group has its own weighted residual and
Gram system. Select one deletion set across groups and refit the
batch, reducing it on failure. MaskedRemoval.lean shows how weighting
commutes with the projected residual and how the nonnegative transverse
basis preserves component limits at a sample. This result assumes
the correct support assignments. Validate the full polynomial cells
after rounding against the original support and check the STEP again
with its reimported pcurves. Reject a missing result or any failure of
the geometric, edge, adjacency or solid checks.

### Checking correspondence on moving contact charts

Use the optional `contact_correspondence.correspond` on a moving projection
with chart coordinates `(u,v) - shift(t)`. Supply its material spline,
XY sample positions, measured world positions and branch seeds. Rebuild
the release trim kernel first. `ContactCorrespondence.lean` derives the
two world tangent columns and their least-squares correction. Rust
solves the two-by-two system and the constrained step at a parameter
limit. The caller re-solves the oriented equation and measures the
spatial discrepancy. Singular or missing roots may remain unresolved.

For a material boundary, check the incident analytical contact as well.
Pass only the shared edge's Bezier spans to `seam_witness` and reject
invalid coordinates in the contact evaluator. It evaluates points on
the actual trim, excluding synthetic joins. A witness supplies a sampled
upper bound on distance to that sheet. Establish branch identity, trimmed
domain membership and global visibility separately. These diagnostics
leave the default sweep and export paths unchanged.

### Simultaneous fitting of both grid directions

For an open polynomial surface, propose coarser U and V knots independently
on the dense source. Call `paired_gram.refit(source, u, v, boxes)` to fit
their combined grid. The trim mask is constant over each half-cell.
PairedGram.lean factors each sampled normal-matrix entry into two strip
sums and a cell weight. Rust enumerates the overlapping basis pairs.
The sparse matrix couples the two directions even for irregular masks.
Damping limits unstable updates on nearly invisible supports.

Rebuild the release trim kernel before use. The fit returns no candidate
if it fails the fixed-parameter Bernstein check. Check the serialized
surface against both trim masks after import, then recheck the analytical
contact, solid topology and edges. The fitter has no effect on default
exports.

For reimported pcurves that extend beyond a terminal knot, use
`paired_gram.compare_local` with complete arc hulls of a closed, bounded
trim. It keeps the whole nominal cell and limits extrapolation using
the hulls overlapping that cell's transverse range.

### Batch fitting of open polynomial supports

Use `paired_gram.adaptive_refit(source, boxes)` to generate a candidate
from a clamped nonrational tensor spline and its trim hulls. Choose each
axis on the same dense reference. The trial settings in
`grouped_fit.reduce_axis(proposal_only=True)` are for knot selection.
Discard the intermediate poles and solve the two-dimensional weighted
system. A failed half-cell raises the multiplicity of the enclosing
knots on each axis, capped by the source multiplicity. The proposal
scale and retry count only affect the search. Each candidate still
has to pass the same inner and edge limits.

For a batch, retain a reference predating earlier simplifications.
Reusing the entire error allowance against successive edits can
accumulate displacement. Check the size after actual serialization,
reimport the result, and repeat the polynomial comparison with the
returned trims. When an arc cannot be enclosed separately, test the
entire surface rectangle including any UV extension at edge precision.
Preserve a source support if there is no smaller passing candidate.
Rational or periodic supports need a different fitting system.

### Local bounds for STEP trims

Use `local_seam.CellSpeeds` on open polynomial supports. For each
nonempty knot span of the UV curve, take its Bernstein hull and inflate
by the coordinate padding. Bound each partial derivative on every
surface knot rectangle touched by this box. `fit_trim` keeps both the
original endpoints and parameter interval. A rounded fit has to pass
two tests on each span. Both coordinate errors must fit the padding,
and the sum of the products of derivative and coordinate bounds must
fit the physical displacement budget. This includes cells on the far
side of any knot crossed by the displacement. Recompute the bounds
on the final support if the support also changes.

Retest the imported B-rep. A longer knot span can enlarge a trim box.
`trim_subdivision.refine_arcs` bisects its Bernstein controls for a
tighter winding test without changing the curve. Preserve the
extrapolation hulls and retain the same acceptance thresholds.

The standalone `step_labels` example reads this exporter's DATA syntax
on standard input. It preserves record order, assigning shorter labels
to frequently used entities. With `--short` it also uses CRTPNT, BSCWK
and BSSWK. Readers with limited short-name support may require the
long spellings. Perform all edits using the original labels first.

### Trim export consistency

After selection, the exporter shares a single cap witness across
incident trims whose parameters agree to roundoff. Distinct inverse
visits and periodic lifts remain separate. If clipping leaves a
singleton tangent loop on a swept edge, the exporter contracts it
only when it has two endpoint samples at one vertex, identical edge
parameters, no interior station and one continuing face chart. It
remaps both coedge uses and the vertex fan. Run
`python3 audit_topology.py DIR DIR/traces.csv` on the resulting
network before evaluating panel construction.

### Paired trim continuation

When accurate stations yield inconsistent interpolated curves on two
surfaces, the final retry uses a common parameter and inserts new pairs
of inverse positions. On an intersection with a strictly monotone chart
coordinate, the correction holds that coordinate fixed and requires
both spatial subchords to shrink. For a smooth join or a fold it uses
the chord in the product of the two normalized charts. It projects the
intersection Jacobian into the transverse section before solving. Both
sides keep all of the original samples. Each interval is checked at 31
interior parameters in this retry, and the normal panel and solid
validation checks still apply. See `lean/PairedSection.lean` in geomsolver
for the algebraic identities behind the correction.

On moving projection charts, a linear chord near a sharp turn may
miss the contact trajectory at the material boundary. For smooth
joins the chart builder adds probes on isoparametric edges and solves
the normal velocity equation in time between the visits. These sampled
tests can trigger extra chart refinement. They do not certify a global
error bound.

### Choosing the control grid before sewing

The default example constructs smaller spline grids directly from
analytical contact points in three places. It needs no STEP destination
to do so. These grids represent parametric supports of trimmed faces.

* Moving projections start with 12 intervals per axis. On a failed
  cell, compare the fifth control differences in the two normalized
  coordinates. Split both when the scores agree within 2 percent.
  If a root is missing, refine both axes. The full interpolation and
  both sets of interior probes remain mandatory. An inverse trim
  rejected at a common station triggers the original grid plan.
  When adjacent uses of a returning edge meet at a pinch, the
  directional trial uses degree five on 14 initial spans per axis.
  This trial requires additional isoparametric material boundary
  probes. Without them the pinch goes straight to the reference
  plan. The quintic trial uses the tighter 4e-5 mm interior sample
  threshold from the first iteration.
* Folded contacts keep the source breaks and the same oriented root.
  A degree-seven trial uses eight transverse spans. Test each axis at
  held-out sites on knot lines, then check cell centers and material
  boundary stations. Refine the implicated spans, with the original
  degree-ten grid available when refinement runs out or a solve fails.
* Polar contacts start with 32 angular and six radial spans plus the
  local grading near small divided differences. Test both coordinates
  separately at intermediate sites, then evaluate the joint spline
  on a staggered grid and the trim. A failed refinement can still use
  the original 128 by 24 partition with the same local grading.

See geomsolver's `lean/DirectionalRefinement.lean` for contraction of
fifth differences by 1/32 on midpoint subdivision of one Bézier row.
This explains the ranking heuristic. Interpolation of newly solved
contact points can change the polynomial. The residual checks sample
that change and do not establish a global distance bound.

### Rejecting an infeasible profile grid early

A quadratic profile solves one normal-velocity equation per source
coordinate and time. The large tensor solves (at least 4,096 stations)
first try up to 32 source coordinates and 16 times, including both
endpoints. If the full solve succeeds, there must be an iteration of
the subset at which all its Newton steps are small, all parameters
are bounded, and all projection derivatives have a common sign.
The subset may converge early, so it must keep looking for such an
iteration through the original 12-step limit before rejecting a grid.

A successful screen discards its iterates. The entire grid restarts
from the original seeds, using the original simultaneous stopping
rule. A failed native attempt still has the independent NumPy fallback,
which screens its own arithmetic. The subset never accepts a surface
or replaces a trim or sewing check.

See geomsolver's `lean/ProfileSubset.lean` for the implication under
identical pointwise updates. The result concerns discrete solver
acceptance. Bounding the geometric error between samples is a
separate obligation.

### Refining smooth joins from the source edge

Where a ruled contact meets a spline at a smooth isoparametric edge,
spatial chord length may barely change over a long parameter interval.
If ordinary refinement fails, solve the contact equation in time on
that edge. Try paired transverse sections through the resulting
stations. A final retry divides the material spacing by four. The
existing limits on station count, section convergence, shared-curve
residuals and final validation remain in effect.

Two lifts may agree while both leave the original edge. For the new
paired candidates, locate the material anchors in trace order and
check eight subdivisions of every fitted interval. At each sample,
seek a point on the original constant-v contact using the midpoint
of the lifts. The time root must converge and each lift must land
within 0.0008 mm of that same point. Failure discards the candidate.
The earlier common-curve checks still apply independently.

In geomsolver, `lean/MaterialWitness.lean` derives the midpoint identity
and proves the descent property of a single linearized step.
`lean/PairedSection.lean` covers the corresponding section projection
used in the Rust midpoint solver. The proofs do not certify numerical
convergence or bound the error between probes.

### Choosing longitudinal coordinates

On smooth longitudinal contacts, choose coordinates before interpolating
the support. With x = t − a u − b v, the equation g(u,v,t) = 0 gives

    (gᵤ + a gₜ) du = −gₜ dx − (gᵥ + b gₜ) dv.

Orient the normalized gradient so the pivot p = gᵤ + a gₜ is positive.
For chart width W and height H the constraint

    W |gₜ| + H |gᵥ + b gₜ| ≤ D p

bounds the first-order change in u for |dx| ≤ W and |dv| ≤ H.
See geomsolver's `lean/Shear.lean`. For fixed D the two signed
inequalities and the constraints enclosing each sampled x in an
interval are linear in a, b and the interval endpoints. Bisect D
using the boundary samples and try the new coordinates only if
the resulting bound improves. The pivot margin guards the inverse
solve. This test cannot rule out an interior turn or bound spline
error between probes. The existing grid, inverse trim and validation
checks still apply. If construction fails, retry the original chart
with a = 0.05 and b = 0. Creased contacts retain knot alignment.

### Interpolating long profiles at Greville abscissae

On a regular oblique projection of a cubic-by-quadratic source, a
simple cubic knot allows matching first derivatives of the contact.
The two material jets give the same linear equation for the rate
of the eliminated variable. A nonzero pivot gives a unique answer.
See `lean/ContactJet.lean` for this implication and the relation
between control vectors on adjacent spans of unequal lengths.

For a straight strip with at least 96 longitudinal breaks, try a
quintic longitudinal basis with one internal knot per source break.
At source creases use multiplicity five. Use the Greville abscissae,
the means of the five consecutive inner knots of each basis
function, to solve for contact stations. Keep the same transverse
grid. This constructs the proposed grid before any dense surface.
The derivative result motivates the trial. Single knots impose
higher continuity than that result establishes.

Independently solve the contact at longitudinal breaks and midpoints
on each transverse break and four extra lines per transverse span.
Require displacement below 0.00075 mm there. On the rim require
displacement below 0.00019 mm and projected residual below 2e-7 mm.
A failed trial restores the original grid. The common-curve, sewing
and validation checks still apply, including at intermediate trim
stations. The checks are sampled and do not certify accuracy between
probes.
