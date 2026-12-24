# Analytical panels and shared trims

The round contact identities are in the companion cad-kernel
`lean/RoundContact.lean`. The native implementation lives in
`trim_kernel/circular.rs`. The Python exporter supplies time samples
and the body frame, constructs tensor product surfaces for OCCT and
validates the two lifts of each trim. Build the `trim_kernel` release
example to use Rust. The NumPy path implements the same chart equations.

## Regular sections

For a sphere the normal lies on a circle perpendicular to the centre
velocity. Rotation about the centre cancels from the equation. A fixed
reference direction and the centre velocity give a frame over the panel.
The transverse arc is a rational quadratic with positive weights for a
span below π. Only the motion of its control points needs interpolation.

For a torus with major radius R, write (a,b,d) for centre velocity,
(p,q) for R times the first two spin components and (c,s) for the minor
unit direction. The major direction (X,Y) satisfies

    (a c − q s) X + (b c + p s) Y = −d s.

The sign of the transverse derivative distinguishes the two roots.
A rectangular grid in minor angle and time may extend past a real root.
Complete the square in the discriminant using

    A = a²+b²,  e = (b p − a q)/A,  D = (p²+q²−d²)/A − e²
    H² = (c+e s)² + D s².

Here H is the signed transverse derivative divided by √A. A real
parameterization is obtained by taking the homogeneous triple

    (c,s,H) = (x² − D y² − 2 e x y, 2 x y, ±(x² + D y²)).

Normalize the triple by the signed length of (c,s). Recover x,y up
to common scale from (c+e s±H,s). Discard a chart when its denominator
is too small or changes sign at the traced visits. A second chart keeps
the azimuth relative to the direction of transverse velocity and solves
the minor circle. This keeps rapid turns aligned with the interpolation
spans. The ordinary circle solver also resolves fast cylindrical sweeps.

For an extrusion C(u)+vz the contact normal is independent of v.
The inverse chart uses the affine contact equation from RuledContact
and preserves the source breaks in u. A projection to the common
boundary is still tested against the original spatial station.

## Sewing

Closed clamped spline nets can span a cut in the original parameter
rectangle. Concatenating a second period and lifting the ordered ring
avoids interpolating directly across that cut. A duplicate interior
sample may be removed only when its position, visits and tangent agree
within the numerical thresholds. The two endpoint records survive.

When cubic trim interpolation fails the paired lift test, the two
pcurves are refined together. A cap with strictly monotone source u
admits a stronger correction. Bisect u, solve for v at the endpoint
time, map the same visit to both charts and check both lifts.

At a singular return, the edge generator velocity can run along the
source edge. The velocity is then tangent to every adjacent smooth
face. A unique interior bracket on an incident tangent trim permits
splitting that trim on both uses. Its two segments meet at the existing
return vertex. The two child panels have distinct support handles so
OCCT can store both pcurves of the returning edge. Commit the split
only after the children, neighbor and paired lifts pass local checks.

## Scope

The Lean proofs cover local algebra, including the conic inverse,
contact incidence and oriented boundary cancellation. Existence of a
single chart over the whole trimmed region, correct visibility, spline
approximation error between samples and embeddedness of the final
solid remain separate obligations. The builder requires station and
paired lift errors at most 1e-6 mm, complete edge incidence and native
solid validation. A partially sewn shell is a diagnostic result.

## Separating loops and retrying crossings

Two loops can nest on the source and be disjoint on its contact
graph. Try a common chart and require a strict separating line for the
two sets of clamped pcurve poles before and after paired refinement.
The convex blend lemma in PanelAtlas.lean propagates this separation to
the curves. Failure to find a line is inconclusive. Oppositely winding
loops on one periodic cap can instead enclose an annulus. The two uses
of its cut must be equal in space, offset by one period in the chart
and traversed in opposite directions.

An OCCT crossing report identifies candidate trim IDs. A correction
in the product of the two charts starts at the chord midpoint and
remains in the plane normal to the chord in scaled coordinates.
Frozen coordinates are removed before forming the Householder basis.
An alternative spacing proportional to the square root of chord
length can remove an interpolation loop between uneven stations.
Commit only after testing both incident panels and their paired
samples. A genuine self-intersection may still require new trim arcs.

For a graph in material coordinates with normal speed g and g_t
nonzero, express the body velocity as a P_u + b P_v at contact.
The relative area is (g_t - a g_u - b g_v) / g_t. The orientation
probe evaluates that ratio on source jets, independently of the
exchange spline. Sign changes are useful seeds for singularity
searches. They do not prove root completeness or visibility. The
diagnostic probe does not edit the supplied intersection network.

