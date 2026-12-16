# Analytical Benchy sweep

This development example uses the integration boat from the cad-kernel runner. Run it from the runner's `kernels/cad-kernel` directory with the matching geomsolver checkout and a Python environment with NumPy, SciPy and cadquery-ocp.

```sh
cargo run --release --example analytical_benchy -- 192 - topology 5e-7 align-insets > traces.csv
python3 examples/audit_topology.py topology traces.csv
python3 examples/trim_panels.py topology traces.csv swept.step
(cd examples && python3 -m unittest test_contact_chart test_sweep_solid test_compact_chart)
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

## Construction performance

For repeatable comparisons set `OPENBLAS_NUM_THREADS=1` before running the Python example. Spline contact charts run on up to four workers. Their results are consumed in wire order to preserve the choice of the first surface used to construct a shared spatial curve. The exporter reports separate times for preparation, trim refinement and cutting, sewing and validation, STEP writing, and STEP readback. The Rust trace and separate topology audit are outside these times.

For a complete network the exporter builds the shared 3D lifts once and validates the assembled solid. A tentative cut at a self-contact still requires local face validation before it can be accepted. The exporter rejects a cut early when a sign change along a trim brackets an intersection and every active spline pole projects strictly between the cut endpoints. Nonnegative B-spline basis functions then place the whole bracket between those endpoints. This can change which artificial cut divides a contact sheet. The source trims remain fixed.

Each shell pair uses a full OpenCascade classification for the first witness. For additional interior witnesses the exporter tests the nearest face along opposite rays, visiting conservative face boxes nearest first. Both crossings must be transverse exits through face interiors. Ambiguous queries fall back to the solid classifier. This check still assumes that the trim arrangement has resolved all shell intersections.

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
