//! Pick edges and faces of a part by where they lie.
use mechacad_kernel::{
    Build, EdgeRef, FaceRef, ImportedSolid, Placement, Point, Refusal, ops::blend::EdgeSet,
    ssi::Surface,
};
fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1. + b.abs())
}
/// Sine and cosine of an angle in degrees, exact at quarter turns.
pub fn degrees(a: f64) -> [f64; 2] {
    let quarter = (a / 90.).round();
    let (s, c) = (a - 90. * quarter).to_radians().sin_cos();
    match quarter.rem_euclid(4.) as u8 {
        0 => [s, c],
        1 => [c, -s],
        2 => [-s, -c],
        _ => [-c, s],
    }
}
/// Whether an edge lies in the plane of points p with n·p = d.
pub fn within(e: EdgeRef<'_>, n: Point, d: f64) -> bool {
    e.incident_faces().any(|f| match f.surface() {
        Some(Surface::Plane { origin, normal }) => {
            same(dot(normal, n).abs(), dot(n, n).sqrt()) && same(dot(origin, n), d)
        }
        _ => false,
    })
}
/// All edges of the faces in a plane.
pub fn rim(part: &ImportedSolid, n: Point, d: f64) -> EdgeSet<'_> {
    EdgeSet::new(part.edges().filter(|&e| within(e, n, d)))
}
/// The edges in which the faces of two planes meet.
pub fn corner(part: &ImportedSolid, a: (Point, f64), b: (Point, f64)) -> EdgeSet<'_> {
    EdgeSet::new(
        part.edges()
            .filter(|&e| within(e, a.0, a.1) && within(e, b.0, b.1)),
    )
}
/// The flat face in the plane of points p with n·p = d, facing along n.
pub fn flat(part: &ImportedSolid, n: Point, d: f64) -> Result<FaceRef<'_>, Refusal> {
    part.faces()
        .find(|f| match f.surface() {
            Some(Surface::Plane { origin, normal }) => {
                same(dot(normal, n), dot(n, n).sqrt()) && same(dot(origin, n), d)
            }
            _ => false,
        })
        .ok_or(Refusal::InvalidInput)
}
/// A drill about an axis through a point that leans from Z toward an angle
/// from X, long enough for a block of the given height about that point.
pub fn drill(p: Placement, at: Point, height: f64, [tilt, turn]: [f64; 2], r: f64) -> Build {
    let ([s, c], [y, x]) = (degrees(tilt), degrees(turn));
    let long = height / c + 2. * r * s / c + r;
    p.at(at)?
        .oriented([s * x, s * y, c], [-y, x, 0.])?
        .cylinder_between(r, -long, long)
}
/// Eight corners of a box and its faces with outward loops.
pub fn cut_corner(p: Placement, [x, y, z]: Point, [a, b, c]: Point) -> Build {
    p.convex_polyhedron(
        &[
            [a, 0., 0.],
            [0., b, 0.],
            [0., 0., c],
            [x, 0., 0.],
            [0., y, 0.],
            [0., 0., z],
            [x, y, 0.],
            [x, 0., z],
            [0., y, z],
            [x, y, z],
        ],
        &[
            &[0, 2, 1],
            &[0, 1, 4, 6, 3],
            &[0, 3, 7, 5, 2],
            &[1, 2, 5, 8, 4],
            &[3, 6, 9, 7],
            &[4, 8, 9, 6],
            &[5, 7, 9, 8],
        ],
    )
}