## Branch surgery

After ordinary shared-curve retries, two kinds of return have explicit
topology in branch_surgery.py. The labels A, B and C refer to supports
of neighboring wires. No fixture numbers enter the builder.

* On AB, a chord crossing on A straddles a reversal of B. The Rust
  search requires a unique transverse seed between the two regular
  runs. Correct both visits against the actual surfaces. Continue the
  B self-intersection in transverse material sections to the smooth
  join BC. Find the outgoing rank loss along that join. Replace the
  folded interval with a shared self edge and a BC continuation. Cut
  the B chart into separate disks, retaining the old pinches.
* At an internal multiple knot, a large jump in the transverse material
  coordinate can hide a return between two adjacent stations. Require
  two distinct visits bracketing the knot. Extend the time graph if
  needed, check prior lifts, and trace toward the knot in sections of
  decreasing signed separation. Use the one-sided area determinant
  to find the limiting end on that chart.

Both procedures use the fitted exchange charts. For nearly tangent
sheets the last short continuation uses projection. Interpolation
stations and seven interior probes per span must pass the existing
1e-6 mm paired lift threshold. A generated vertex has exactly one
identity even if there are three parameter visits. Each modified wire
and each incident neighbor must pass before replacing the old circuits.
Validate each affected face again after sharing edges in OCCT.

A torus crossing can also have a short spatial chord that spans a large
angular interval. Bisect in a monotone material parameter of the other
spline and solve both original contact equations and spatial coincidence.
Never change an existing station. Abort refinement on loss of convergence.

BranchSurgery.lean covers the homogeneous chord intersection, cancellation
of the oriented uses, off-diagonal sections and the minor-radius angular
velocity identity. These are local statements. The algorithm inherits
the input network's visibility decisions outside the changed intervals.
A local orientation test does not rule out burial by a remote visit.

## Polar contact sections and time branches

For a torus, rotate the azimuth into the frame of the transverse
velocity of its center. Write the relative direction as (C,S). With
(a,b,c) the center velocity, L = hypot(a,b), p and q the transverse
angular rates times major radius, and σ the sign of the tube angle v,
the contact equation becomes

    C cos(v) + D sin(|v|) = 0
    D = σ (c/L + ((pb−qa) C + (pa+qb) S)/L²).

At C = D = 0 division by either coefficient loses a whole generator.
Find an axial time T(C,S) on a regular branch of D = 0 and set
F = speed (t−T). Use the divided difference r = D/F, with its
derivative limit near T. The new coordinates are φ and β. Set

    x = cos φ, y = sin φ
    h = sin(βy)/y, with value β at y = 0
    k = cos(βy), F = −xh
    C = xk, S = y sqrt(1+F²)
    (cos v, sin v) = normalize(hr, σk).

ContactSections.lean checks the reduction of normal speed, the unit
circle, contact cancellation and the numerator of the inverse phase.
The Rust kernel evaluates this section. The Python builder locates
the axial branch numerically and fits a periodic exchange spline.
Reject ambiguous branches and unresolved station residuals. An isolated
pair of opposite windings uses the same support. Try existing vertices
until a cut passes the panel and paired lift checks. A cyclic shift
also translates the displaced prefix by a full period. Bind seam
pcurves in forward-face orientation before applying the shell reversal.

On a spline face, the normal speed can have multiple time roots over
one source point. After ordinary graphs fail, require a single nonzero
time derivative sign at the trim stations. Retry nodes on the opposite
branch from other initial times and keep the original source knots.
A common sampled sign alone cannot establish uniqueness or rule out
a fold between nodes. This fallback retains the usual station, wire
and paired trim checks. Neither construction certifies global visibility
or the interpolation error over a whole panel.

## Changing the graph at a time fold

On g(u,v,t)=0 the time graph fails at g_t=0. For an oblique section
use s = v − a(u)(t−t₀). At fixed (u,s), the derivative of normal speed
along time is g_t + a(u)g_v. The solver proposes smooth shear windows
from the trim gradients, checks the oriented pivot at all stations,
then solves every interpolation node with the same orientation.
A C2 envelope in (u,s) uses the support of each basis function and
retains the longitudinal source breaks. This fallback is automatic
for a quadratic profile after the other projections fail. A fixed-time
cap uses its original contact equation. On a difficult crossing, retry
the paired lifts with product-space spacing recomputed after every
subdivision. Recheck the seven interior probes per span.

For a spline with more complicated turns, fold_network.py implements
a separate material-domain decomposition. Locate boundary turns using
the actual cap or neighboring support. Evaluate derivatives of g_t by
differentiating the motion twist. Predict along grad(g) × grad(g_t),
then correct both equations in the transverse plane. Keep tangent
orientation and bound longitudinal knot crossings. Follow changes
of g_u, g_v and g_tt on the fold. The transverse chart uses the signed
value of g_t as its local coordinate across a fold. A zero of g_tt
alone is insufficient to classify a cusp.

The decomposition expects a normalized unit parameter box, a simple
circuit, regular folds with bracketed boundary ends, and no interior
closed fold loops. Match opposite uses by fold identity. Reject an
ambiguous pairing, interleaved chords or inconsistent signs. The
result is a set of oriented boundaries in material space. Constructing
globally trimmed B-rep panels from those boundaries remains separate.

ContactFolds.lean proves the shear identities, linearized correction,
tangent formula, homogeneous transverse solve and incidence cancellation.
Rust implements the two local corrections. Window selection, numerical
continuation, absence of hidden branches and spline error remain outside
these proofs. Sign tests at finitely many points are not global bounds.

## Complementary projections for multiple time folds

The fallback in fold_panels.py connects the material circuits to the
native shell builder. It runs on failed single-chart spline contacts
with at least four bracketed changes of sign of g_t. It currently
supports unit parameters, one turn per split edge, cap anchors and
regular crossings with known inverse coordinates on both sides.
The solver assigns each fold a single edge ID and each turn a single
vertex ID. A split on a reversed coedge keeps the first half in
increasing tracer order. Its neighbor inherits the same split.

On each circuit choose primitives A(t), B(t) and project to

    x = u - A(t),  y = v - B(t).

At fixed x and y the inverse is a scalar root of

    g(x+A(t), y+B(t), t) = 0.

The pivot is g_t + A'(t) g_u + B'(t) g_v. When the unit shear along v
has enough signed margin, keep it. Otherwise maximize the minimum
oriented pivot divided by the gradient norm at boundary stations,
with bounded cubic B-spline coefficients for both velocities.
A nonzero u component can carry the projection past g_v = g_t = 0.
The neighboring circuit can use an unrelated velocity. Both lift a
shared fold station to the same material point.

Scan lines supply time predictors. The Rust kernel computes the pivot
and Newton step. A stalled step can retry from an oriented bracket.
Fit degree-seven piecewise tensor splines for OCCT, activating interior
cells, cells intersecting the polygonal rim and an extra layer for
curved trims. This fit has repeated knots and no smoothness guarantee
across cells. Only the trimmed part is usable. Outside cells are not
a continuation of the support. Refine using both direct boundary error
and distance after local reprojection. The two interior grids use 180
and 409 axis stations including their endpoints. Stop on unresolved
active nodes, station error or the refinement budget.

For a crossing that doubles back on a projected sheet, try spacing
stations by both parameter planes. On a monotone u interval against
a direct spline chart, the fallback can solve both contact equations
and three world-coordinate equalities with u fixed at each inserted
midpoint. These private stations leave the original vertices in place.
Check both pcurves at the usual seven points per span. The usual
returning-edge cuts and native wire checks still apply.

MovingProjection.lean proves the local differential, signed area,
linearized correction, seam and incidence identities. It also gives
a sufficient local backward-step test and a conditional margin lemma.
The implementation does not enclose the variation term on whole
cells. The search, root selection, interior visibility, global
injectivity and exchange error are numerical. A passed pair test
measures separation of the two fitted trims. It gives no global
surface approximation bound.

## Extending a projected region across an extrusion

On an extrusion write the material point as P(u)/W(u) + v z.
Choose the unnormalized normal n = (W P' − W' P) × z, and let V
and ω denote the body velocity fields. With

    D = n · (ω × z)
    G = W n · V + (P × n) · ω

the contact equation becomes G + W D v = 0. Wherever W D is
nonzero, the unique contact has homogeneous coordinates

    (P D − z G, W D).

Place this four-vector directly with the supplied motion splines,
before division. For a degree k source and degree m motion fields,
degrees 3k−1 and 2m suffice on each regular knot rectangle. The
implementation evaluates the homogeneous polynomial grid in Rust
and changes basis by floating-point collocation in Python. This
identity applies to the supplied fields. Sampling a different
underlying motion into those fields introduces a separate error.

The tensor must have a consistent denominator sign on the used
part of the chart. Require a positive Bernstein coefficient margin
after a common sign choice. OCCT also requires positive weights on
unused parts of the rectangle. Any cell touched by a replaced
coefficient is unavailable. Check polygon coverage and the convex
hulls of the final inverse spline spans before accepting the face.
RulingContact.lean proves the elimination, uniqueness, placement,
common point and blend identities, including propagation of a lower
bound through a tensor evaluation. It assumes the coefficient
bounds. The floating-point basis change and trim classification
are numerical.

A failed extrusion chart adjoining an accepted projected chart
triggers this fallback, including a second visit sharing a crossing.
Shared trim retries use both inverse curves or both material paths
to supply a parameter when spatial chord distance becomes stationary.
For a smooth constant-v join to a spline, solve its contact time
at inserted stations and recover the extrusion coordinates there.
The original paired stations stay fixed during this subdivision.

A junction correction is a separate operation. At a two-edge
vertex between a crossing and a smooth join to the same neighbor,
solve both contact equations and three placement equalities while
holding the neighboring boundary coordinate fixed. Replace the one
shared vertex and both incident endpoints together. Reject a move
over 0.001 mm or a large change in material coordinates. This limit
on retracing does not change the 0.000001 mm shared trim test.

An adjacent single-fold region can reuse the projected chart
construction. At a smooth spherical neighbor, recover the missing
partner from the local spherical frame at the common time. On a
sparsely sampled crossing into an existing projection, solve both
visits at intermediate stations and update the existing inverse
curve together with the new region. Neither local construction
establishes global visibility or guarantees a closed solid.

## Charts that span time folds

The ordinary contact chart can fail at a turn of the time root even
when the material derivative in u retains its sign. For a failed
spline circuit, first locate the turns of g on the traced boundary
by solving g = g_t = 0. At a crossing, impose coincidence with the
second sheet at its own time and zero normal speed on that sheet.
For a plane, speed is affine in the two frame coordinates. On a
cylinder p = o + v z + r n(u), the r n term drops out of normal
speed. Both equations use the original material frame. The Rust
implementation evaluates the point and scalar residual together.

When the oriented u derivative stays positive at the sampled rim
after an overall sign choice, try one graph through all turns.
In a smooth span use x = t − a u, y = v with a trial slope of 0.05.
At fixed x and y, solve in u with pivot g_u + a g_t. The tensor
grid needs an exterior collar. Outside the rim range of u with a
0.0001 margin, extrapolate position and speed linearly, using an
inward secant for position. Only use this extension for fitting.
Reject a sampled interior root in the extension. Both grids test
interior positions after reprojection.

For an internal knot of multiplicity equal to the degree, a chart
that carries the knot diagonally across the tensor can smear a
derivative jump. Use x = u − A(t), y = v with A zero in the time
interval covering the crease. Insert the crease as a complete tensor
knot. The cubic velocity ramps on either side preserve a nonzero
pivot g_t + A'(t) g_u at the checked boundary stations. The knots of
the velocity spline are quantized in normalized time. Reject a
missing bracket or insufficient space between a crease and a turn.
The allowable initial position error on this chart is 0.002 mm,
because small tangential shifts can produce large position changes
near a repeated knot. The inverse station displacement may not
exceed 0.0001 chart units. The projected rim test, interior tests,
station checks and shared trim acceptance limits still apply.

When a common cubic fails across the crease, fix the first chart's
knot coordinate and solve three position equalities for its second
coordinate and both coordinates on the adjoining chart. Require a
unique bracket and check the point against both ends of the chord.
Construct two one-sided pairs of inverse curves. Retain the original
edge ID on the first segment, allocate one new ID on the second and
use a single new vertex. Publish both wires together only after
checking both faces and both pairs. All original stations survive
the subdivision.

PrimitiveContact.lean proves the local algebraic identities used in
these choices. The nonvanishing pivot checks on the boundary,
interior coverage, fitted support distances, selection of a particular
intersection and OCCT validation are numerical. They do not constitute
a proof of global injectivity, visibility, or a uniform error bound.

## Removing unused spline extensions before validation

An unused corner of a rectangular fitting grid can extend far beyond
the swept body. OCCT can then spend minutes searching for intersections
with that corner while checking shell orientation. After sewing and
before native validation, examine private nonperiodic spline supports
whose boxes span more than four times the spread of the vertices.
This ratio selects work. It does not decide which poles are safe to move.

Convert each supported polynomial pcurve span to a cubic Bézier hull.
Subdivide, then cover every knot rectangle touching those hulls and
the interiors of the endpoint polygons. Include the holes. Away from
the hulls, straightening a piece to its chord preserves winding. Mark
every pole from the local tensor stencil of every covered cell. Include
the first or last stencil when a trim extends beyond a clamped end.
Take the union across all faces sharing the same support. For unsupported
knots, periodic charts, unsupported pcurves or incomplete wire traversal,
leave the whole support alone.

Replace each unmarked pole by the nearest marked pole in grid indices.
Keep all weights and knots unchanged. Given zero basis values for the
changed poles, PrimitiveContact.inactivePoles proves that each homogeneous
coordinate sum stays fixed. The coverage computation itself uses floating
point. A regression checks values on a nonrectangular trim with and
without rational weights, and another checks a second face using the
same surface. All standard shell and solid checks still run.

## Refining contact charts

Each projected chart keeps solved world positions for one refinement
pass. Reuse requires an exact match on both axes, a previous successful
active sample, the same inside classification and the same interpolated
seed. Exterior seeds come from the fixed boundary. A new chart starts
with an empty history. Block solves run independently and are collected
in row order. Every pass still checks the fitted surface. A successful
single-chart trial also supplies its prepared trims if the wire and all
incident station lists survive atlas construction unchanged. Edits must
replace these objects to invalidate the trial.

For each reprojection step, the Rust sampler contracts one row of poles
against the basis and its derivative. The first sum supplies both the
position and the first partial. With tangent columns a and b and normal
n = a × b, the two rows of the local inverse on the tangent plane are
(b × n) / |n|² and (n × a) / |n|². This avoids an SVD per regular probe.
Ill-conditioned probes and values close to the refinement thresholds
go through the original pseudoinverse. Both paths take four bounded
steps. The same rim, interior and fine probes control acceptance.

For a rational quadratic profile the new grid evaluator uses homogeneous
Bernstein values and derivatives at fixed u. The normal derivative loses
one term because the Cartesian profile tangent is parallel to the second
column of the unnormalized cross product. The solver keeps the original
whole-grid stopping and derivative sign tests. On failure it discards
the partial result and retries with the original seeds in NumPy.

The companion ChartRefinement.lean proves exact arithmetic identities for
these transformations. Conditioning thresholds, floating-point behavior,
branch selection, and sampled accuracy remain numerical checks.

## Paired trim construction

For a proposed station on two spline supports, let J have columns
Aᵤ, Aᵥ, −Bᵤ and −Bᵥ. Scale each column by its physical length as in
the reference correction. Three orthogonal row rotations per sweep
diagonalize the row inner products. Apply those same rotations to A−B.
For each retained row r and rotated residual e, its contribution to the
normalized step is e r / (r·r). These contributions are orthogonal.
Their sum gives the shortest step for the retained equations. Undo
column scaling before subtracting the correction in parameter space.

The optional Rust trim kernel evaluates the local rational tensor jets
and applies this calculation to batches of inserted stations. It uses
the original relative rank thresholds and the same stricter retry for
long steps. It retries uncertain solves from the original seed in the
Python reference path. Surface types without a registered tensor net
use that path directly. Neither path moves the supplied endpoints.
The seven paired samples per final trim interval remain mandatory.

On a complete network, the initial crossing check can sometimes defer
the temporary 3D lift of a wire. Express each polynomial pcurve span
through degree three as a cubic Bézier curve using endpoint positions
and derivatives. A strictly increasing projection of all four poles
rules out an internal loop. Consecutive spans must meet at the same
UV point with a separating line through that point. Non-neighbours
must have disjoint control boxes. The Rust sweep of these boxes stops
on ambiguity or excessive overlap. Periodic charts, unmatched joints
and inconclusive tests use the full OCCT lift and check.

When the temporary lift was needed, a checked nonperiodic B-spline
can supply the shared edge on the same first support, with identical
pcurve inputs and parameter range. Changed charts replace their curve
tuples. Cuts and returning seams always use the ordinary lift path.
The final OCCT edge, face, shell and solid checks still run.

TrimConstruction.lean proves the local rotation, minimum norm, cubic
conversion and separation identities. Numerical rank selection,
roundoff, and the completeness of the global intersection set are
outside those statements.
